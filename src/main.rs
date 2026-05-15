mod magic_db;

use magic_db::{convert_tika_xml_to_rules, current_ext, default_rules, detect_file, load_rules, parse_rules, status};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command};

const APP: &str = "filetruth";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const TIKA_URL: &str = "https://raw.githubusercontent.com/apache/tika/master/tika-core/src/main/resources/org/apache/tika/mime/tika-mimetypes.xml";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        eprintln!();
        eprintln!("Try `{APP} help` or double-click the exe to view the full tutorial.");
        process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = env::args().skip(1).collect();

    // Windows 双击 exe 时没有参数。这里直接显示完整教程，并暂停，避免窗口一闪而过。
    if args.is_empty() {
        full_help();
        pause_when_no_args();
        return Ok(());
    }

    if args[0] == "-h" || args[0] == "--help" {
        full_help();
        return Ok(());
    }

    if args[0] == "-V" || args[0] == "--version" || args[0] == "version" {
        println!("{APP} {VERSION}");
        return Ok(());
    }

    let cmd = match args[0].as_str() {
        "scan" | "check" | "update" | "add" | "where" | "help" => args.remove(0),
        _ => "scan".into(), // 兼容旧用法：filetruth a.png / filetruth -r D:\Downloads
    };

    match cmd.as_str() {
        "scan" | "check" => scan(args),
        "update" => update(args),
        "add" => add(args),
        "where" => {
            if args.iter().any(|a| a == "-h" || a == "--help") {
                help_where();
            } else {
                println!("{}", db_path(None).display());
            }
            Ok(())
        }
        "help" => help_cmd(args),
        _ => unreachable!(),
    }
}

fn scan(args: Vec<String>) -> Result<(), String> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        help_scan();
        return Ok(());
    }

    let mut recursive = false;
    let mut json = false;
    let mut db = None;
    let mut max_read = 512 * 1024usize;
    let mut paths = Vec::new();

    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-r" | "--recursive" => recursive = true,
            "--json" => json = true,
            "--db" => db = Some(PathBuf::from(it.next().ok_or("--db needs path")?)),
            "--max-read" => max_read = parse_size(&it.next().ok_or("--max-read needs size")?).ok_or("bad --max-read")?,
            _ if a.starts_with("--db=") => db = Some(PathBuf::from(&a[5..])),
            _ if a.starts_with("--max-read=") => max_read = parse_size(&a[11..]).ok_or("bad --max-read")?,
            _ if a.starts_with('-') => return Err(format!("unknown scan option `{a}`")),
            _ => paths.push(PathBuf::from(a)),
        }
    }

    if paths.is_empty() {
        help_scan();
        return Err("no input file or directory".into());
    }

    let db_path = db_path(db);
    let mut rules = default_rules();
    rules.extend(load_rules(&db_path).map_err(|e| format!("load {} failed: {e}", db_path.display()))?);

    let mut files = Vec::new();
    let mut collect_errors = Vec::new();

    for p in &paths {
        if let Err(e) = collect(p, recursive, &mut files) {
            collect_errors.push(format!("{}: {e}", p.display()));
        }
    }

    for e in &collect_errors {
        eprintln!("warning: {e}");
    }

    if files.is_empty() {
        return Err(format!(
            "no files found. current dir: {}\nTip: use an absolute path, or cd into the file directory first.",
            env::current_dir().unwrap_or_default().display()
        ));
    }

    let mut bad = 0usize;
    if !json {
        println!("{:<9} {:<8} {:<8} {:<34} {}", "STATUS", "CURRENT", "REAL", "TYPE", "PATH");
        println!("{}", "-".repeat(96));
    }

    for p in files {
        let hit = detect_file(&p, &rules, max_read).map_err(|e| format!("{}: {e}", p.display()))?;
        let st = status(&p, hit.as_ref());
        if st == "MISMATCH" || st == "MISSING" { bad += 1; }

        if json {
            if let Some(h) = hit {
                println!(
                    "{{\"path\":\"{}\",\"status\":\"{}\",\"current\":\"{}\",\"real\":\"{}\",\"mime\":\"{}\",\"name\":\"{}\",\"source\":\"{}\"}}",
                    esc(&p.display().to_string()), st, esc(&current_ext(&p)), esc(&h.ext), esc(&h.mime), esc(&h.name), esc(&h.source)
                );
            } else {
                println!("{{\"path\":\"{}\",\"status\":\"UNKNOWN\",\"current\":\"{}\"}}", esc(&p.display().to_string()), esc(&current_ext(&p)));
            }
        } else if let Some(h) = hit {
            let tip = if st == "MISMATCH" || st == "MISSING" { format!("  -> .{}", h.ext) } else { String::new() };
            println!("{:<9} {:<8} {:<8} {:<34} {}{}", st, nz(&current_ext(&p)), h.ext, trim(&h.name, 34), p.display(), tip);
        } else {
            println!("{:<9} {:<8} {:<8} {:<34} {}", "UNKNOWN", nz(&current_ext(&p)), "?", "unknown", p.display());
        }
    }

    // 方便 CI / 脚本：发现缺失后缀或后缀不匹配时返回 1。
    if bad > 0 { process::exit(1); }
    Ok(())
}

