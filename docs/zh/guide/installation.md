# 安装

## 前置条件

- [Rust](https://rustup.rs/) 1.70 或更高版本（edition 2021）

## 从源码构建

```bash
git clone https://github.com/siiway/codescan
cd codescan
cargo build --release
```

编译产物位于 `target/release/codescan`。

### 安装到 PATH

```bash
cargo install --path .
```

此命令将二进制文件复制到 `~/.cargo/bin/codescan`。如果你通过 `rustup` 安装了 Rust，该路径应已在 `PATH` 中。

## 验证安装

```bash
codescan --version
```

## 依赖项

codescan 是一个独立的单文件二进制，无运行时依赖。所有 Rust crate 依赖均静态链接。

| Crate | 用途 |
|---|---|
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
