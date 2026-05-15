# Security Policy

FileTruth 是本地命令行工具，不会主动上传用户文件内容。

## Supported Versions

目前只维护最新 minor 版本。

| Version | Supported |
| --- | --- |
| 0.2.x | Yes |
| < 0.2 | No |

## Reporting a Vulnerability

如果你发现安全问题，请不要直接公开可利用细节。建议通过 GitHub Security Advisory 或 Issue 联系维护者。

请提供：

- 影响版本
- 操作系统
- 复现命令
- 样本文件或最小复现数据
- 可能影响

## Scope

关注范围：

- 崩溃、panic、越界读取
- 恶意样本导致异常高 CPU / 内存占用
- 更新规则库时覆盖非预期路径
- 命令行参数注入风险

不属于安全漏洞但欢迎反馈：

- 某个文件格式误判
- 某些格式无法识别
- 规则库覆盖不够全面
