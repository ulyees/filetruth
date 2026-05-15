use std::collections::HashSet;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Hit {
    pub ext: String,
    pub exts: Vec<String>,
    pub mime: String,
    pub name: String,
    pub source: String,
    score: usize,
}

#[derive(Debug, Clone)]
pub struct Rule {
    exts: Vec<String>,
    mime: String,
    name: String,
    offset: Offset,
    pat: Vec<PatByte>,
    source: String,
}

#[derive(Debug, Clone, Copy)]
enum Offset {
    Fixed(usize),
    Search { start: usize, end: usize },
}

#[derive(Debug, Clone, Copy)]
enum PatByte {
    Any,
    Byte(u8),
}

pub fn default_rules() -> Vec<Rule> {
    // 极简核心库：覆盖最常见格式；更全面的库使用 `filetruth update` 获取。
    let data = r#"
# exts|mime|offset|hex|name
png|image/png|0|89 50 4E 47 0D 0A 1A 0A|PNG image
jpg,jpeg,jpe|image/jpeg|0|FF D8 FF|JPEG image
gif|image/gif|0|47 49 46 38 37 61|GIF87a image
gif|image/gif|0|47 49 46 38 39 61|GIF89a image
webp|image/webp|0|52 49 46 46 ?? ?? ?? ?? 57 45 42 50|WebP image
bmp|image/bmp|0|42 4D|BMP image
tif,tiff|image/tiff|0|49 49 2A 00|TIFF image
tif,tiff|image/tiff|0|4D 4D 00 2A|TIFF image
pdf|application/pdf|0|25 50 44 46 2D|PDF document
zip|application/zip|0|50 4B 03 04|ZIP archive
zip|application/zip|0|50 4B 05 06|Empty ZIP archive
rar|application/vnd.rar|0|52 61 72 21 1A 07|RAR archive
7z|application/x-7z-compressed|0|37 7A BC AF 27 1C|7-Zip archive
gz,gzip|application/gzip|0|1F 8B 08|Gzip data
bz2|application/x-bzip2|0|42 5A 68|Bzip2 data
xz|application/x-xz|0|FD 37 7A 58 5A 00|XZ data
zst|application/zstd|0|28 B5 2F FD|Zstandard data
tar|application/x-tar|257|75 73 74 61 72|TAR archive
mp3|audio/mpeg|0|49 44 33|MP3 audio
mp3|audio/mpeg|0|FF FB|MP3 audio
flac|audio/flac|0|66 4C 61 43|FLAC audio
wav|audio/wav|0|52 49 46 46 ?? ?? ?? ?? 57 41 56 45|WAV audio
avi|video/x-msvideo|0|52 49 46 46 ?? ?? ?? ?? 41 56 49 20|AVI video
mp4,m4v|video/mp4|4|66 74 79 70|ISO BMFF media
mkv,webm|video/x-matroska|0|1A 45 DF A3|Matroska/WebM EBML
sqlite,sqlite3,db|application/vnd.sqlite3|0|53 51 4C 69 74 65 20 66 6F 72 6D 61 74 20 33 00|SQLite database
exe,dll,sys,scr|application/vnd.microsoft.portable-executable|0|4D 5A|Windows PE/DOS executable
elf,so,out|application/x-elf|0|7F 45 4C 46|ELF binary
class|application/java-vm|0|CA FE BA BE|Java class
wasm|application/wasm|0|00 61 73 6D|WebAssembly binary
rtf|application/rtf|0|7B 5C 72 74 66|RTF document
ico|image/x-icon|0|00 00 01 00|Windows icon
cur|image/x-icon|0|00 00 02 00|Windows cursor
psd|image/vnd.adobe.photoshop|0|38 42 50 53|Photoshop document
iso|application/x-iso9660-image|32769|43 44 30 30 31|ISO 9660 image
dcm|application/dicom|128|44 49 43 4D|DICOM file
"#;
    parse_rules(data, "builtin").unwrap_or_default()
}