fn update(args: Vec<String>) -> Result<(), String> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        help_update();
        return Ok(());
    }

    let mut url = TIKA_URL.to_string();
    let mut db = None;
    let mut raw = false;

    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--url" => url = it.next().ok_or("--url needs value")?,
            "--db" => db = Some(PathBuf::from(it.next().ok_or("--db needs path")?)),
            "--raw" => raw = true,
            _ if a.starts_with("--url=") => url = a[6..].to_string(),
            _ if a.starts_with("--db=") => db = Some(PathBuf::from(&a[5..])),
            _ => return Err(format!("unknown update option `{a}`")),
        }
    }

    let db_path = db_path(db);
    let tmp = db_path.with_extension("download.tmp");

    println!("downloading rules...");
    println!("source: {url}");

    download(&url, &tmp).map_err(|e| format!("download failed: {e}"))?;
    let data = fs::read_to_string(&tmp).map_err(|e| format!("read temp failed: {e}"))?;
    let rules = if raw { data } else { convert_tika_xml_to_rules(&data) };

    // 基础校验，避免下载到 HTML 错误页也覆盖规则库。
    let parsed = parse_rules(&rules, "downloaded").map_err(|e| format!("downloaded rules invalid: {e}"))?;
    if parsed.len() < 10 {
        return Err("downloaded rule count is too small; abort".into());
    }

    if let Some(parent) = db_path.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    fs::write(&db_path, rules).map_err(|e| format!("write {} failed: {e}", db_path.display()))?;
    let _ = fs::remove_file(tmp);

    println!("updated {} rules -> {}", parsed.len(), db_path.display());
    println!("Now run: {APP} scan your_file_or_folder");
    Ok(())
}

fn add(args: Vec<String>) -> Result<(), String> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        help_add();
        return Ok(());
    }

    let mut db = None;
    let mut ext = None;
    let mut mime = "application/octet-stream".to_string();
    let mut offset = "0".to_string();
    let mut hex = None;
    let mut name = None;

    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--db" => db = Some(PathBuf::from(it.next().ok_or("--db needs path")?)),
            "--ext" => ext = Some(it.next().ok_or("--ext needs value")?),
            "--mime" => mime = it.next().ok_or("--mime needs value")?,
            "--offset" => offset = it.next().ok_or("--offset needs value")?,
            "--hex" => hex = Some(it.next().ok_or("--hex needs value")?),
            "--name" => name = Some(it.next().ok_or("--name needs value")?),
            _ if a.starts_with("--db=") => db = Some(PathBuf::from(&a[5..])),
            _ if a.starts_with("--ext=") => ext = Some(a[6..].to_string()),
            _ if a.starts_with("--mime=") => mime = a[7..].to_string(),
            _ if a.starts_with("--offset=") => offset = a[9..].to_string(),
            _ if a.starts_with("--hex=") => hex = Some(a[6..].to_string()),
            _ if a.starts_with("--name=") => name = Some(a[7..].to_string()),
            _ => return Err(format!("unknown add option `{a}`")),
        }
    }

    let ext = ext.ok_or("missing --ext")?;
    let hex = hex.ok_or("missing --hex")?;
    let name = name.unwrap_or_else(|| format!("{} file", ext));
    let line = format!("{}|{}|{}|{}|{}\n", ext, mime, offset, hex, name.replace('|', "/"));

    // 写入前先解析一次，保证新增规则可用。
    parse_rules(&line, "new-rule")?;

    let db_path = db_path(db);
    if let Some(parent) = db_path.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let mut f = OpenOptions::new().create(true).append(true).open(&db_path).map_err(|e| e.to_string())?;
    f.write_all(line.as_bytes()).map_err(|e| e.to_string())?;

    println!("added rule -> {}", db_path.display());
    println!("rule: {}", line.trim_end());
    Ok(())
}

