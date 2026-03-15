---
layout: home

hero:
  name: codescan
  text: Fast, Configurable Code Security Scanner
  tagline: Detect secrets, exploits, weak crypto, and unicode attacks across your entire codebase in seconds.
  image:
    src: /codescan.svg
    alt: codescan
  actions:
    - theme: brand
      text: Get Started
      link: /guide/installation
    - theme: alt
      text: View Rules
      link: /rules/

features:
  - icon: 🔑
    title: Secret Detection
    details: Catch hardcoded passwords, API keys, tokens, private keys, and high-entropy strings before they reach production.
  - icon: 🛡️
    title: Exploit Patterns
    details: Detect SQL injection, XSS, command injection, path traversal, deserialization, prototype pollution, and 20+ more vulnerability patterns.
  - icon: 🔐
    title: Cryptography Audits
    details: Flag weak algorithms (MD5, SHA1, DES, RC4, ECB mode), insecure random, hardcoded IVs, and missing TLS verification.
  - icon: 🌐
    title: Unicode Attacks
    details: Identify Trojan Source (CVE-2021-42574) bidirectional control characters and homoglyph substitutions.
  - icon: ⚙️
    title: Fully Configurable
    details: TOML config file, per-file/line/rule suppression, severity overrides, custom JSON rules, glob excludes, and more.
  - icon: ⚡
    title: Blazing Fast
    details: Parallel file scanning with Rayon, gitignore-aware traversal, and compiled regex patterns. Scans millions of lines in seconds.
---
