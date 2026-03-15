/// Suppression engine: inline comments + config-file entries.
///
/// Inline forms (any comment style — #, //, /* */, -- etc.):
///   codescan:ignore                       suppress all rules on this line
///   codescan:ignore RULE001               suppress one rule
///   codescan:ignore RULE001,RULE002       suppress multiple rules
///   codescan:ignore-next-line [rules]     suppress the *next* source line
///   codescan:ignore-start [rules]         begin block suppression
///   codescan:ignore-end                   end block suppression
///
/// Config form (codescan.toml [[suppress]] entries):
///   see SuppressionDef below.
use crate::finding::{Finding, Severity};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::str::FromStr;
use tracing::warn;

// ── Inline suppression map ────────────────────────────────────────────────────

/// Per-line suppression filter built from inline comments.
#[derive(Debug, Clone)]
pub enum LineFilter {
    /// Suppress every rule on this line.
    All,
    /// Suppress only the listed rule IDs (uppercase).
    Rules(HashSet<String>),
}

impl LineFilter {
    pub fn matches(&self, rule_id: &str) -> bool {
        match self {
            Self::All => true,
            Self::Rules(ids) => ids.contains(&rule_id.to_uppercase()),
        }
    }

    fn parse(spec: &str) -> Self {
        let spec = spec.trim();
        if spec.is_empty() || spec == "*" {
            return Self::All;
        }
        let ids = spec
            .split(',')
            .map(|s| s.trim().to_uppercase())
            .filter(|s| !s.is_empty())
            .collect();
        Self::Rules(ids)
    }
}

/// line_number → which rules are suppressed on that line
pub type InlineMap = HashMap<usize, LineFilter>;

/// Scan `content` for inline `codescan:` directives and return a map of
/// suppressed lines.
pub fn build_inline_map(content: &str) -> InlineMap {
    let mut map: InlineMap = HashMap::new();
    let mut block: Option<LineFilter> = None;

    for (idx, line) in content.lines().enumerate() {
        let ln = idx + 1;

        // Block end — stop suppressing but don't add this line
        if line.contains("codescan:ignore-end") {
            block = None;
            continue;
        }

        // If inside a block, mark this line suppressed
        if let Some(ref f) = block {
            map.entry(ln).or_insert_with(|| f.clone());
        }

        // Block start
        if let Some(filter) = extract_directive(line, "ignore-start") {
            block = Some(filter);
            continue;
        }

        // Next-line
        if let Some(filter) = extract_directive(line, "ignore-next-line") {
            map.entry(ln + 1).or_insert(filter);
            continue;
        }

        // Same-line — only add if not already covered by a block
        if let Some(filter) = extract_directive(line, "ignore") {
            map.entry(ln).or_insert(filter);
        }
    }

    map
}

fn extract_directive(line: &str, keyword: &str) -> Option<LineFilter> {
    let needle = format!("codescan:{}", keyword);
    let pos = line.find(&needle)?;
    let after = &line[pos + needle.len()..];

    // The character immediately after the keyword determines whether this is
    // a valid directive and what the separator is:
    //   ':' → codescan:ignore-next-line:RULE001  (colon separator)
    //   ' '/'\t'/end → codescan:ignore RULE001   (space separator or bare)
    //   anything else (e.g. '-') → keyword is a prefix of a longer word, skip
    let rest = match after.chars().next() {
        // Colon separator: codescan:ignore:RULE or codescan:ignore-next-line:RULE
        Some(':') => after[1..].trim_start(),
        // Whitespace or end-of-line
        None | Some(' ') | Some('\t') => after.trim_start(),
        // Continuation character (e.g. 'ignore' matching inside 'ignore-next-line')
        _ => return None,
    };

    // Rule spec runs until the next whitespace or end of line.
    // Trailing "reason:..." is stripped so users can annotate:
    //   codescan:ignore:SECRET001 reason:test-fixture
    let spec_end = rest
        .find(|c: char| c.is_whitespace())
        .unwrap_or(rest.len());
    let spec = rest[..spec_end]
        .split("reason:")
        .next()
        .unwrap_or("")
        .trim_matches(':'); // handle accidental double colons

    Some(LineFilter::parse(spec))
}

// ── Config-based suppressions ─────────────────────────────────────────────────

