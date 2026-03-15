use crate::finding::{Finding, Severity};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::Deserialize;
use std::path::Path;
use std::str::FromStr;
use tracing::warn;

// ── Rule types ────────────────────────────────────────────────────────────────

/// Static rule definition (built-in rules only)
struct RuleDef {
    id: &'static str,
    category: &'static str,
    severity: Severity,
    pattern: &'static str,
    message: &'static str,
    help: Option<&'static str>,
}

/// Fully-owned compiled rule (used for both built-in and custom rules)
pub struct CompiledRule {
    pub id: String,
    pub category: String,
    pub severity: Severity,
    pub message: String,
    pub help: Option<String>,
    pub regex: Regex,
}

// ── Built-in rule catalogue ───────────────────────────────────────────────────

static RULE_DEFS: &[RuleDef] = &[
    // ── Secrets ──────────────────────────────────────────────────────────────
    RuleDef {
        id: "SECRET001",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"AKIA[0-9A-Z]{16}",
        message: "AWS Access Key ID detected",
        help: Some(
            "Remove AWS credentials from source code and use IAM roles or environment variables",
        ),
    },
    RuleDef {
        id: "SECRET002",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r#"(?i)(aws_secret_access_key|aws_secret)\s*[=:]\s*["']?([A-Za-z0-9/+]{40})["']?"#,
        message: "AWS Secret Access Key detected",
        help: Some("Store AWS credentials in environment variables or AWS Secrets Manager"),
    },
    RuleDef {
        id: "SECRET003",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"(ghp|gho|ghs|ghr|ghu)_[A-Za-z0-9_]{36,}",
        message: "GitHub personal access token detected",
        help: Some("Revoke this token immediately and rotate credentials"),
    },
    RuleDef {
        id: "SECRET004",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"glpat-[A-Za-z0-9_\-]{20,}",
        message: "GitLab personal access token detected",
        help: Some("Revoke this token at GitLab → User Settings → Access Tokens"),
    },
    RuleDef {
        id: "SECRET005",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"sk_(live|test)_[0-9a-zA-Z]{24,}",
        message: "Stripe API key detected",
        help: Some("Revoke this key in the Stripe dashboard and rotate it"),
    },
    RuleDef {
        id: "SECRET006",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"SG\.[A-Za-z0-9_\-]{22}\.[A-Za-z0-9_\-]{43}",
        message: "SendGrid API key detected",
        help: Some("Revoke this key in SendGrid Settings → API Keys"),
    },
    RuleDef {
        id: "SECRET007",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"xox[baprs]-[0-9A-Za-z\-]{10,}",
        message: "Slack API token detected",
        help: Some("Revoke this token at api.slack.com/apps"),
    },
    RuleDef {
        id: "SECRET008",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"AIza[0-9A-Za-z\-_]{35}",
        message: "Google API key detected",
        help: Some("Restrict or revoke this key in the Google Cloud Console"),
    },
    RuleDef {
        id: "SECRET009",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"-----BEGIN\s(?:RSA |EC |DSA |OPENSSH )?PRIVATE KEY-----",
        message: "PEM private key material detected",
        help: Some("Never commit private keys. Regenerate the key pair and revoke the exposed key"),
    },
    RuleDef {
        id: "SECRET010",
        category: "SECRET",
        severity: Severity::Warning,
        pattern: r"eyJ[A-Za-z0-9_\-]{10,}\.eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}",
        message: "JWT token detected",
        help: Some("Hardcoded JWT tokens may expose user sessions or service credentials"),
    },
    RuleDef {
        id: "SECRET011",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r#"(?i)(?:password|passwd|pwd)\s*[=:]\s*["']([^"'\s]{6,})["']"#,
        message: "Hardcoded password detected",
        help: Some("Use environment variables or a secrets manager instead of hardcoded passwords"),
    },
    RuleDef {
        id: "SECRET012",
        category: "SECRET",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:api[_-]?key|auth[_-]?token|access[_-]?token|secret[_-]?key|client[_-]?secret)\s*[=:]\s*["']([A-Za-z0-9_\-+/.]{12,})["']"#,
        message: "Hardcoded API key or secret token detected",
        help: Some("Move credentials to environment variables or a dedicated secrets manager"),
    },
    RuleDef {
        id: "SECRET013",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"https?://[^:@\s\n]{1,100}:[^@\s\n]{1,100}@[^\s\n]+",
        message: "Credentials embedded in URL",
        help: Some("Remove credentials from URLs; use header-based authentication instead"),
    },
    RuleDef {
        id: "SECRET014",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"npm_[A-Za-z0-9]{36}",
        message: "npm auth token detected",
        help: Some("Revoke this token at npmjs.com → Access Tokens"),
    },
    RuleDef {
        id: "SECRET015",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"[MN][A-Za-z0-9]{23}\.[A-Za-z0-9_\-]{6}\.[A-Za-z0-9_\-]{27}",
        message: "Discord bot token detected",
        help: Some("Regenerate this token in the Discord Developer Portal immediately"),
    },
    RuleDef {
        id: "SECRET016",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"\b[0-9]{8,10}:[A-Za-z0-9_\-]{35}\b",
        message: "Telegram bot token detected",
        help: Some("Revoke this token via @BotFather and issue a new one"),
    },
    RuleDef {
        id: "SECRET017",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"(?i)twilio.*\bAC[0-9a-f]{32}\b|\bAC[0-9a-f]{32}\b.*twilio",
        message: "Twilio Account SID detected",
        help: Some("Rotate Twilio credentials in the Twilio Console"),
    },
    RuleDef {
        id: "SECRET018",
        category: "SECRET",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:private_key|encryption_key|signing_key|hmac_key)\s*[=:]\s*["'][A-Za-z0-9+/=_\-]{16,}["']"#,
        message: "Hardcoded cryptographic key detected",
        help: Some("Derive keys from a KMS or generate them at runtime from a secure secret"),
    },
    RuleDef {
        id: "SECRET019",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"AccountKey=[A-Za-z0-9+/=]{88}",
        message: "Azure Storage Account key detected",
        help: Some("Regenerate this key in the Azure Portal and store it in Azure Key Vault"),
    },
    RuleDef {
        id: "SECRET020",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"DefaultEndpointsProtocol=https?;AccountName=[^;]+;AccountKey=",
        message: "Azure Storage connection string detected",
        help: Some("Store Azure connection strings in Azure Key Vault or environment variables"),
    },
    RuleDef {
        id: "SECRET021",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"\bhvs\.[A-Za-z0-9_\-]{90,}",
        message: "HashiCorp Vault service token detected",
        help: Some("Revoke this token immediately via `vault token revoke`"),
    },
    RuleDef {
        id: "SECRET022",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"[0-9a-f]{32}-us[0-9]{1,2}\b",
        message: "Mailchimp API key detected",
        help: Some("Revoke this key in Mailchimp Account → Extras → API Keys"),
    },
    RuleDef {
        id: "SECRET023",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"shpat_[a-fA-F0-9]{32}",
        message: "Shopify admin API access token detected",
        help: Some("Revoke this token in the Shopify Partner Dashboard"),
    },
    RuleDef {
        id: "SECRET024",
        category: "SECRET",
        severity: Severity::Error,
        pattern: r"\b00[A-Za-z0-9\-_]{40}\b",
        message: "Okta API token detected",
        help: Some("Revoke this token in Okta Admin → Security → API → Tokens"),
    },
    // ── Exploits ─────────────────────────────────────────────────────────────
    RuleDef {
        id: "EXPLOIT001",
        category: "EXPLOIT",
        severity: Severity::Error,
        pattern: r"\beval\s*\(",
        message: "eval() call detected — potential code injection",
        help: Some(
            "eval() executes arbitrary code; avoid it. Use safe alternatives like JSON.parse()",
        ),
    },
    RuleDef {
        id: "EXPLOIT002",
        category: "EXPLOIT",
        severity: Severity::Error,
        pattern: r"\bpickle\.loads?\s*\(",
        message: "pickle.load/loads() detected — unsafe deserialization",
        help: Some(
            "pickle can execute arbitrary code when deserializing untrusted data. Use json or msgpack",
        ),
    },
    RuleDef {
        id: "EXPLOIT003",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"\byaml\.load\s*\(",
        message: "yaml.load() without explicit Loader — potential code execution",
        help: Some(
            "Use yaml.safe_load() or yaml.load(data, Loader=yaml.SafeLoader) to prevent arbitrary code execution",
        ),
    },
    RuleDef {
        id: "EXPLOIT004",
        category: "EXPLOIT",
        severity: Severity::Error,
        pattern: r"\.innerHTML\s*[+]?=",
        message: "innerHTML assignment — potential XSS sink",
        help: Some("Use textContent for plain text or DOMPurify to sanitize HTML before insertion"),
    },
    RuleDef {
        id: "EXPLOIT005",
        category: "EXPLOIT",
        severity: Severity::Error,
        pattern: r"\bdocument\.write(?:ln)?\s*\(",
        message: "document.write() — potential XSS sink",
        help: Some("document.write() can execute scripts in the page. Use DOM methods instead"),
    },
    RuleDef {
        id: "EXPLOIT006",
        category: "EXPLOIT",
        severity: Severity::Error,
        pattern: r"(?i)\b(?:os\.system|subprocess\.(?:call|run|Popen)|shell_exec|passthru|popen)\s*\(",
        message: "Shell command execution — potential command injection",
        help: Some(
            "Validate and sanitize all input before passing to shell commands; prefer parameterized APIs",
        ),
    },
    RuleDef {
        id: "EXPLOIT007",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?:\.\.[/\\]){2,}",
        message: "Path traversal sequence detected (../../)",
        help: Some(
            "Use realpath/canonicalize and verify the resolved path is within an allowed base directory",
        ),
    },
    RuleDef {
        id: "EXPLOIT008",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:SELECT|INSERT|UPDATE|DELETE|DROP|UNION\s+SELECT)\s[^;'"]{0,120}(?:"\s*\+|'\s*\+|\$\{[^}]+\}|%s|%d|\{\d*\}|format\s*\()"#,
        message: "SQL query built with string concatenation or interpolation — potential SQL injection",
        help: Some(
            "Use parameterized queries / prepared statements instead of building SQL strings",
        ),
    },
    RuleDef {
        id: "EXPLOIT009",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)(?:unserialize\s*\(\s*\$_(?:GET|POST|REQUEST|COOKIE)|JSON\.parse\s*\(\s*\$_(?:GET|POST))",
        message: "Deserializing user-controlled data — potential object injection",
        help: Some("Never deserialize data from untrusted sources without validation"),
    },
    RuleDef {
        id: "EXPLOIT010",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:header\s*\(\s*["']Location\s*:|res\.redirect\s*\(|response\.redirect\s*\()\s*(?:\$_GET|\$_POST|req\.|request\.)"#,
        message: "Open redirect — user-controlled redirect target",
        help: Some("Validate redirect targets against an allowlist before redirecting"),
    },
    RuleDef {
        id: "EXPLOIT011",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)(?:etree|minidom|lxml\.etree)\.(?:parse|fromstring|XML)\s*\(",
        message: "XML parsing without XXE protection",
        help: Some("Use defusedxml or configure your parser to disable external entity expansion"),
    },
    RuleDef {
        id: "EXPLOIT012",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:render_template_string|Markup\s*\(|jinja2\.Template\s*\()\s*[^"'(]"#,
        message: "Server-side template injection risk — dynamic template content",
        help: Some(
            "Never render user-supplied content as a template string; use template variables instead",
        ),
    },
    RuleDef {
        id: "EXPLOIT013",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)(?:requests|urllib|httpx|fetch|axios)\s*(?:\.\s*(?:get|post|put|delete|request)\s*\()?\s*\(\s*(?:\$_GET|\$_POST|req\.\w+|request\.\w+)",
        message: "HTTP request with user-controlled URL — potential SSRF",
        help: Some("Validate URLs against an allowlist before making outbound requests"),
    },
    RuleDef {
        id: "EXPLOIT014",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)\bexec\s*\([^)]*(?:\+|format|\$\{|%s)",
        message: "exec() with dynamic content — potential command injection",
        help: Some("Avoid exec() with dynamic data; use subprocess with a list of arguments"),
    },
    RuleDef {
        id: "EXPLOIT015",
        category: "EXPLOIT",
        severity: Severity::Info,
        pattern: r"\b(?:TODO|FIXME|HACK|XXX)\b",
        message: "TODO/FIXME annotation — may indicate unfinished security controls",
        help: None,
    },
    RuleDef {
        id: "EXPLOIT016",
        category: "EXPLOIT",
        severity: Severity::Info,
        pattern: r"(?i)\b(?:debug\s*=\s*true|app\.debug\s*=\s*True|DEBUG\s*=\s*True)\b",
        message: "Debug mode enabled in code",
        help: Some("Debug mode can expose stack traces and sensitive info. Disable in production"),
    },
    RuleDef {
        id: "EXPLOIT017",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)\b(?:assert\s+|assertTrue\s*\(|assertEquals\s*\().*\b(?:password|passwd|secret|api_key|auth_key|auth_token|private_key|access_token)\b",
        message: "Assertion comparing sensitive value — may leak data in test output",
        help: Some(
            "Avoid asserting on raw secret values; compare hashes or use opaque comparisons",
        ),
    },
    RuleDef {
        id: "EXPLOIT018",
        category: "EXPLOIT",
        severity: Severity::Error,
        pattern: r"(?i)(?:verify\s*=\s*False|rejectUnauthorized\s*:\s*false|InsecureSkipVerify\s*:\s*true|ssl_verify\s*=\s*False|check_hostname\s*=\s*False)",
        message: "TLS/SSL certificate verification disabled",
        help: Some(
            "Never disable certificate verification in production — it enables MITM attacks",
        ),
    },
    RuleDef {
        id: "EXPLOIT019",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:Access-Control-Allow-Origin\s*:\s*\*|["']Access-Control-Allow-Origin["']\s*[,:]\s*["']\*["']|origin\s*:\s*["']\*["']|cors\s*\(\s*\))"#,
        message: "CORS wildcard origin — allows any domain to read responses",
        help: Some("Restrict CORS origins to a known allowlist instead of using '*'"),
    },
    RuleDef {
        id: "EXPLOIT020",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)(?:httpOnly\s*:\s*false|httponly\s*=\s*false|HttpOnly\s*=\s*False|Secure\s*:\s*false|secure\s*=\s*false)",
        message: "Insecure cookie flag — HttpOnly or Secure disabled",
        help: Some("Set HttpOnly=true and Secure=true on all session cookies"),
    },
    RuleDef {
        id: "EXPLOIT021",
        category: "EXPLOIT",
        severity: Severity::Error,
        pattern: r#"\.__proto__\s*[=\[]|\[["']\s*__proto__\s*["']\]\s*=|prototype\.constructor\s*="#,
        message: "Prototype pollution — writing to __proto__ or prototype.constructor",
        help: Some(
            "Prototype pollution can compromise the entire application object graph. Use Object.create(null) for untrusted data",
        ),
    },
    RuleDef {
        id: "EXPLOIT022",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)new\s+ObjectInputStream\s*\(",
        message: "Java ObjectInputStream deserialization — potential RCE",
        help: Some(
            "Deserializing untrusted Java objects can lead to remote code execution. Use a safer format like JSON",
        ),
    },
    RuleDef {
        id: "EXPLOIT023",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)\b(?:System\.out\.print|console\.log|print\s*\()\s*[^;]*(?:password|token|secret|api_key)",
        message: "Logging of potentially sensitive value",
        help: Some(
            "Avoid logging credentials or tokens — use log redaction or structured logging with field masking",
        ),
    },
    RuleDef {
        id: "EXPLOIT024",
        category: "EXPLOIT",
        severity: Severity::Warning,
        pattern: r"(?i)\$\{.*(?:req|request|params|query|body|input)\b[^}]*\}|%\([^)]*(?:req|request|params|input)[^)]*\)[sd]",
        message: "User input directly interpolated into string — possible injection",
        help: Some(
            "Escape or validate user input before using it in queries, commands, or file paths",
        ),
    },
    // ── Weak Cryptography ────────────────────────────────────────────────────
    RuleDef {
        id: "CRYPTO001",
        category: "CRYPTO",
        severity: Severity::Warning,
        pattern: r#"(?i)\b(?:MD5|md5)\s*\(|hashlib\.md5\s*\(|MessageDigest\.getInstance\s*\(\s*["']MD5["']"#,
        message: "MD5 hash function — cryptographically broken",
        help: Some(
            "MD5 is vulnerable to collision attacks. Use SHA-256 or SHA-3 for integrity, bcrypt/argon2 for passwords",
        ),
    },
    RuleDef {
        id: "CRYPTO002",
        category: "CRYPTO",
        severity: Severity::Warning,
        pattern: r#"(?i)\b(?:SHA1|sha1)\s*\(|hashlib\.sha1\s*\(|MessageDigest\.getInstance\s*\(\s*["']SHA-?1["']"#,
        message: "SHA-1 hash function — cryptographically weak",
        help: Some("SHA-1 is deprecated for security use. Upgrade to SHA-256 or SHA-3"),
    },
    RuleDef {
        id: "CRYPTO003",
        category: "CRYPTO",
        severity: Severity::Error,
        pattern: r#"(?i)Cipher\.getInstance\s*\(\s*["']DES|from\s+Crypto\.Cipher\s+import\s+DES\b|new\s+DESedeKeySpec"#,
        message: "DES cipher — trivially broken (56-bit key)",
        help: Some("DES is insecure. Use AES-256-GCM instead"),
    },
    RuleDef {
        id: "CRYPTO004",
        category: "CRYPTO",
        severity: Severity::Error,
        pattern: r#"(?i)Cipher\.getInstance\s*\(\s*["']RC4|ARC4\s*\(|new\s+RC4\s*\("#,
        message: "RC4 cipher — cryptographically broken",
        help: Some("RC4 is broken. Use AES-256-GCM or ChaCha20-Poly1305"),
    },
    RuleDef {
        id: "CRYPTO005",
        category: "CRYPTO",
        severity: Severity::Error,
        pattern: r#"(?i)(?:AES/ECB|AES\.new\s*\([^,)]+,\s*AES\.MODE_ECB|Cipher\.getInstance\s*\(\s*["']AES/ECB)"#,
        message: "AES in ECB mode — does not provide semantic security",
        help: Some("ECB mode leaks patterns. Use AES-GCM or AES-CBC with a random IV"),
    },
    RuleDef {
        id: "CRYPTO006",
        category: "CRYPTO",
        severity: Severity::Warning,
        pattern: r"\bMath\.random\s*\(\s*\)|\brandom\.random\s*\(\s*\)|\brand\s*\(\s*\)",
        message: "Non-cryptographic PRNG — unsuitable for security-sensitive values",
        help: Some(
            "Use crypto.getRandomValues() (JS), secrets module (Python), or OsRng (Rust) for security purposes",
        ),
    },
    RuleDef {
        id: "CRYPTO007",
        category: "CRYPTO",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:iv|initialization_vector|init_vector)\s*[=:]\s*["'][A-Za-z0-9+/=]{8,}["']"#,
        message: "Hardcoded IV (initialization vector) in cipher",
        help: Some("IVs must be randomly generated for each encryption operation, never hardcoded"),
    },
    RuleDef {
        id: "CRYPTO008",
        category: "CRYPTO",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:salt)\s*[=:]\s*["'][A-Za-z0-9+/=]{4,}["']"#,
        message: "Hardcoded cryptographic salt",
        help: Some("Salts must be randomly generated per-credential, not hardcoded"),
    },
    RuleDef {
        id: "CRYPTO009",
        category: "CRYPTO",
        severity: Severity::Warning,
        pattern: r"(?i)RSA\.(?:generate|new)\s*\(\s*(?:512|768|1024)\b|KeyPairGenerator.*initialize\s*\(\s*(?:512|768|1024)\b",
        message: "Weak RSA key size (< 2048 bits)",
        help: Some("Use at least 2048-bit RSA keys; prefer 4096-bit or switch to EC keys"),
    },
    RuleDef {
        id: "CRYPTO010",
        category: "CRYPTO",
        severity: Severity::Error,
        pattern: r#"(?i)Cipher\.getInstance\s*\(\s*["'][^"']*NULL[^"']*["']|NullCipher\s*\("#,
        message: "Null cipher — no encryption applied",
        help: Some("NullCipher provides no security. Use a real encryption algorithm"),
    },
    RuleDef {
        id: "CRYPTO011",
        category: "CRYPTO",
        severity: Severity::Warning,
        pattern: r"(?i)(?:pbkdf2|PBKDF2)\s*\([^)]*iterations\s*[=:]\s*([0-9]{1,4})\b",
        message: "PBKDF2 with suspiciously low iteration count",
        help: Some("PBKDF2 should use at least 600,000 iterations (NIST 2023 guidance)"),
    },
    // ── Hardcoded Infrastructure ─────────────────────────────────────────────
    RuleDef {
        id: "INFRA001",
        category: "INFRA",
        severity: Severity::Info,
        pattern: r"\b(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b",
        message: "Hardcoded IP address",
        help: Some("Consider externalising IP addresses to configuration files"),
    },
    RuleDef {
        id: "INFRA002",
        category: "INFRA",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:connection_string|conn_str|db_url|database_url)\s*[=:]\s*["'][^"']{10,}["']"#,
        message: "Hardcoded database connection string",
        help: Some(
            "Store database connection strings in environment variables or a secrets manager",
        ),
    },
    RuleDef {
        id: "INFRA003",
        category: "INFRA",
        severity: Severity::Warning,
        pattern: r#"(?i)(?:smtp_pass|mail_password|email_password)\s*[=:]\s*["'][^"']{4,}["']"#,
        message: "Hardcoded mail/SMTP password",
        help: Some("Store mail credentials in environment variables"),
    },
    RuleDef {
        id: "INFRA004",
        category: "INFRA",
        severity: Severity::Info,
        pattern: r"(?i)\bhttp://[a-z0-9][a-z0-9\-\.]+\.[a-z]{2,}",
        message: "Plain HTTP URL (non-localhost) — data transmitted unencrypted",
        help: Some("Use HTTPS for all external URLs to protect data in transit"),
    },
];

// ── Compiled built-in registry ────────────────────────────────────────────────

static BUILTIN: Lazy<Vec<CompiledRule>> = Lazy::new(|| {
    RULE_DEFS
        .iter()
        .map(|def| CompiledRule {
            id: def.id.to_string(),
            category: def.category.to_string(),
            severity: def.severity,
            message: def.message.to_string(),
            help: def.help.map(|s| s.to_string()),
            regex: Regex::new(def.pattern)
                .unwrap_or_else(|e| panic!("invalid built-in regex for {}: {}", def.id, e)),
        })
        .collect()
});

pub fn builtin_rules() -> &'static [CompiledRule] {
    &BUILTIN
}

// ── Custom rules from JSON ────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CustomRuleDef {
    pub id: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default)]
    pub severity: Option<String>,
    pub pattern: String,
    pub message: String,
    #[serde(default)]
    pub help: Option<String>,
}