fn help_cmd(args: Vec<String>) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("all") => full_help(),
        Some("scan") | Some("check") => help_scan(),
        Some("update") => help_update(),
        Some("add") => help_add(),
        Some("where") => help_where(),
        Some("rules") | Some("rule") => help_rules(),
        Some("examples") | Some("example") => help_examples(),
        Some("version") => println!("{APP} {VERSION}"),
        Some(other) => return Err(format!("unknown help topic `{other}`")),
    }
    Ok(())
}

fn db_path(custom: Option<PathBuf>) -> PathBuf {
    if let Some(p) = custom { return p; }
    if let Ok(p) = env::var("FILETRUTH_DB") { return PathBuf::from(p); }
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|x| x.join("filetruth.magic")))
        .unwrap_or_else(|| PathBuf::from("filetruth.magic"))
}

fn collect(path: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> io::Result<()> {
    let meta = fs::metadata(path)?;
    if meta.is_file() { out.push(path.to_path_buf()); }
    else if meta.is_dir() {
        for e in fs::read_dir(path)? {
            let p = e?.path();
            let m = fs::metadata(&p)?;
            if m.is_file() { out.push(p); }
            else if recursive && m.is_dir() { collect(&p, true, out)?; }
        }
    }
    Ok(())
}

fn download(url: &str, out: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        let ps_cmd = format!(
            "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest -UseBasicParsing -Uri '{}' -OutFile '{}'",
            url.replace('\'', "''"), out.display().to_string().replace('\'', "''")
        );

        for exe in ["powershell", "pwsh"] {
            let st = Command::new(exe)
                .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_cmd])
                .status();
            if matches!(st, Ok(s) if s.success()) {
                return Ok(());
            }
        }
    }
    #[cfg(not(windows))]
    {
        let st = Command::new("curl").args(["-L", "--fail", "--silent", "--show-error", "-o"])
            .arg(out).arg(url).status();
        if matches!(st, Ok(s) if s.success()) { return Ok(()); }
        let st = Command::new("wget").args(["-O"]).arg(out).arg(url).status()?;
        if st.success() { return Ok(()); }
    }
    Err(io::Error::new(io::ErrorKind::Other, "no working downloader found. Windows needs PowerShell; Linux/macOS needs curl or wget"))
}

fn parse_size(s: &str) -> Option<usize> {
    let x = s.trim().to_ascii_lowercase();
    let (n, m) = if let Some(v) = x.strip_suffix("mb") { (v, 1024 * 1024) }
    else if let Some(v) = x.strip_suffix('m') { (v, 1024 * 1024) }
    else if let Some(v) = x.strip_suffix("kb") { (v, 1024) }
    else if let Some(v) = x.strip_suffix('k') { (v, 1024) }
    else { (x.as_str(), 1) };
    n.parse::<usize>().ok()?.checked_mul(m)
}

fn trim(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.into() } else { format!("{}…", s.chars().take(n - 1).collect::<String>()) }
}
fn nz(s: &str) -> String { if s.is_empty() { "-".into() } else { s.into() } }
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

#[cfg(windows)]
fn pause_when_no_args() {
    println!();
    println!("双击模式只显示教程。真正检测、更新、添加规则请在命令行中调用。");
    println!("按 Enter 退出...");
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
}

#[cfg(not(windows))]
fn pause_when_no_args() {}

