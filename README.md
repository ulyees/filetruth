# FileTruth

一个极轻量的真实文件后缀检测工具。

FileTruth 会读取文件头部魔数，判断文件的真实类型，并检查当前文件后缀是否匹配。它适合用来发现伪装后缀、缺失后缀、错误后缀的文件。

例如，一个文件叫 `fake.jpg`，但内容实际是 PDF，FileTruth 会提示真实后缀应为 `.pdf`。

---

## 特性

- 极轻量 Rust CLI 工具
- 双击 exe 显示完整教程，不会一闪而过
- 命令行调用支持全部功能
- 支持单文件检测
- 支持目录扫描
- 支持递归扫描
- 支持 JSON Lines 输出
- 支持联网更新更全面的魔数规则库
- 支持一条命令添加自定义魔数
- 支持 `??` / `**` 通配字节
- 支持固定偏移匹配
- 支持范围搜索匹配
- 支持 ZIP 容器类型二次识别，例如 `docx`、`xlsx`、`pptx`、`apk`、`jar`、`epub`、`odt`、`ods`、`odp`
- 发现 `MISMATCH` 或 `MISSING` 时返回码为 `1`，适合脚本、批处理和 CI

---

## 适用场景

- 检查文件真实格式
- 批量排查错误后缀
- 检查伪装文件
- 给无后缀文件补充建议后缀
- 给下载目录、素材目录、数据集做格式扫描
- 给自定义私有格式添加魔数识别规则

---

## 快速开始

### Windows

进入 exe 所在目录：

```bat
filetruth.exe test.png
```

检测目录：

```bat
filetruth.exe scan -r D:\Downloads
```

路径有空格时需要加英文双引号：

```bat
filetruth.exe "D:\My Files\test.png"
filetruth.exe scan -r "D:\My Downloads"
```

### Linux / macOS

```bash
./filetruth test.png
./filetruth scan -r ~/Downloads
```

---

## 双击 exe 说明

Windows 下直接双击 `filetruth.exe` 时，不会执行检测，而是显示完整教程和命令帮助。

双击模式只适合查看教程。  
真正检测、更新规则、添加规则，请在 `cmd` 或 `PowerShell` 中调用命令。

---

## 命令总览

```txt
filetruth <file/dir>...                         快速检测，默认等同于 scan
filetruth scan [OPTIONS] <file/dir>...          检测文件或目录
filetruth check [OPTIONS] <file/dir>...         scan 的别名
filetruth update [OPTIONS]                      联网更新魔数规则库
filetruth add --ext <ext> --hex <hex> [OPTIONS] 新增自定义魔数规则
filetruth where                                 显示默认规则库路径
filetruth help                                  显示完整帮助
filetruth help scan                             显示检测命令帮助
filetruth help update                           显示更新命令帮助
filetruth help add                              显示添加规则帮助
filetruth help rules                            显示规则格式帮助
filetruth help examples                         显示常见示例
filetruth version                               显示版本
```

---

## 检测文件

最简单用法：

```bat
filetruth.exe test.png
```

完整写法：

```bat
filetruth.exe scan test.png
```

也可以使用 `check`：

```bat
filetruth.exe check test.png
```

检测多个文件：

```bat
filetruth.exe a.png b.jpg c.pdf
```

检测目录：

```bat
filetruth.exe scan D:\Downloads
```

递归扫描目录：

```bat
filetruth.exe scan -r D:\Downloads
```

输出 JSON Lines：

```bat
filetruth.exe scan --json -r D:\Downloads
```

保存 JSON 结果：

```bat
filetruth.exe scan --json -r D:\Downloads > result.jsonl
```

指定最大读取大小：

```bat
filetruth.exe scan --max-read 1mb bigfile.bin
```

也可以写成：

```bat
filetruth.exe scan --max-read=1mb bigfile.bin
```

指定规则库：

```bat
filetruth.exe scan --db D:\Tools\filetruth.magic test.bin
```

也可以写成：

```bat
filetruth.exe scan --db=D:\Tools\filetruth.magic test.bin
```

---

## 检测参数

```txt
-r, --recursive       递归扫描目录
--json                输出 JSON Lines
--db <path>           指定规则库路径
--max-read <size>     每个文件最多读取多少字节，默认 512kb
-h, --help            显示帮助
```

`--max-read` 支持：

```txt
64kb
512kb
1mb
1048576
```

为了保持轻量和速度，程序默认只读取文件前部内容。大多数格式的魔数都在文件开头或固定偏移位置。

---

## 输出说明

普通输出示例：

```txt
STATUS    CURRENT  REAL     TYPE                               PATH
------------------------------------------------------------------------------------------------
OK        png      png      PNG image                          test.png
MISMATCH  jpg      pdf      PDF document                       fake.jpg  -> .pdf
MISSING   -        png      PNG image                          no_ext  -> .png
UNKNOWN   bin      ?        unknown                            data.bin
```

