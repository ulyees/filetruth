# Magic Rule Guide

FileTruth 的外部规则库文件默认叫：

```text
filetruth.magic
```

默认位置在可执行文件同目录。你也可以使用：

```bash
filetruth where
```

查看实际路径。

## 规则格式

每行一条规则：

```text
ext1,ext2|mime|offset|hex bytes|name
```

示例：

```text
png|image/png|0|89 50 4E 47 0D 0A 1A 0A|PNG image
jpg,jpeg,jpe|image/jpeg|0|FF D8 FF|JPEG image
pdf|application/pdf|0|25 50 44 46 2D|PDF document
tar|application/x-tar|257|75 73 74 61 72|TAR archive
myfmt|application/x-myfmt|0|DE AD ?? EF|My custom format
```

## 字段说明

### 1. 后缀

```text
jpg,jpeg,jpe
```

多个后缀用英文逗号分隔。第一项会作为推荐后缀输出。

例如：

```text
jpg,jpeg|image/jpeg|0|FF D8 FF|JPEG image
```

如果当前文件名是 `photo.jpeg`，状态是 `OK`。如果当前文件名是 `photo.png`，状态是 `MISMATCH`，推荐 `.jpg`。

### 2. MIME

```text
image/png
```

MIME 主要用于 JSON 输出和信息展示。

### 3. Offset

固定偏移：

```text
0
```

表示从文件第 0 个字节开始匹配。

非零偏移：

```text
257
```

例如 TAR 的 `ustar` 标记常见于偏移 257。

范围搜索：

```text
search:0:4096
```

表示在文件头前 4096 字节内搜索对应魔数。

### 4. Hex Bytes

普通十六进制：

```text
89 50 4E 47 0D 0A 1A 0A
```

支持 `??` 作为任意字节：

```text
52 49 46 46 ?? ?? ?? ?? 57 45 42 50
```

上面是 WebP 的典型规则。RIFF 文件第 4 到第 7 字节是文件长度，不能固定，所以使用通配符。

### 5. Name

```text
PNG image
```

用于显示。不要包含 `|`，如果要描述多个信息，建议用 `/` 或 `-`。

## 推荐添加方式

优先使用命令添加，避免格式写错：

```bash
filetruth add --ext abc --hex "41 42 43 00" --name "ABC format"
```

指定 MIME：

```bash
filetruth add --ext abc --mime application/x-abc --hex "41 42 43 00" --name "ABC format"
```

指定偏移：

```bash
filetruth add --ext abc --offset 8 --hex "DE AD BE EF" --name "ABC format"
```

范围搜索：

```bash
filetruth add --ext emb --offset search:0:4096 --hex "DE AD ?? EF" --name "Embedded marker"
```

## 手动编辑规则库

打开 `filetruth.magic`，直接追加：

```text
abc|application/x-abc|0|41 42 43 00|ABC format
```

保存后重新运行检测即可，不需要重新编译。

## 规则优先级

FileTruth 当前选择规则时主要依据：

1. ZIP 容器家族特殊识别优先，例如 DOCX、XLSX、PPTX、APK、JAR、EPUB。
2. 固定偏移匹配优先于范围搜索。
3. 偏移越靠前，匹配越稳定。
4. 魔数字节越长，一般越可靠。
5. 外部规则和内置规则会一起参与匹配。

如果某个格式误判，建议：

- 使用更长的 magic bytes。
- 使用更准确的 offset。
- 避免只用 1 到 2 个字节做判断。
- 对容器类格式添加专用检测逻辑，而不是只靠 ZIP 头。

## 好规则示例

```text
png|image/png|0|89 50 4E 47 0D 0A 1A 0A|PNG image
pdf|application/pdf|0|25 50 44 46 2D|PDF document
sqlite,sqlite3,db|application/vnd.sqlite3|0|53 51 4C 69 74 65 20 66 6F 72 6D 61 74 20 33 00|SQLite database
```

## 不推荐规则

过短：

```text
bad|application/x-bad|0|00|Bad rule
```

原因：太容易误判。

过宽泛搜索：

```text
bad|application/x-bad|search:0:1048576|41 42|Bad rule
```

原因：搜索范围太大且魔数太短，速度和准确率都不好。

## 在线更新规则库

```bash
filetruth update
```

默认会下载 Apache Tika 的 MIME 类型 XML，然后转换成 FileTruth 的轻量规则格式。

更新后规则库在：

```bash
filetruth where
```

显示的位置。

## 自定义规则库路径

单次使用：

```bash
filetruth scan --db ./my.magic test.bin
```

长期使用环境变量：

```bash
FILETRUTH_DB=./my.magic filetruth scan test.bin
```

Windows PowerShell：

```powershell
$env:FILETRUTH_DB="D:\rules\my.magic"
filetruth.exe scan test.bin
```