pub fn load_rules(path: &Path) -> io::Result<Vec<Rule>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path)?;
    parse_rules(&text, &path.display().to_string()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn detect_file(path: &Path, rules: &[Rule], max_read: usize) -> io::Result<Option<Hit>> {
    let mut f = fs::File::open(path)?;
    let mut buf = vec![0u8; max_read.clamp(4096, 4 * 1024 * 1024)];
    let n = f.read(&mut buf)?;
    buf.truncate(n);

    let mut best: Option<Hit> = None;
    for r in rules {
        if rule_match(&buf, r) {
            let score = match r.offset {
                Offset::Fixed(o) => 10_000usize.saturating_sub(o.min(9000)) + r.pat.len(),
                Offset::Search { .. } => 3000 + r.pat.len(),
            };
            let hit = Hit {
                ext: r.exts[0].clone(),
                exts: r.exts.clone(),
                mime: r.mime.clone(),
                name: r.name.clone(),
                source: r.source.clone(),
                score,
            };
            if best.as_ref().map(|x| hit.score > x.score).unwrap_or(true) {
                best = Some(hit);
            }
        }
    }

    if let Some(zip_hit) = detect_zip_family(path, &buf) {
        return Ok(Some(zip_hit));
    }

    if best.is_none() {
        best = sniff_text(&buf);
    }

    Ok(best)
}

fn rule_match(buf: &[u8], r: &Rule) -> bool {
    match r.offset {
        Offset::Fixed(pos) => pat_at(buf, &r.pat, pos),
        Offset::Search { start, end } => {
            let end = end.min(buf.len());
            if start >= end || r.pat.len() > end - start {
                return false;
            }
            (start..=end - r.pat.len()).any(|i| pat_at(buf, &r.pat, i))
        }
    }
}

fn pat_at(buf: &[u8], pat: &[PatByte], pos: usize) -> bool {
    let Some(slice) = buf.get(pos..pos + pat.len()) else { return false; };
    slice.iter().zip(pat).all(|(b, p)| match p {
        PatByte::Any => true,
        PatByte::Byte(x) => b == x,
    })
}

pub fn parse_rules(text: &str, source: &str) -> Result<Vec<Rule>, String> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.splitn(5, '|').map(str::trim).collect();
        if parts.len() != 5 {
            return Err(format!("line {}: need ext|mime|offset|hex|name", i + 1));
        }
        let exts: Vec<String> = parts[0]
            .split(',')
            .map(|x| x.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|x| !x.is_empty())
            .collect();
        if exts.is_empty() {
            return Err(format!("line {}: empty ext", i + 1));
        }
        let offset = parse_offset(parts[2]).map_err(|e| format!("line {}: {e}", i + 1))?;
        let pat = parse_hex_pattern(parts[3]).map_err(|e| format!("line {}: {e}", i + 1))?;
        if pat.is_empty() {
            return Err(format!("line {}: empty hex", i + 1));
        }
        out.push(Rule {
            exts,
            mime: parts[1].to_string(),
            offset,
            pat,
            name: parts[4].to_string(),
            source: source.to_string(),
        });
    }
    Ok(out)
}

fn parse_offset(s: &str) -> Result<Offset, String> {
    if let Some(rest) = s.strip_prefix("search:") {
        let v: Vec<&str> = rest.split(':').collect();
        if v.len() != 2 {
            return Err("search offset must be search:start:end".into());
        }
        let start = v[0].parse::<usize>().map_err(|_| "bad search start")?;
        let end = v[1].parse::<usize>().map_err(|_| "bad search end")?;
        if start >= end {
            return Err("search start must be smaller than end".into());
        }
        Ok(Offset::Search { start, end })
    } else {
        Ok(Offset::Fixed(s.parse::<usize>().map_err(|_| "bad offset")?))
    }
}

fn parse_hex_pattern(s: &str) -> Result<Vec<PatByte>, String> {
    let mut out = Vec::new();
    for token in s.split_whitespace() {
        let t = token.trim();
        if t == "??" || t == "**" {
            out.push(PatByte::Any);
        } else {
            let t = t.trim_start_matches("0x").trim_start_matches("0X");
            if t.len() != 2 {
                return Err(format!("bad hex token `{}`", token));
            }
            out.push(PatByte::Byte(u8::from_str_radix(t, 16).map_err(|_| format!("bad hex token `{}`", token))?));
        }
    }
    Ok(out)
}