fn full_help() {
    println!(r#"FileTruth - 真实文件后缀检测工具

定位：
  双击 exe：显示这份教程和完整命令帮助。
  命令行调用：使用全部功能，包括检测、递归扫描、JSON 输出、联网更新魔数库、添加自定义魔数。

常用命令：
  filetruth.exe test.png
  filetruth.exe scan test.png
  filetruth.exe scan -r D:\Downloads
  filetruth.exe scan --json -r D:\Downloads
  filetruth.exe update
  filetruth.exe add --ext abc --hex "41 42 43 00" --name "ABC format"
  filetruth.exe where

命令总览：
  scan/check      检测文件真实类型。默认命令，可省略 scan。
  update          联网下载 Apache Tika 规则并转换为 filetruth.magic。
  add             追加一条自定义魔数规则。
  where           显示默认规则库 filetruth.magic 的路径。
  help            显示帮助。支持 help scan/update/add/rules/examples。
  version         显示版本。

检测命令：
  filetruth.exe <file/dir>...
  filetruth.exe scan [OPTIONS] <file/dir>...
  filetruth.exe check [OPTIONS] <file/dir>...

检测参数：
  -r, --recursive       递归扫描目录。
  --json                输出 JSON Lines，适合脚本处理。
  --db <path>           指定规则库路径。不指定时使用 exe 同目录的 filetruth.magic。
  --max-read <size>     每个文件最多读取多少字节。默认 512kb。示例：64kb、1mb、1048576。

检测结果状态：
  OK        当前后缀正确。
  MISMATCH  当前后缀和真实类型不一致，会提示建议后缀。
  MISSING   文件没有后缀，会提示建议后缀。
  UNKNOWN   未识别。

更新规则库：
  filetruth.exe update
  filetruth.exe update --db D:\Tools\filetruth.magic
  filetruth.exe update --url https://example.com/tika-mimetypes.xml

自定义魔数：
  filetruth.exe add --ext abc --hex "41 42 43 00" --name "ABC format"
  filetruth.exe add --ext myfmt --offset 8 --hex "DE AD BE EF" --name "My Format"
  filetruth.exe add --ext emb --offset search:0:4096 --hex "DE AD ?? EF" --name "Embedded Format"

规则格式：
  ext1,ext2|mime|offset|hex bytes, ?? wildcard|name

规则示例：
  png|image/png|0|89 50 4E 47 0D 0A 1A 0A|PNG image
  jpg,jpeg|image/jpeg|0|FF D8 FF|JPEG image
  tar|application/x-tar|257|75 73 74 61 72|TAR archive
  myfmt|application/x-myfmt|0|DE AD ?? EF|My custom format

实用提示：
  1. 双击 exe 只用于看教程。检测文件请打开 cmd/PowerShell 后输入命令。
  2. 路径有空格时请加英文双引号。
  3. filetruth.magic 放在 exe 同目录时会自动加载。
  4. 也可以设置环境变量 FILETRUTH_DB 指定默认规则库。
  5. 发现 MISMATCH/MISSING 时，程序返回码为 1，适合 CI 或批处理。

更多帮助：
  filetruth.exe help scan
  filetruth.exe help update
  filetruth.exe help add
  filetruth.exe help rules
  filetruth.exe help examples
"#);
    println!("版本：{APP} {VERSION}");
    println!("默认规则库路径：{}", db_path(None).display());
}

fn help_scan() {
    println!(r#"scan/check - 检测文件真实类型

用法：
  filetruth.exe <file/dir>...
  filetruth.exe scan [OPTIONS] <file/dir>...
  filetruth.exe check [OPTIONS] <file/dir>...

参数：
  -r, --recursive       递归扫描目录。
  --json                输出 JSON Lines。
  --db <path>           指定规则库路径。
  --max-read <size>     最大读取大小。默认 512kb。支持 64kb、1mb、1048576。
  -h, --help            显示本帮助。

例子：
  filetruth.exe test.png
  filetruth.exe fake.jpg
  filetruth.exe scan -r D:\Downloads
  filetruth.exe scan --json -r D:\Downloads > result.jsonl
  filetruth.exe scan --max-read 1mb bigfile.bin
  filetruth.exe scan --db D:\Tools\filetruth.magic test.bin

输出状态：
  OK        后缀正确。
  MISMATCH  后缀不匹配。
  MISSING   没有后缀。
  UNKNOWN   未识别。
"#);
}

fn help_update() {
    println!(r#"update - 联网更新魔数规则库

用法：
  filetruth.exe update [OPTIONS]

参数：
  --db <path>       输出规则库路径。默认 exe 同目录 filetruth.magic。
  --url <url>       自定义下载地址。默认下载 Apache Tika tika-mimetypes.xml。
  --raw             不转换，直接保存下载内容。通常不要使用。
  -h, --help        显示本帮助。

例子：
  filetruth.exe update
  filetruth.exe update --db D:\Tools\filetruth.magic
  filetruth.exe update --url https://raw.githubusercontent.com/apache/tika/master/tika-core/src/main/resources/org/apache/tika/mime/tika-mimetypes.xml

说明：
  update 会下载 Apache Tika 的 MIME/magic 规则 XML，转换为 FileTruth 的轻量文本规则格式。
  Windows 需要 PowerShell；Linux/macOS 需要 curl 或 wget。
"#);
}

fn help_add() {
    println!(r#"add - 新增自定义魔数规则

用法：
  filetruth.exe add --ext <ext> --hex <hex> [OPTIONS]

必填：
  --ext <ext>       后缀，可写多个：jpg,jpeg。
  --hex <hex>       魔数字节，空格分隔，支持 ?? 通配符。

可选：
  --mime <mime>     MIME 类型，默认 application/octet-stream。
  --offset <value>  固定偏移或搜索范围。默认 0。
  --name <name>     类型名称。
  --db <path>       规则库路径。
  -h, --help        显示本帮助。

offset 写法：
  0                 从文件开头第 0 字节匹配。
  8                 从第 8 字节匹配。
  257               TAR 常用偏移。
  search:0:4096     在 0 到 4096 字节范围内搜索。

例子：
  filetruth.exe add --ext abc --hex "41 42 43 00" --name "ABC format"
  filetruth.exe add --ext jpg,jpeg --mime image/jpeg --hex "FF D8 FF" --name "JPEG image"
  filetruth.exe add --ext myfmt --offset 8 --hex "DE AD BE EF" --name "My Format"
  filetruth.exe add --ext emb --offset search:0:4096 --hex "DE AD ?? EF" --name "Embedded Format"
"#);
}

fn help_where() {
    println!(r#"where - 显示默认规则库路径

用法：
  filetruth.exe where

说明：
  默认规则库路径优先级：
    1. --db <path> 参数，仅对当前命令生效。
    2. FILETRUTH_DB 环境变量。
    3. exe 同目录 filetruth.magic。

当前默认规则库路径："#);
    println!("{}", db_path(None).display());
}

fn help_rules() {
    println!(r#"规则文件格式

一行一条规则：
  ext1,ext2|mime|offset|hex bytes, ?? wildcard|name

字段说明：
  ext1,ext2       建议后缀，可以有多个，用英文逗号分隔。
  mime            MIME 类型。
  offset          固定偏移，如 0、8、257；或 search:start:end。
  hex bytes       十六进制字节，空格分隔。?? 或 ** 表示任意字节。
  name            类型名称。

示例：
  png|image/png|0|89 50 4E 47 0D 0A 1A 0A|PNG image
  jpg,jpeg,jpe|image/jpeg|0|FF D8 FF|JPEG image
  webp|image/webp|0|52 49 46 46 ?? ?? ?? ?? 57 45 42 50|WebP image
  tar|application/x-tar|257|75 73 74 61 72|TAR archive
  myfmt|application/x-myfmt|0|DE AD ?? EF|My custom format

添加方式：
  1. 推荐：使用 filetruth.exe add 命令，能自动校验格式。
  2. 进阶：直接编辑 filetruth.magic。

注意：
  规则越具体越好。普通 ZIP、DOCX、XLSX、PPTX、APK、JAR 等容器格式会进行额外识别。
"#);
}

fn help_examples() {
    println!(r#"常见使用场景

1. 检测单个文件：
  filetruth.exe test.png

2. 检测后缀伪装：
  filetruth.exe fake.jpg

3. 递归扫描下载目录：
  filetruth.exe scan -r D:\Downloads

4. 输出 JSON 供脚本处理：
  filetruth.exe scan --json -r D:\Downloads > result.jsonl

5. 联网更新更全面的规则库：
  filetruth.exe update

6. 查看规则库在哪里：
  filetruth.exe where

7. 新增自定义格式：
  filetruth.exe add --ext abc --hex "41 42 43 00" --name "ABC format"

8. 路径有空格时：
  filetruth.exe "D:\My Files\test.png"
  filetruth.exe scan -r "D:\My Downloads"

9. 使用指定规则库：
  filetruth.exe scan --db D:\Tools\filetruth.magic test.bin

10. 设置长期默认规则库，PowerShell：
  setx FILETRUTH_DB "D:\Tools\filetruth.magic"
"#);
}
