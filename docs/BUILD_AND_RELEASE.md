# Build, Icon, Package and GitHub Release Guide

本文档说明如何给 Windows exe 添加图标、如何本地打包、如何上传到 GitHub 开源发布。

## 1. 本地开发环境

安装 Rust：

```bash
rustc --version
cargo --version
```

克隆项目：

```bash
git clone https://github.com/your-name/filetruth.git
cd filetruth
```

开发构建：

```bash
cargo build
```

Release 构建：

```bash
cargo build --release
```

## 2. Windows exe 图标

项目已经包含：

```text
assets/app.ico
build.rs
```

`Cargo.toml` 中包含：

```toml
build = "build.rs"

[build-dependencies]
winresource = "0.1"
```

`build.rs` 会在 Windows 构建时自动把 `assets/app.ico` 嵌入 exe。

### 替换自己的图标

把自己的 `.ico` 文件替换为：

```text
assets/app.ico
```

建议 ico 内包含多尺寸：

```text
16x16
24x24
32x32
48x48
64x64
128x128
256x256
```

重新构建：

```powershell
cargo clean
cargo build --release
```

生成：

```text
target\release\filetruth.exe
```

如果图标没有立刻刷新，可能是 Windows Explorer 图标缓存问题。可以换一个文件名，或者重启资源管理器后查看。

### Windows SDK / rc.exe 问题

`winresource` 需要 Windows 资源编译器。MSVC 工具链通常需要安装 Visual Studio Build Tools 和 Windows SDK。

推荐环境：

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

确认：

```powershell
rustup show
cargo build --release
```

如果使用 GNU 工具链，需要确保 `windres.exe` 可用。

## 3. 本地打包

### Windows 打包

```powershell
scripts\package_windows.ps1
```

输出目录：

```text
dist\filetruth-v0.2.0-windows-x86_64\
```

压缩包：

```text
dist\filetruth-v0.2.0-windows-x86_64.zip
```

压缩包中包含：

```text
filetruth.exe
README.md
LICENSE-MIT
LICENSE-APACHE
filetruth.magic.example
```

### Linux / macOS 打包

```bash
bash scripts/package_unix.sh
```

输出：

```text
dist/filetruth-v0.2.0-linux-x86_64.tar.gz
```

或 macOS：

```text
dist/filetruth-v0.2.0-macos-x86_64.tar.gz
```

## 4. GitHub 开源上传步骤

### 4.1 初始化 Git 仓库

```bash
git init
git add .
git commit -m "Initial release"
```

### 4.2 在 GitHub 创建仓库

1. 打开 GitHub。
2. 点击右上角 `+`。
3. 选择 `New repository`。
4. Repository name 输入：`filetruth`。
5. Description 输入：`Tiny real file extension detector with online-updatable magic rules.`
6. 选择 `Public`。
7. 不要勾选自动生成 README、.gitignore、License，因为本项目已经提供。
8. 点击 `Create repository`。

### 4.3 推送代码

GitHub 会给出类似下面的地址。替换成你自己的用户名：

```bash
git remote add origin https://github.com/your-name/filetruth.git
git branch -M main
git push -u origin main
```

### 4.4 设置仓库信息

建议在 GitHub 仓库右侧 About 中填写：

```text
Tiny real file extension detector with online-updatable magic rules.
```

Topics 推荐：

```text
rust cli file-magic file-extension magic-number detector forensics
```

Website 可以留空，或填写 Releases 页面。

## 5. 发布 Release

### 5.1 修改版本号

修改 `Cargo.toml`：

```toml
version = "0.2.1"
```

提交：

```bash
git add Cargo.toml
git commit -m "Release v0.2.1"
```

### 5.2 创建 Tag

```bash
git tag v0.2.1
git push origin main
git push origin v0.2.1
```

如果配置了 `.github/workflows/release.yml`，推送 tag 后会自动构建并上传 Release 资产。

### 5.3 手动发布 Release

也可以手动发布：

1. 打开 GitHub 仓库主页。
2. 点击右侧 `Releases`。
3. 点击 `Draft a new release`。
4. Tag 填写：`v0.2.1`。
5. Title 填写：`FileTruth v0.2.1`。
6. Release notes 填写变更说明。
7. 上传 `dist` 目录中的 `.zip` / `.tar.gz`。
8. 点击 `Publish release`。

Release notes 示例：

```markdown
## What's Changed

- Add Windows exe icon
- Add online-updatable magic rule database
- Add simple custom magic rule command
- Add GitHub CI and release workflow

## Download

- Windows: `filetruth-v0.2.1-windows-x86_64.zip`
- Linux: `filetruth-v0.2.1-linux-x86_64.tar.gz`
- macOS: `filetruth-v0.2.1-macos-x86_64.tar.gz`
```

## 6. GitHub Actions

本项目包含两个 workflow：

```text
.github/workflows/ci.yml
.github/workflows/release.yml
```

### CI

每次 push / pull request 自动运行：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

### Release

推送 `v*` tag 后自动：

1. 在 Windows、Linux、macOS 上构建。
2. 打包可执行文件和文档。
3. 上传到 GitHub Release。

## 7. 推荐发布检查清单

发布前执行：

```bash
cargo fmt
cargo clippy --all-targets --all-features
cargo test
cargo build --release
filetruth --help
filetruth test.png
filetruth update
```

检查：

- [ ] README 命令和实际 CLI 一致。
- [ ] `filetruth update` 可以正常下载规则库。
- [ ] Windows exe 有图标。
- [ ] Release 压缩包包含 LICENSE。
- [ ] Release notes 写清楚变更。
- [ ] 版本号和 tag 一致。

## 8. 常见问题

### Q: 为什么 exe 没有图标？

可能原因：

1. 没有在 Windows 目标上构建。
2. `assets/app.ico` 不存在。
3. Windows SDK / `rc.exe` 不可用。
4. Windows 资源管理器缓存了旧图标。

处理：

```powershell
cargo clean
cargo build --release
```

然后把 exe 复制成一个新文件名查看。

### Q: 这个图标会增加运行时依赖吗？

不会。`winresource` 是 build dependency，只在编译期用于把资源嵌入 Windows PE 文件。

### Q: Linux / macOS 上会显示这个图标吗？

不会。Windows exe 图标是 PE 资源。Linux 通常通过 `.desktop` 文件关联图标，macOS 通常通过 `.app` bundle 和 `.icns` 图标显示。

### Q: 为什么 release 包不带完整规则库？

为了保持包体小，release 包只带示例规则。用户可以运行：

```bash
filetruth update
```

获取最新规则库。