fn detect_zip_family(_path: &Path, buf: &[u8]) -> Option<Hit> {
    let is_zip = pat_at(buf, &[PatByte::Byte(0x50), PatByte::Byte(0x4B), PatByte::Byte(0x03), PatByte::Byte(0x04)], 0)
        || pat_at(buf, &[PatByte::Byte(0x50), PatByte::Byte(0x4B), PatByte::Byte(0x05), PatByte::Byte(0x06)], 0)
        || pat_at(buf, &[PatByte::Byte(0x50), PatByte::Byte(0x4B), PatByte::Byte(0x07), PatByte::Byte(0x08)], 0);
    if !is_zip { return None; }
    let data = String::from_utf8_lossy(buf).to_ascii_lowercase();
    let pick = |ext: &str, mime: &str, name: &str| Hit {
        ext: ext.into(),
        exts: vec![ext.into()],
        mime: mime.into(),
        name: name.into(),
        source: "zip-sniff".into(),
        score: 20_000,
    };

    if data.contains("[content_types].xml") && data.contains("word/") {
        return Some(pick("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document", "Word Open XML document"));
    }
    if data.contains("[content_types].xml") && data.contains("xl/") {
        return Some(pick("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "Excel Open XML workbook"));
    }
    if data.contains("[content_types].xml") && data.contains("ppt/") {
        return Some(pick("pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation", "PowerPoint Open XML presentation"));
    }
    if data.contains("androidmanifest.xml") && data.contains("classes.dex") {
        return Some(pick("apk", "application/vnd.android.package-archive", "Android APK"));
    }
    if data.contains("meta-inf/manifest.mf") && data.contains(".class") {
        return Some(pick("jar", "application/java-archive", "Java archive"));
    }
    if data.contains("application/epub+zip") {
        return Some(pick("epub", "application/epub+zip", "EPUB ebook"));
    }
    if data.contains("application/vnd.oasis.opendocument.text") {
        return Some(pick("odt", "application/vnd.oasis.opendocument.text", "OpenDocument Text"));
    }
    if data.contains("application/vnd.oasis.opendocument.spreadsheet") {
        return Some(pick("ods", "application/vnd.oasis.opendocument.spreadsheet", "OpenDocument Spreadsheet"));
    }
    if data.contains("application/vnd.oasis.opendocument.presentation") {
        return Some(pick("odp", "application/vnd.oasis.opendocument.presentation", "OpenDocument Presentation"));
    }

    // 避免普通 .zip 被 Tika 转换规则误判成某个派生格式。
    Some(pick("zip", "application/zip", "ZIP archive"))
}

fn sniff_text(buf: &[u8]) -> Option<Hit> {
    if buf.is_empty() || buf.iter().filter(|b| **b == 0).count() > buf.len() / 20 {
        return None;
    }
    let s = std::str::from_utf8(buf).ok()?;
    let t = s.trim_start_matches('\u{feff}').trim_start();
    let low = t.chars().take(4096).collect::<String>().to_ascii_lowercase();
    let hit = |ext: &str, mime: &str, name: &str| Hit {
        ext: ext.into(),
        exts: vec![ext.into()],
        mime: mime.into(),
        name: name.into(),
        source: "text-sniff".into(),
        score: 100,
    };
    if low.starts_with("<!doctype html") || low.starts_with("<html") { return Some(hit("html", "text/html", "HTML document")); }
    if low.starts_with("<?xml") { return Some(hit("xml", "application/xml", "XML document")); }
    if low.starts_with("{") || low.starts_with("[") { return Some(hit("json", "application/json", "JSON text")); }
    Some(hit("txt", "text/plain", "Plain text"))
}

pub fn current_ext(path: &Path) -> String {
    path.extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .trim_start_matches('.')
        .to_ascii_lowercase()
}

pub fn status(path: &Path, hit: Option<&Hit>) -> &'static str {
    let Some(h) = hit else { return "UNKNOWN"; };
    let cur = current_ext(path);
    if cur.is_empty() { "MISSING" } else if h.exts.iter().any(|e| e == &cur) { "OK" } else { "MISMATCH" }
}

/* ---------------- Tika XML -> filetruth.magic converter ---------------- */

pub fn convert_tika_xml_to_rules(xml: &str) -> String {
    let mut out = String::new();
    out.push_str("# Generated from Apache Tika tika-mimetypes.xml.\n");
    out.push_str("# Format: ext1,ext2|mime|offset|hex with ?? wildcard|name\n");
    let mut seen = HashSet::new();
    let mut pos = 0usize;

    while let Some(rel) = xml[pos..].find("<mime-type") {
        let start = pos + rel;
        let Some(tag_end) = xml[start..].find('>').map(|x| start + x) else { break; };
        let tag = &xml[start..=tag_end];
        let mime = attr(tag, "type").unwrap_or_default();
        let Some(end_rel) = xml[tag_end..].find("</mime-type>") else { break; };
        let end = tag_end + end_rel;
        let block = &xml[tag_end + 1..end];
        pos = end + "</mime-type>".len();

        let exts = glob_exts(block);
        if exts.is_empty() { continue; }
        let name = tag_text(block, "_comment").unwrap_or_else(|| mime.clone());

        for m in match_tags(block) {
            // 只转换自闭合 match，跳过带子 match 的父节点，避免任何 ZIP 都被误判成 ODT/DOCX。
            if !m.trim_end().ends_with("/>") { continue; }
            let Some(value) = attr(&m, "value") else { continue; };
            let offset = attr(&m, "offset").unwrap_or_else(|| "0".into());
            let Some(hex) = tika_value_to_hex(&value) else { continue; };
            if hex.is_empty() { continue; }
            let off = normalize_tika_offset(&offset);
            let line = format!("{}|{}|{}|{}|{}\n", exts.join(","), mime, off, hex, clean_field(&name));
            if seen.insert(line.clone()) {
                out.push_str(&line);
            }
        }
    }

    out
}

fn attr(tag: &str, key: &str) -> Option<String> {
    let needle = format!("{}=\"", key);
    let s = tag.find(&needle)? + needle.len();
    let e = tag[s..].find('"')? + s;
    Some(html_unescape(&tag[s..e]))
}

fn tag_text(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let s = block.find(&open)? + open.len();
    let e = block[s..].find(&close)? + s;
    Some(html_unescape(block[s..e].trim()))
}

fn match_tags(block: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = block[pos..].find("<match") {
        let start = pos + rel;
        let Some(end) = block[start..].find('>').map(|x| start + x + 1) else { break; };
        tags.push(block[start..end].to_string());
        pos = end;
    }
    tags
}

fn glob_exts(block: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = block[pos..].find("<glob") {
        let start = pos + rel;
        let Some(end) = block[start..].find('>').map(|x| start + x + 1) else { break; };
        let tag = &block[start..end];
        if let Some(p) = attr(tag, "pattern") {
            if let Some(ext) = p.strip_prefix("*.") {
                if ext.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                    out.push(ext.to_ascii_lowercase());
                }
            }
        }
        pos = end;
    }
    out.sort();
    out.dedup();
    out
}

