# FileTruth

> Tiny real file extension detector with online-updatable magic rules.

FileTruth 是一个极轻量的命令行工具，用来检测文件的**真实类型 / 真实后缀**。它不会只相信文件名后缀，而是读取文件头魔数、容器特征和文本特征来判断文件真实格式。

适合用于：

- 批量检查下载目录里的伪装文件
- 判断图片、压缩包、文档、音视频是否后缀错误
- 在脚本、CI、文件管理工具中自动校验文件类型
- 学习和维护自己的 magic number 规则库


## 双击 exe 会显示教程

在 Windows 上直接双击 `filetruth.exe` 时，程序会输出完整使用教程、命令列表、规则格式和示例，并在底部等待按 Enter 退出，避免窗口一闪而过。

真正的检测、递归扫描、JSON 输出、联网更新规则库、添加自定义魔数等完整功能，请在 cmd 或 PowerShell 中调用：

```powershell
filetruth.exe test.png
filetruth.exe scan -r D:\Downloads
filetruth.exe update
filetruth.exe add --ext abc --hex "41 42 43 00" --name "ABC format"
```

查看完整帮助：

```powershell
filetruth.exe help
filetruth.exe help scan
filetruth.exe help update
filetruth.exe help add
filetruth.exe help rules
filetruth.exe help examples
```

## Features

- **极轻量**：运行时零第三方依赖，绿色单文件可执行程序。
- **快速检测**：默认只读取文件头部数据，不完整加载大文件。
- **后缀校验**：自动输出 `OK`、`MISMATCH`、`MISSING`、`UNKNOWN`。
- **递归扫描**：支持批量扫描文件夹。
- **JSON Lines 输出**：方便接入脚本、CI、GUI 或其他工具。
- **在线更新规则库**：`filetruth update` 可下载并转换 Apache Tika 的 magic 规则。
- **简易自定义规则**：`filetruth add --ext ... --hex ...` 一条命令即可添加。
- **可维护规则文件**：规则存储在 `filetruth.magic`，普通文本格式，容易修改和提交。
- **Windows exe 图标**：内置 `assets/app.ico`，release 构建时自动嵌入 exe。

## Preview

```text
STATUS    CURRENT  REAL     TYPE                               PATH
------------------------------------------------------------------------------------------------
OK        png      png      PNG image                          image.png
MISMATCH  jpg      pdf      PDF document                       fake.jpg  -> .pdf
MISSING   -        zip      ZIP archive                        archive  -> .zip
UNKNOWN   bin      ?        unknown                            data.bin
```

## Install

### Option 1: Download Release

从 GitHub Releases 下载对应平台的压缩包，解压后直接运行：

```powershell
filetruth.exe test.png
```

### Option 2: Build from Source

```bash
git clone https://github.com/your-name/filetruth.git
cd filetruth
cargo build --release
```

Windows 生成：

```text
target\release\filetruth.exe
```

Linux / macOS 生成：

```text
target/release/filetruth
```

## Quick Start

检测单个文件：

```bash
filetruth test.png
```

扫描多个文件：

```bash
filetruth a.png b.jpg c.bin
```

扫描目录：

```bash
filetruth scan ./downloads
```

递归扫描目录：

```bash
filetruth scan -r ./downloads
```

输出 JSON Lines：

```bash
filetruth scan --json -r ./downloads
```

查看规则库路径：

```bash
filetruth where
```

联网更新规则库：

```bash
filetruth update
```

添加自定义规则：

```bash
filetruth add --ext abc --hex "41 42 43 00" --name "ABC format"
```

## Commands

### `filetruth <file>...`

快捷检测文件。等价于 `filetruth scan <file>...`。

```bash
filetruth test.png
```

### `filetruth scan`

扫描文件或目录。

```bash
filetruth scan [OPTIONS] <file-or-dir>...
```

Options:

| Option | Description |
| --- | --- |
| `-r`, `--recursive` | 递归扫描目录 |
| `--json` | 输出 JSON Lines |
| `--db <path>` | 指定规则库路径 |
| `--max-read <size>` | 最大读取字节数，例如 `512kb`、`1mb` |

示例：

```bash
filetruth scan -r --json --max-read 1mb ./samples
```

### `filetruth update`

下载并转换在线 magic 规则，生成 `filetruth.magic`。

```bash
filetruth update
```

指定规则库输出路径：

```bash
filetruth update --db ./rules/filetruth.magic
```

使用自定义 XML 源：

```bash
filetruth update --url https://example.com/tika-mimetypes.xml
```

保留原始规则文本，不做转换：