fn default_category() -> String {
    "CUSTOM".to_string()
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CustomRulesFile {
    /// `{ "rules": [...] }` with optional metadata fields
    WithMeta { rules: Vec<CustomRuleDef> },
    /// Bare JSON array `[...]`
    Bare(Vec<CustomRuleDef>),
}

pub fn load_custom_rules(path: &Path) -> Vec<CompiledRule> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            warn!(path = %path.display(), err = %e, "could not read custom rules file");
            return Vec::new();
        }
    };

    let file: CustomRulesFile = match serde_json::from_str(&content) {
        Ok(f) => f,
        Err(e) => {
            warn!(path = %path.display(), err = %e, "could not parse custom rules file (expected JSON array or {{\"rules\":[...]}} object)");
            return Vec::new();
        }
    };

    let defs = match file {
        CustomRulesFile::WithMeta { rules } => rules,
        CustomRulesFile::Bare(rules) => rules,
    };

    let mut compiled = Vec::new();
    for def in defs {
        let severity = def
            .severity
            .as_deref()
            .and_then(|s| Severity::from_str(s).ok())
            .unwrap_or(Severity::Warning);

        match Regex::new(&def.pattern) {
            Ok(regex) => {
                compiled.push(CompiledRule {
                    id: def.id.to_uppercase(),
                    category: def.category.to_uppercase(),
                    severity,
                    message: def.message,
                    help: def.help,
                    regex,
                });
            }
            Err(e) => {
                warn!(id = %def.id, err = %e, "invalid regex in custom rule, skipping");
            }
        }
    }

    compiled
}