状态含义：

```txt
OK        当前后缀正确
MISMATCH  当前后缀和真实类型不一致
MISSING   文件没有后缀
UNKNOWN   未识别
```

其中：

```txt
CURRENT   当前文件后缀
REAL      识别出的真实建议后缀
TYPE      文件类型名称
PATH      文件路径
```

当状态是 `MISMATCH` 或 `MISSING` 时，输出末尾会显示建议后缀：

```txt
-> .pdf
-> .png
```

---

## JSON 输出

命令：

```bat
filetruth.exe scan --json test.png
```

输出示例：

```json
{"path":"test.png","status":"OK","current":"png","real":"png","mime":"image/png","name":"PNG image","source":"builtin"}
```

未识别时：

```json
{"path":"data.bin","status":"UNKNOWN","current":"bin"}
```

JSON Lines 适合脚本逐行处理。

---

## 返回码

```txt
0   全部文件正常，或者只是显示帮助
1   发现 MISMATCH 或 MISSING
2   参数错误、读取失败、下载失败、规则错误等
```

批处理示例：

```bat
filetruth.exe scan -r D:\Downloads
if errorlevel 1 echo Found mismatched or missing extensions.
```

PowerShell 示例：

```powershell
.\filetruth.exe scan -r D:\Downloads
if ($LASTEXITCODE -eq 1) {
    Write-Host "Found mismatched or missing extensions."
}
```

---

## 更新魔数规则库

FileTruth 内置了一组常见格式的核心规则。  
如果你想覆盖更多格式，可以联网更新规则库：

```bat
filetruth.exe update
```

更新成功后，会生成：

```txt
filetruth.magic
```

默认位置是 exe 同目录。

查看规则库位置：

```bat
filetruth.exe where
```

指定输出路径：

```bat
filetruth.exe update --db D:\Tools\filetruth.magic
```

指定下载地址：

```bat
filetruth.exe update --url https://raw.githubusercontent.com/apache/tika/master/tika-core/src/main/resources/org/apache/tika/mime/tika-mimetypes.xml
```

说明：

- 默认更新源是 Apache Tika 的 `tika-mimetypes.xml`
- 程序会把 Tika XML 转换为 FileTruth 的轻量文本规则格式
- Windows 需要 PowerShell 或 pwsh
- Linux/macOS 需要 curl 或 wget

---

## 自定义魔数

推荐使用 `add` 命令添加规则，因为它会先校验格式，再写入规则库。

### 添加简单规则

```bat
filetruth.exe add --ext abc --hex "41 42 43 00" --name "ABC format"
```

### 添加 MIME

```bat
filetruth.exe add --ext abc --mime application/x-abc --hex "41 42 43 00" --name "ABC format"
```

### 指定固定偏移

```bat
filetruth.exe add --ext myfmt --offset 8 --hex "DE AD BE EF" --name "My Format"
```

### 使用范围搜索

```bat
filetruth.exe add --ext emb --offset search:0:4096 --hex "DE AD ?? EF" --name "Embedded Format"
```

### 写入指定规则库

```bat
filetruth.exe add --db D:\Tools\filetruth.magic --ext abc --hex "41 42 43 00" --name "ABC format"
```

---

## 规则文件格式

`filetruth.magic` 是纯文本文件，一行一条规则。

格式：

```txt
ext1,ext2|mime|offset|hex bytes|name
```

字段说明：

```txt
ext1,ext2   建议后缀，可以写多个，用英文逗号分隔
mime        MIME 类型
offset      固定偏移，或者 search:start:end
hex bytes   十六进制字节，空格分隔
name        类型名称
```

示例：

```txt
png|image/png|0|89 50 4E 47 0D 0A 1A 0A|PNG image
jpg,jpeg,jpe|image/jpeg|0|FF D8 FF|JPEG image
webp|image/webp|0|52 49 46 46 ?? ?? ?? ?? 57 45 42 50|WebP image
tar|application/x-tar|257|75 73 74 61 72|TAR archive
myfmt|application/x-myfmt|0|DE AD ?? EF|My custom format
```

### offset 写法

固定偏移：

```txt
0
8
128
257
32769
```

搜索范围：

```txt
search:0:4096
search:128:8192
```

### 通配字节

`??` 或 `**` 表示任意字节。

例如 WebP：

```txt
webp|image/webp|0|52 49 46 46 ?? ?? ?? ?? 57 45 42 50|WebP image
```

含义是：

```txt
RIFF + 任意 4 字节 + WEBP
```

---

## 默认规则库路径

默认规则库路径优先级：

```txt
1. 命令中的 --db <path>
2. 环境变量 FILETRUTH_DB
3. exe 同目录的 filetruth.magic
```

查看当前默认路径：

```bat
filetruth.exe where
```

设置长期默认规则库，PowerShell：

```powershell
setx FILETRUTH_DB "D:\Tools\filetruth.magic"
```

设置后需要重新打开终端。