```bash
filetruth update --raw --url https://example.com/filetruth.magic
```

### `filetruth add`

追加一条自定义 magic 规则。

```bash
filetruth add --ext foo --hex "DE AD BE EF" --name "Foo format"
```

带 MIME：

```bash
filetruth add --ext foo --mime application/x-foo --hex "DE AD BE EF" --name "Foo format"
```

指定偏移：

```bash
filetruth add --ext foo --offset 8 --hex "DE AD BE EF" --name "Foo format"
```

搜索范围匹配：

```bash
filetruth add --ext emb --offset search:0:4096 --hex "DE AD ?? EF" --name "Embedded marker"
```

### `filetruth where`

显示默认规则库路径。

```bash
filetruth where
```

默认规则库位置是 exe 同目录下的：

```text
filetruth.magic
```

也可以通过环境变量指定：

```bash
FILETRUTH_DB=/path/to/filetruth.magic filetruth scan test.bin
```

Windows PowerShell：

```powershell
$env:FILETRUTH_DB="D:\rules\filetruth.magic"
filetruth.exe scan test.bin
```

## Rule Format

规则文件是普通文本，每行一条规则：

```text
ext1,ext2|mime|offset|hex bytes|name
```

示例：

```text
png|image/png|0|89 50 4E 47 0D 0A 1A 0A|PNG image
jpg,jpeg|image/jpeg|0|FF D8 FF|JPEG image
pdf|application/pdf|0|25 50 44 46 2D|PDF document
tar|application/x-tar|257|75 73 74 61 72|TAR archive
myfmt|application/x-myfmt|0|DE AD ?? EF|My custom format
```

字段说明：

| Field | Example | Description |
| --- | --- | --- |
| `ext1,ext2` | `jpg,jpeg` | 允许的后缀，第一项为推荐后缀 |
| `mime` | `image/jpeg` | MIME 类型 |
| `offset` | `0` | 固定偏移位置 |
| `offset` | `search:0:4096` | 在指定范围内搜索魔数 |
| `hex bytes` | `FF D8 FF` | 十六进制字节 |
| `??` | `DE AD ?? EF` | 任意字节通配符 |
| `name` | `JPEG image` | 显示名称 |

更多规则说明见 [`docs/RULES.md`](docs/RULES.md)。

## Exit Code

| Code | Meaning |
| --- | --- |
| `0` | 所有检测文件正常，或只是显示帮助信息 |
| `1` | 发现 `MISMATCH` 或 `MISSING` |
| `2` | 参数错误、读取失败、规则库错误等 |

因此可以在 CI 中这样使用：

```bash
filetruth scan -r ./release-assets
```

如果发现后缀不匹配，命令会返回非 0 状态。

## Supported Detection

内置核心规则覆盖常见格式：

- 图片：PNG、JPEG、GIF、WebP、BMP、TIFF、ICO、PSD
- 文档：PDF、RTF、DOCX、XLSX、PPTX、ODT、ODS、ODP、EPUB
- 压缩包：ZIP、RAR、7Z、Gzip、Bzip2、XZ、Zstandard、TAR
- 音视频：MP3、FLAC、WAV、AVI、MP4、MKV、WebM
- 程序与二进制：EXE、DLL、ELF、WASM、Java Class
- 数据库与其他：SQLite、ISO、DICOM 等

运行 `filetruth update` 后，外部规则库会覆盖更多格式。

## Limitations

FileTruth 使用 magic number / 文件头 / 简单容器特征识别，速度快、体积小，但不是完整文件解析器。

可能存在以下情况：

- 某些格式本身没有稳定魔数，只能低置信度判断。
- 某些容器格式共享相同头部，例如 ZIP 派生格式，需要更多内部结构才能完全区分。
- 加密、截断、损坏、伪造文件可能无法准确识别。
- 文本类格式只能通过简单 sniff 判断，不能替代完整语法解析。

## Build Release Package

Windows：

```powershell
scripts\package_windows.ps1
```

Linux / macOS：

```bash
bash scripts/package_unix.sh
```

详细发布步骤见 [`docs/BUILD_AND_RELEASE.md`](docs/BUILD_AND_RELEASE.md)。

## Development

```bash
cargo fmt
cargo clippy --all-targets --all-features
cargo test
cargo build --release
```

## Contributing

欢迎提交规则、Bug 修复、性能优化和平台打包改进。见 [`CONTRIBUTING.md`](CONTRIBUTING.md)。

## License

Licensed under either of:

- Apache License, Version 2.0
- MIT license

at your option.