// ── Rule listing ──────────────────────────────────────────────────────────────

pub fn list_rules(extra: &[CompiledRule]) {
    println!(
        "{:<12} {:<10} {:<12} {}",
        "ID", "SEVERITY", "CATEGORY", "DESCRIPTION"
    );
    println!("{}", "-".repeat(72));
    for rule in RULE_DEFS {
        println!(
            "{:<12} {:<10} {:<12} {}",
            rule.id, rule.severity, rule.category, rule.message
        );
    }
    for rule in extra {
        println!(
            "{:<12} {:<10} {:<12} {}",
            rule.id, rule.severity, rule.category, rule.message
        );
    }
}

// ── Regex-based line scanner ──────────────────────────────────────────────────

pub fn scan_line(
    line: &str,
    line_num: usize,
    path: &Path,
    rules: &[&CompiledRule],
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for rule in rules {
        for m in rule.regex.find_iter(line) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: line_num,
                col: m.start() + 1,
                end_col: m.end() + 1,
                severity: rule.severity,
                rule_id: rule.id.clone(),
                category: rule.category.clone(),
                message: rule.message.clone(),
                snippet: line.to_string(),
                help: rule.help.clone(),
                suppressed_by: None,
            });
        }
    }
    findings
}

// ── Unicode scanner ───────────────────────────────────────────────────────────

