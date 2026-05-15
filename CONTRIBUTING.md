# Contributing

感谢你愿意参与 FileTruth。

## 可以贡献什么

欢迎提交：

- 新文件格式 magic 规则
- 错误识别样本和复现步骤
- 性能优化
- Windows / Linux / macOS 打包改进
- 文档、教程、示例
- CI / Release 自动化改进

## 开发环境

```bash
git clone https://github.com/your-name/filetruth.git
cd filetruth
cargo build
```

提交前建议运行：

```bash
cargo fmt
cargo clippy --all-targets --all-features
cargo test
cargo build --release
```

## 添加 Magic 规则

优先使用规则文件，不要直接把大量规则写进 Rust 代码。

规则格式：

```text
ext1,ext2|mime|offset|hex bytes|name
```

示例：

```text
abc|application/x-abc|0|41 42 43 00|ABC format
```

如果规则来自公开资料，请在 PR 中说明来源和测试样本。

## Bug Report

请尽量提供：

- 操作系统和版本
- `filetruth --help` 输出
- 使用的命令
- 实际输出
- 期望输出
- 样本文件，或至少前 64 字节十六进制内容

查看文件头示例：

Windows PowerShell：

```powershell
Format-Hex .\sample.bin -Count 64
```

Linux / macOS：

```bash
xxd -l 64 sample.bin
```

## Pull Request 规范

建议标题：

```text
fix: correct webp detection
feat: add custom rule command
rules: add abc format
```

PR 内容建议包含：

- 修改原因
- 测试方法
- 兼容性影响
- 是否影响 CLI 输出格式

## 代码风格

- 保持运行时零依赖，除非收益非常明显。
- 大量格式规则应放在外部规则文件或转换器中。
- 避免完整读取大文件。
- CLI 输出要适合人读，也要适合脚本处理。
- 错误信息尽量明确、短小、可操作。
