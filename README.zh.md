<p align="center">
  <img src="codescan.svg" width="80" alt="codescan 图标" />
</p>

<h1 align="center">codescan</h1>

<p align="center">
  用 Rust 编写的快速、可配置代码安全扫描器。<br/>
  检测整个代码库中的密钥泄露、漏洞利用、弱加密算法和 Unicode 攻击。
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="https://codescan.siiway.org/zh/">文档</a> ·
  <a href="https://github.com/siiway/codescan">GitHub</a> ·
  <a href="https://crates.io/crates/codescan">crates.io</a>
</p>

---

## 功能特性

- **密钥检测** — 硬编码密码、API 密钥、Token、私钥、高熵字符串（24+ 条规则）
- **漏洞模式** — SQL 注入、XSS、命令注入、路径穿越、反序列化、原型污染、SSRF 等（24 条规则）
- **密码学审计** — MD5、SHA1、DES、RC4、ECB 模式、弱 RSA、不安全随机数、缺失 TLS 验证（11 条规则）
- **Unicode 攻击** — Trojan Source（CVE-2021-42574）双向控制字符、零宽字符、同形字替换（3 条规则）
- **基础设施** — 硬编码 IP、调试日志、明文 HTTP URL、带安全隐患的 TODO 注释（4 条规则）
- **自定义规则** — 使用 Rust `regex` 语法通过 JSON 定义自己的规则
- **抑制机制** — 任意语言的内联注释（`codescan:ignore`），或按文件/glob/行/规则/类别/严重性范围配置的文件条目
- **多种输出格式** — Pretty（类似 Cargo）、JSON（NDJSON）、纯文本
- **并行扫描** — 基于 Rayon 的并行文件处理，支持 .gitignore 感知遍历
- **高度可配置** — TOML 配置文件、严重性覆盖、规则禁用、大小限制等

## 安装

**Linux / macOS：**

```bash
curl -fsSL https://codescan.siiway.org/install.sh | sh
```

**Windows（PowerShell）：**

```powershell
iwr https://codescan.siiway.org/install.ps1 | iex
```

**通过 cargo（crates.io）：**

```bash
cargo install codescan
```

Linux、macOS 和 Windows 的预编译二进制文件见 [GitHub Releases](https://github.com/siiway/codescan/releases/latest)。详见[安装文档](https://codescan.siiway.org/zh/guide/installation)。

## 快速开始

```bash
# 扫描当前目录
codescan .

# 带排除规则扫描
codescan --exclude "vendor/**" --exclude "node_modules/**" .

# 仅报告错误
codescan --severity error .

# 输出为 JSON
codescan --format json . > findings.jsonl

# 列出所有规则
codescan --list-rules
```

## 示例输出

```
error[SECRET001]: Hardcoded password
  --> src/db/connection.py:14:12
   |
14 |   password = "hunter2"
   |              ^^^^^^^^^
   = help: Use environment variables or a secrets manager instead

warning[CRYPTO001]: Weak hashing algorithm
  --> src/auth/hash.py:8:5
   |
 8 |   hashlib.md5(data).hexdigest()
   |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: Use SHA-256 or better

found 1 error, 1 warning, 0 notes
```

## 配置

在项目根目录创建 `codescan.toml`：

```toml
[rules]
disabled = ["INFRA004"]

[rules.severity_overrides]
CRYPTO001 = "error"

[scanner]
max_file_size = 524288

[exclude]
paths = ["vendor/**", "node_modules/**", "dist/**"]
extensions = ["lock", "snap"]

[[suppress]]
file = "src/tests/fixtures/secrets.py"
rules = ["SECRET001", "SECRET002"]
reason = "测试固件"
```

详见[完整文档](https://github.com/siiway/codescan)。

## 抑制规则

内联抑制在任意语言中均适用：

```python
# codescan:ignore-next-line SECRET001
password = "test_only"
```

```javascript
const url = "http://internal.corp";  // codescan:ignore:INFRA004
```

```sql
-- codescan:ignore-next-line:INFRA001
INSERT INTO config VALUES ('host', '192.168.1.10');
```

块抑制：

```python
# codescan:ignore-start SECRET001,SECRET002
TEST_PASSWORD = "test123"
TEST_API_KEY  = "sk-test-abc123"
# codescan:ignore-end
```

## 自定义规则

```json
[
  {
    "id": "ORG001",
    "category": "SECRET",
    "severity": "error",
    "pattern": "ACME_[A-Z0-9_]{16,}",
    "message": "检测到 ACME 内部 Token 模式",
    "help": "请轮换并存储到密钥库"
  }
]
```

```bash
codescan --rules-file ./rules/org-rules.json .
```

## CI 集成

```yaml
# GitHub Actions
- name: 安全扫描
  run: codescan --format text --fail-on error src/
```

退出码：
- `0` — 没有发现达到或超过 `--fail-on` 阈值的问题
- `1` — 存在一个或多个达到阈值的活跃（未被抑制）发现

## CLI 参数参考

```
用法: codescan [选项] [路径]...

参数:
  [路径]...  要扫描的路径（默认：.）

选项:
  -i, --input <路径>          额外输入路径
  -o, --output <文件>         将输出写入文件
  -e, --exclude <GLOB>        排除 Glob 模式
  -c, --config <文件>         配置文件 [默认: codescan.toml]
  -f, --format <格式>         输出格式: pretty|json|text [默认: 自动]
      --interactive <布尔>    强制交互（彩色）模式
      --severity <级别>       最低严重性: error|warning|info [默认: info]
      --only-rules <IDs>      逗号分隔的规则 ID（仅检查）
      --skip-rules <IDs>      逗号分隔的规则 ID（跳过）
  -j, --threads <N>           并行线程数 [默认: CPU 数量]
      --no-gitignore          禁用 .gitignore 支持
      --hidden                扫描隐藏文件
      --max-filesize <字节>   最大文件大小 [默认: 1048576]
  -q, --quiet                 抑制汇总行
      --fail-on <级别>        退出码 1 的阈值 [默认: error]
      --rules-file <文件>     自定义规则 JSON 文件
      --show-suppressed       显示被抑制的发现
      --list-rules            列出所有规则后退出
  -h, --help                  显示帮助
  -V, --version               显示版本
```

## 许可证

codescan 基于 [GNU 通用公共许可证 v3.0](LICENSE) 授权。

第三方 Rust crate 的许可证列表见 [THIRD_PARTY_LICENSES/RUST_CRATES.md](THIRD_PARTY_LICENSES/RUST_CRATES.md)。

图标来源于 [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons)，使用 MIT 协议发布。