fn describe_invisible(c: char) -> Option<(&'static str, &'static str, bool)> {
    match c {
        '\u{200B}' => Some(("UNICODE001", "Zero Width Space (U+200B)", false)),
        '\u{200C}' => Some(("UNICODE001", "Zero Width Non-Joiner (U+200C)", false)),
        '\u{200D}' => Some(("UNICODE001", "Zero Width Joiner (U+200D)", false)),
        '\u{200E}' => Some(("UNICODE002", "Left-to-Right Mark (U+200E)", false)),
        '\u{200F}' => Some(("UNICODE002", "Right-to-Left Mark (U+200F)", false)),
        '\u{202A}' => Some((
            "UNICODE003",
            "Left-to-Right Embedding (U+202A) — Trojan Source risk",
            true,
        )),
        '\u{202B}' => Some((
            "UNICODE003",
            "Right-to-Left Embedding (U+202B) — Trojan Source risk",
            true,
        )),
        '\u{202C}' => Some((
            "UNICODE003",
            "Pop Directional Formatting (U+202C) — Trojan Source risk",
            true,
        )),
        '\u{202D}' => Some((
            "UNICODE003",
            "Left-to-Right Override (U+202D) — Trojan Source risk",
            true,
        )),
        '\u{202E}' => Some((
            "UNICODE003",
            "Right-to-Left Override (U+202E) — Trojan Source risk",
            true,
        )),
        '\u{2066}' => Some((
            "UNICODE003",
            "Left-to-Right Isolate (U+2066) — Trojan Source risk",
            true,
        )),
        '\u{2067}' => Some((
            "UNICODE003",
            "Right-to-Left Isolate (U+2067) — Trojan Source risk",
            true,
        )),
        '\u{2068}' => Some((
            "UNICODE003",
            "First Strong Isolate (U+2068) — Trojan Source risk",
            true,
        )),
        '\u{2069}' => Some((
            "UNICODE003",
            "Pop Directional Isolate (U+2069) — Trojan Source risk",
            true,
        )),
        '\u{2060}' => Some(("UNICODE001", "Word Joiner (U+2060)", false)),
        '\u{2061}' => Some((
            "UNICODE001",
            "Invisible Function Application (U+2061)",
            false,
        )),
        '\u{2062}' => Some(("UNICODE001", "Invisible Times (U+2062)", false)),
        '\u{2063}' => Some(("UNICODE001", "Invisible Separator (U+2063)", false)),
        '\u{2064}' => Some(("UNICODE001", "Invisible Plus (U+2064)", false)),
        '\u{FEFF}' => Some((
            "UNICODE001",
            "Zero Width No-Break Space / BOM (U+FEFF)",
            false,
        )),
        '\u{00AD}' => Some(("UNICODE001", "Soft Hyphen (U+00AD)", false)),
        '\u{034F}' => Some(("UNICODE001", "Combining Grapheme Joiner (U+034F)", false)),
        '\u{115F}' => Some(("UNICODE001", "Hangul Choseong Filler (U+115F)", false)),
        '\u{1160}' => Some(("UNICODE001", "Hangul Jungseong Filler (U+1160)", false)),
        '\u{3164}' => Some(("UNICODE001", "Hangul Filler (U+3164)", false)),
        '\u{FFA0}' => Some(("UNICODE001", "Halfwidth Hangul Filler (U+FFA0)", false)),
        '\u{061C}' => Some(("UNICODE002", "Arabic Letter Mark (U+061C)", false)),
        '\u{180E}' => Some(("UNICODE001", "Mongolian Vowel Separator (U+180E)", false)),
        _ => None,
    }
}