/// One `[[suppress]]` entry in codescan.toml.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SuppressionDef {
    /// Exact relative or absolute file path.
    #[serde(default)]
    pub file: Option<String>,

    /// Glob pattern matched against the file path.
    #[serde(default)]
    pub glob: Option<String>,

    /// Only suppress on this specific line number.
    #[serde(default)]
    pub line: Option<usize>,

    /// Rule IDs to suppress. `["*"]` or `[]` = suppress all rules.
    #[serde(default)]
    pub rules: Vec<String>,

    /// Suppress all rules belonging to these categories.
    #[serde(default)]
    pub categories: Vec<String>,

    /// Suppress findings whose severity is ≤ this level.
    /// E.g. `"warning"` suppresses info + warnings but not errors.
    #[serde(default)]
    pub max_severity: Option<String>,

    /// Human-readable reason (documentation only).
    #[serde(default)]
    pub reason: Option<String>,
}

/// Pre-compiled form of a `SuppressionDef`.
pub struct CompiledSuppression {
    def: SuppressionDef,
    glob_set: Option<GlobSet>,
    max_severity: Option<Severity>,
    /// Normalized rule IDs; empty vec = match all
    rule_ids: HashSet<String>,
    all_rules: bool,
}

impl CompiledSuppression {
    pub fn compile(def: SuppressionDef) -> Option<Self> {
        let glob_set = if let Some(ref pattern) = def.glob {
            let mut b = GlobSetBuilder::new();
            match Glob::new(pattern) {
                Ok(g) => {
                    b.add(g);
                }
                Err(e) => {
                    warn!(pattern, err = %e, "invalid suppress glob pattern, skipping entry");
                    return None;
                }
            }
            b.build().ok()
        } else {
            None
        };

        let max_severity = def
            .max_severity
            .as_deref()
            .and_then(|s| Severity::from_str(s).ok());

        let all_rules = def.rules.iter().any(|r| r == "*") || def.rules.is_empty();
        let rule_ids: HashSet<String> = if all_rules {
            HashSet::new()
        } else {
            def.rules.iter().map(|s| s.to_uppercase()).collect()
        };

        Some(Self {
            def,
            glob_set,
            max_severity,
            rule_ids,
            all_rules,
        })
    }

    /// Returns `Some(reason)` when this entry suppresses the finding,
    /// `None` when it does not.
    pub fn check(&self, path: &Path, finding: &Finding) -> Option<String> {
        // ── File match ────────────────────────────────────────────────────────
        if let Some(ref f) = self.def.file {
            let target = Path::new(f);
            // Accept exact match or path-suffix match (e.g. "src/auth.py" matches ".../src/auth.py")
            if path != target && !path.ends_with(target) {
                return None;
            }
        }
        if let Some(ref gs) = self.glob_set {
            if !gs.is_match(path) {
                return None;
            }
        }

        // ── Line match ────────────────────────────────────────────────────────
        if let Some(ln) = self.def.line {
            if finding.line != ln {
                return None;
            }
        }

        // ── Rule / category match ─────────────────────────────────────────────
        let rule_match = self.all_rules
            || self.rule_ids.contains(&finding.rule_id.to_uppercase());
        let cat_match = !self.def.categories.is_empty()
            && self
                .def
                .categories
                .iter()
                .any(|c| c.to_uppercase() == finding.category.to_uppercase());

        // Both empty = match all; otherwise at least one must match
        if !self.all_rules && !self.def.categories.is_empty() {
            if !rule_match && !cat_match {
                return None;
            }
        } else if !self.all_rules && !rule_match {
            return None;
        } else if !self.def.categories.is_empty() && !self.all_rules && !cat_match {
            return None;
        }

        // ── Severity ceiling ──────────────────────────────────────────────────
        if let Some(max) = self.max_severity {
            if finding.severity > max {
                return None;
            }
        }

        // Build a reason label for the `suppressed_by` field
        let label = self
            .def
            .reason
            .clone()
            .unwrap_or_else(|| format!("config suppress ({})", self.location_desc()));
        Some(label)
    }

    fn location_desc(&self) -> String {
        match (&self.def.file, &self.def.glob) {
            (Some(f), _) => f.clone(),
            (_, Some(g)) => g.clone(),
            _ => "global".to_string(),
        }
    }
}

pub fn compile_all(defs: Vec<SuppressionDef>) -> Vec<CompiledSuppression> {
    defs.into_iter()
        .filter_map(CompiledSuppression::compile)
        .collect()
}

// ── Combined suppression check ────────────────────────────────────────────────

/// Returns `Some(reason)` when the finding should be suppressed, `None` otherwise.
pub fn check(
    finding: &Finding,
    inline: &InlineMap,
    config: &[CompiledSuppression],
) -> Option<String> {
    // 1. Inline suppression
    if let Some(filter) = inline.get(&finding.line) {
        if filter.matches(&finding.rule_id) {
            return Some("inline codescan:ignore".to_string());
        }
    }

    // 2. Config suppressions
    for cs in config {
        if let Some(reason) = cs.check(&finding.path, finding) {
            return Some(reason);
        }
    }

    None
}
