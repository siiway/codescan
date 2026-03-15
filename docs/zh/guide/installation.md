# 安装

## 一键安装（推荐）

### Linux / macOS

```bash
curl -fsSL https://codescan.siiway.org/install.sh | sh
```

脚本会自动检测你的操作系统和 CPU 架构，从最新 GitHub Release 下载对应的预编译二进制文件，并安装到 `/usr/local/bin`。

安装指定版本：

```bash
CODESCAN_VERSION=v0.2.0 curl -fsSL https://codescan.siiway.org/install.sh | sh
```

安装到自定义目录：

```bash
CODESCAN_INSTALL_DIR=~/.local/bin curl -fsSL https://codescan.siiway.org/install.sh | sh
```

### Windows（PowerShell）

```powershell
iwr https://codescan.siiway.org/install.ps1 | iex
```

脚本会安装到 `%LOCALAPPDATA%\Programs\codescan` 并自动将其添加到用户 PATH。

安装指定版本：

```powershell
$env:CODESCAN_VERSION = "v0.2.0"
iwr https://codescan.siiway.org/install.ps1 | iex
```

## 通过 cargo 安装（crates.io）

如果你已安装 [Rust](https://rustup.rs/)：

```bash
cargo install codescan
```

## 预编译二进制文件

从 [GitHub Releases](https://github.com/siiway/codescan/releases/latest) 直接下载最新二进制文件：

| 平台 | 架构 | 文件名 |
| --- | --- | --- |
| Linux | x86_64 | `codescan-{version}-x86_64-unknown-linux-musl.tar.gz` |
| Linux | ARM64 | `codescan-{version}-aarch64-unknown-linux-musl.tar.gz` |
| macOS | Apple Silicon | `codescan-{version}-aarch64-apple-darwin.tar.gz` |
| macOS | Intel | `codescan-{version}-x86_64-apple-darwin.tar.gz` |
| Windows | x86_64 | `codescan-{version}-x86_64-pc-windows-msvc.zip` |
| Windows | ARM64 | `codescan-{version}-aarch64-pc-windows-msvc.zip` |

每个 Release 均包含 `SHA256SUMS.txt` 文件用于校验。

## 从源码构建

```bash
git clone https://github.com/siiway/codescan
cd codescan
cargo build --release
# 二进制文件位于：target/release/codescan
```

## 验证安装

```bash
codescan --version
```

## 依赖项

codescan 是一个独立的单文件二进制，无运行时依赖。所有 Rust crate 依赖均静态链接。

| Crate | 用途 |
| --- | --- |
| `clap` | CLI 参数解析 |
| `regex` | 模式匹配（线性时间，安全） |
| `rayon` | 并行文件扫描 |
| `ignore` | .gitignore 感知目录遍历 |
| `serde` / `serde_json` | JSON 配置和自定义规则 |
| `toml` | TOML 配置文件解析 |
| `globset` | 抑制规则的 Glob 模式匹配 |
| `colored` | 终端彩色输出 |
| `once_cell` | 懒加载静态正则编译 |
| `tracing` | 结构化诊断日志 |

完整许可证文本见 [THIRD_PARTY_LICENSES](https://github.com/siiway/codescan/blob/main/THIRD_PARTY_LICENSES/RUST_CRATES.md)。