pub fn scan_unicode(content: &str, path: &Path) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (line_idx, line) in content.lines().enumerate() {
        let line_num = line_idx + 1;
        let mut col = 1usize;
        for c in line.chars() {
            if let Some((rule_id, desc, is_bidi)) = describe_invisible(c) {
                let (severity, help) = if is_bidi {
                    (
                        Severity::Error,
                        Some("Bidirectional control characters can reorder displayed code to hide malicious logic (CVE-2021-42574 Trojan Source attack)".to_string()),
                    )
                } else {
                    (
                        Severity::Warning,
                        Some("Invisible unicode characters can conceal malicious code or be used for obfuscation".to_string()),
                    )
                };
                findings.push(Finding {
                    path: path.to_path_buf(),
                    line: line_num,
                    col,
                    end_col: col + 1,
                    severity,
                    rule_id: rule_id.to_string(),
                    category: "UNICODE".to_string(),
                    message: format!("Invisible unicode character: {}", desc),
                    snippet: line.to_string(),
                    help,
                    suppressed_by: None,
                });
            }
            col += 1;
        }
    }
    findings
}

// ── Entropy scanner ───────────────────────────────────────────────────────────

static SECRET_KEYWORDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "auth_key",
    "authkey",
    "private_key",
    "privatekey",
    "access_key",
    "accesskey",
    "signing_key",
    "encryption_key",
    "client_secret",
    "app_secret",
];