fn normalize_tika_offset(s: &str) -> String {
    if let Some((a, b)) = s.split_once(':') {
        format!("search:{}:{}", a.trim(), b.trim())
    } else if let Some((a, _)) = s.split_once(',') {
        a.trim().to_string()
    } else {
        s.trim().to_string()
    }
}

fn tika_value_to_hex(s: &str) -> Option<String> {
    let bytes = parse_tika_escaped(s)?;
    Some(bytes.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" "))
}

fn parse_tika_escaped(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut it = s.as_bytes().iter().copied().peekable();
    while let Some(b) = it.next() {
        if b != b'\\' {
            out.push(b);
            continue;
        }
        match it.next()? {
            b'x' => {
                let h1 = it.next()? as char;
                let h2 = it.next()? as char;
                out.push(u8::from_str_radix(&format!("{}{}", h1, h2), 16).ok()?);
            }
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'\\' => out.push(b'\\'),
            d @ b'0'..=b'7' => {
                let mut oct = String::new();
                oct.push(d as char);
                for _ in 0..2 {
                    if matches!(it.peek(), Some(b'0'..=b'7')) {
                        oct.push(it.next()? as char);
                    }
                }
                out.push(u8::from_str_radix(&oct, 8).ok()?);
            }
            other => out.push(other),
        }
    }
    Some(out)
}

fn clean_field(s: &str) -> String {
    s.replace('|', "/").replace('\n', " ").replace('\r', " ").trim().to_string()
}

fn html_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}
