# Installation

## Prerequisites

- [Rust](https://rustup.rs/) 1.70 or later (edition 2021)

## Build from Source

```bash
git clone https://github.com/siiway/codescan
cd codescan
cargo build --release
```

The binary is placed at `target/release/codescan`.

### Install to PATH

```bash
cargo install --path .
```

This copies the binary to `~/.cargo/bin/codescan`, which should already be on your `PATH` if you installed Rust via `rustup`.

## Verify Installation

```bash
codescan --version
```

## Dependencies

codescan is a single self-contained binary with no runtime dependencies. All Rust crate dependencies are statically linked.

| Crate | Purpose |
|---|---|
| `clap` | CLI argument parsing |
| `regex` | Pattern matching (linear-time, safe) |
| `rayon` | Parallel file scanning |
| `ignore` | Gitignore-aware directory traversal |
| `serde` / `serde_json` | JSON config and custom rules |
| `toml` | TOML configuration file parsing |
| `globset` | Glob pattern matching for suppressions |
| `colored` | Terminal color output |
| `once_cell` | Lazy static regex compilation |
| `tracing` | Structured diagnostic logging |

See [THIRD_PARTY_LICENSES](https://github.com/siiway/codescan/blob/main/THIRD_PARTY_LICENSES/RUST_CRATES.md) for full license text.