static STRING_LITERAL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"["']([A-Za-z0-9+/=_\-]{16,})["']"#).unwrap());

fn shannon_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let mut freq = [0u32; 128];
    let mut count = 0usize;
    for b in s.bytes() {
        if (b as usize) < 128 {
            freq[b as usize] += 1;
            count += 1;
        }
    }
    if count == 0 {
        return 0.0;
    }
    let len = count as f64;
    freq.iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / len;
            -p * p.log2()
        })
        .sum()
}

pub fn scan_entropy(content: &str, path: &Path) -> Vec<Finding> {
    const ENTROPY_THRESHOLD: f64 = 4.5;

    let mut findings = Vec::new();
    for (line_idx, line) in content.lines().enumerate() {
        let line_lower = line.to_lowercase();
        if !SECRET_KEYWORDS.iter().any(|kw| line_lower.contains(kw)) {
            continue;
        }
        for cap in STRING_LITERAL_RE.captures_iter(line) {
            let full = cap.get(0).unwrap();
            let value = cap.get(1).unwrap().as_str();
            let entropy = shannon_entropy(value);
            if entropy >= ENTROPY_THRESHOLD {
                findings.push(Finding {
                    path: path.to_path_buf(),
                    line: line_idx + 1,
                    col: full.start() + 1,
                    end_col: full.end() + 1,
                    severity: Severity::Warning,
                    rule_id: "ENTROPY001".to_string(),
                    category: "SECRET".to_string(),
                    message: format!(
                        "High-entropy string ({:.2} bits/char) near secret keyword — possible hardcoded credential",
                        entropy
                    ),
                    snippet: line.to_string(),
                    help: Some("Verify this is not a real credential. Move secrets to environment variables or a secrets manager".to_string()),
                    suppressed_by: None,
                });
            }
        }
    }
    findings
}
