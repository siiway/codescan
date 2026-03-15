use crate::{
    cli::Cli,
    config::Config,
    finding::{Finding, Severity},
    rules::{self, CompiledRule},
    suppress::{self, CompiledSuppression},
};
use ignore::WalkBuilder;
use std::{path::Path, str::FromStr, sync::mpsc};
use tracing::{debug, warn};

pub struct Scanner {
    pub min_severity: Severity,
    pub only_rules: Vec<String>,
    pub skip_rules: Vec<String>,
    pub max_filesize: u64,
    pub skip_binary: bool,
    pub entropy_scan: bool,
    pub show_suppressed: bool,
    pub disabled_rules: Vec<String>,
}

impl Scanner {
    pub fn new(cli: &Cli, config: &Config) -> Self {
        let min_severity = Severity::from_str(&cli.severity).unwrap_or_else(|e| {
            warn!(err = %e, "invalid severity, defaulting to 'warning'");
            Severity::Warning
        });
        Self {
            min_severity,
            only_rules: cli.only_rules.iter().map(|s| s.to_uppercase()).collect(),
            skip_rules: cli.skip_rules.iter().map(|s| s.to_uppercase()).collect(),
            max_filesize: if cli.max_filesize != 10485760 {
                cli.max_filesize
            } else {
                config.scanner.max_file_size
            },
            skip_binary: config.scanner.skip_binary,
            entropy_scan: config.scanner.entropy_scan,
            show_suppressed: config.scanner.show_suppressed || cli.show_suppressed,
            disabled_rules: config
                .rules
                .disabled
                .iter()
                .map(|s| s.to_uppercase())
                .collect(),
        }
    }

    fn rule_enabled(&self, rule_id: &str) -> bool {
        let id = rule_id.to_uppercase();
        if self.disabled_rules.contains(&id) {
            return false;
        }
        if !self.skip_rules.is_empty() && self.skip_rules.contains(&id) {
            return false;
        }
        if !self.only_rules.is_empty() && !self.only_rules.contains(&id) {
            return false;
        }
        true
    }

    pub fn scan_file(
        &self,
        path: &Path,
        custom_rules: &[CompiledRule],
        suppressions: &[CompiledSuppression],
    ) -> Vec<Finding> {
        // Size check
        if let Ok(meta) = std::fs::metadata(path) {
            if meta.len() > self.max_filesize {
                debug!(path = %path.display(), size = meta.len(), "skipping oversized file");
                return Vec::new();
            }
        }

        let content = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                warn!(path = %path.display(), err = %e, "could not read file");
                return Vec::new();
            }
        };

        // Binary check: null byte in first 8 KiB
        if self.skip_binary {
            let probe = &content[..content.len().min(8192)];
            if probe.contains(&0u8) {
                debug!(path = %path.display(), "skipping binary file");
                return Vec::new();
            }
        }

        let text = match std::str::from_utf8(&content) {
            Ok(s) => s,
            Err(_) => {
                debug!(path = %path.display(), "skipping non-UTF-8 file");
                return Vec::new();
            }
        };

        // Build inline suppression map for this file
        let inline = suppress::build_inline_map(text);

        // Collect active rules (built-in + custom)
        let builtin = rules::builtin_rules();
        let active: Vec<&CompiledRule> = builtin
            .iter()
            .chain(custom_rules.iter())
            .filter(|r| self.rule_enabled(&r.id))
            .collect();

        let mut findings = Vec::new();

        for (line_idx, line) in text.lines().enumerate() {
            let line_num = line_idx + 1;
            let mut line_findings = rules::scan_line(line, line_num, path, &active);
            line_findings.retain(|f| f.severity >= self.min_severity);
            findings.extend(line_findings);
        }

        // Unicode scan
        if self.rule_enabled("UNICODE001")
            || self.rule_enabled("UNICODE002")
            || self.rule_enabled("UNICODE003")
        {
            let mut unicode = rules::scan_unicode(text, path);
            unicode.retain(|f| f.severity >= self.min_severity && self.rule_enabled(&f.rule_id));
            findings.extend(unicode);
        }

        // Entropy scan
        if self.entropy_scan && self.rule_enabled("ENTROPY001") {
            let mut entropy = rules::scan_entropy(text, path);
            entropy.retain(|f| f.severity >= self.min_severity);
            findings.extend(entropy);
        }

        // Apply suppressions
        for finding in &mut findings {
            if let Some(reason) = suppress::check(finding, &inline, suppressions) {
                finding.suppressed_by = Some(reason);
            }
        }

        // Drop suppressed findings unless show_suppressed is on
        if !self.show_suppressed {
            findings.retain(|f| f.suppressed_by.is_none());
        }

        findings
    }

    pub fn scan(
        &self,
        paths: &[std::path::PathBuf],
        cli: &Cli,
        config: &Config,
        custom_rules: &[CompiledRule],
        suppressions: &[CompiledSuppression],
    ) -> Vec<Finding> {
        let (tx, rx) = mpsc::channel::<Vec<Finding>>();

        let mut builder = WalkBuilder::new(&paths[0]);
        for p in &paths[1..] {
            builder.add(p);
        }
        builder
            .hidden(!cli.hidden)
            .git_ignore(!cli.no_gitignore)
            .git_global(false)
            .git_exclude(false);

        let mut override_builder = ignore::overrides::OverrideBuilder::new(".");
        for pat in &cli.exclude {
            let neg = format!("!{}", pat);
            if let Err(e) = override_builder.add(&neg) {
                warn!(pattern = pat, err = %e, "invalid exclude pattern, skipping");
            }
        }
        for pat in &config.exclude.paths {
            let _ = override_builder.add(&format!("!{}", pat));
        }
        if let Ok(ov) = override_builder.build() {
            builder.overrides(ov);
        }

        if let Some(t) = cli.threads {
            builder.threads(t);
        }

        let walker = builder.build_parallel();
        let scanner = self;

        walker.run(|| {
            let tx = tx.clone();
            Box::new(move |result| {
                if let Ok(entry) = result {
                    if entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
                        let f = scanner.scan_file(entry.path(), custom_rules, suppressions);
                        if !f.is_empty() {
                            let _ = tx.send(f);
                        }
                    }
                }
                ignore::WalkState::Continue
            })
        });

        drop(tx);

        let mut findings: Vec<Finding> = rx.into_iter().flatten().collect();
        findings.sort_by(|a, b| {
            a.path
                .cmp(&b.path)
                .then(a.line.cmp(&b.line))
                .then(a.col.cmp(&b.col))
        });
        findings
    }
}