---

## 内置核心识别范围

即使没有 `filetruth.magic`，程序也内置了常见格式规则，包括：

```txt
png, jpg, jpeg, gif, webp, bmp, tif, tiff
pdf, zip, rar, 7z, gz, bz2, xz, zst, tar
mp3, flac, wav, avi, mp4, m4v, mkv, webm
sqlite, sqlite3, db
exe, dll, sys, scr
elf, so, out
class, wasm, rtf, ico, cur, psd, iso, dcm
```

还会对部分 ZIP 容器做额外识别：

```txt
docx, xlsx, pptx, apk, jar, epub, odt, ods, odp
```

也会做低置信度文本识别：

```txt
html, xml, json, txt
```

---

## 常见使用场景

### 1. 检查一个图片是否真的 PNG

```bat
filetruth.exe test.png
```

### 2. 检查伪装文件

```bat
filetruth.exe fake.jpg
```

如果真实类型是 PDF，会输出类似：

```txt
MISMATCH  jpg      pdf      PDF document  fake.jpg  -> .pdf
```

### 3. 给无后缀文件找建议后缀

```bat
filetruth.exe unknown_file
```

如果真实类型是 PNG，会输出：

```txt
MISSING   -        png      PNG image  unknown_file  -> .png
```

### 4. 批量扫描下载目录

```bat
filetruth.exe scan -r D:\Downloads
```

### 5. 脚本处理 JSON

```bat
filetruth.exe scan --json -r D:\Downloads > result.jsonl
```

### 6. 更新更全面规则库

```bat
filetruth.exe update
```

### 7. 添加私有格式

```bat
filetruth.exe add --ext datx --offset 0 --hex "44 41 54 58" --name "DATX private format"
```

---

## 编译

安装 Rust 后：

```bash
cargo build --release
```

输出位置：

```txt
target/release/filetruth
target/release/filetruth.exe
```

Windows 下如果项目包含 `build.rs` 和 `assets/app.ico`，编译出的 exe 会带图标。

---

## 推荐发布方式

源码仓库只保留必要文件：

```txt
filetruth/
├─ assets/
│  └─ app.ico
├─ src/
│  ├─ main.rs
│  └─ magic_db.rs
├─ .gitignore
├─ Cargo.toml
├─ Cargo.lock
├─ build.rs
├─ README.md
├─ LICENSE-MIT
└─ LICENSE-APACHE
```

如果想更精简，也可以只使用单许可证：

```txt
LICENSE
```

并在 `Cargo.toml` 中改成对应许可证。

不建议把下面内容提交到 GitHub 源码仓库：

```txt
target/
dist/
*.exe
*.dll
*.pdb
*.zip
*.tar.gz
filetruth.magic
*.download.tmp
*.tmp
```

这些应该放到 GitHub Release，或者由用户本地生成。

---

## 推荐 .gitignore

```gitignore
/target/
/dist/

*.exe
*.dll
*.pdb
*.lib
*.exp

*.zip
*.tar.gz
*.tgz
*.7z

filetruth.magic
*.download.tmp

*.tmp
*.bak
*.log

.DS_Store
Thumbs.db
```

---

## 上传 GitHub

第一次上传：

```bash
git init
git add .
git commit -m "Initial release"
git branch -M main
git remote add origin https://github.com/你的用户名/filetruth.git
git push -u origin main
```

如果已经上传过多余文件，先加入 `.gitignore`，然后从 Git 追踪中移除：

```bash
git rm -r --cached target
git rm -r --cached dist
git rm --cached filetruth.magic
git rm --cached *.exe
git rm --cached *.zip
git rm --cached *.tar.gz
git add .gitignore README.md
git commit -m "Clean repository and update README"
git push
```

如果某些文件不存在，命令报错可以忽略，或者逐个执行。

Windows CMD 可以加 `2>nul` 忽略不存在文件的报错：

```bat
git rm -r --cached target 2>nul
git rm -r --cached dist 2>nul
git rm --cached filetruth.magic 2>nul
git rm --cached *.exe 2>nul
git rm --cached *.zip 2>nul
git rm --cached *.tar.gz 2>nul
git add .gitignore README.md
git commit -m "Clean repository and update README"
git push
```

---

## 发布 exe

不要把 exe 直接提交到仓库。

正确做法：

1. 本地构建：

```bash
cargo build --release
```

2. 打包：

```txt
filetruth.exe
README.md
LICENSE
```

压缩成：

```txt
filetruth-v0.2.0-windows-x86_64.zip
```

3. 上传到 GitHub Releases。

---

## 设计取舍

FileTruth 追求的是：

```txt
轻量
快速
绿色
可离线使用
可联网更新规则
可手动扩展规则
适合命令行和脚本调用
```

因此它没有内置大型依赖，也没有复杂 GUI。  
双击 exe 只显示教程，真正功能通过命令行使用。

---

## License

MIT OR Apache-2.0