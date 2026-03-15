use crate::finding::{Finding, Severity};
use colored::Colorize;
use std::io::Write;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    /// Cargo-style coloured output for humans
    Pretty,
    /// Newline-delimited JSON objects (one per finding)
    Json,
    /// Plain colon-delimited text (for grep, awk, CI logs)
    Text,
}

impl Format {
    pub fn resolve(value: &str, interactive: bool) -> Self {
        match value {
            "pretty" => Format::Pretty,
            "json" => Format::Json,
            "text" => Format::Text,
            _ => {
                if interactive {
                    Format::Pretty
                } else {
                    Format::Text
                }
            }
        }
    }
}

pub struct Formatter {
    pub format: Format,
    pub interactive: bool,
}

impl Formatter {
    pub fn new(format: Format, interactive: bool) -> Self {
        Self {
            format,
            interactive,
        }
    }

    pub fn write_findings<W: Write>(
        &self,
        findings: &[Finding],
        out: &mut W,
        quiet: bool,
    ) -> std::io::Result<()> {
        match self.format {
            Format::Pretty => self.write_pretty(findings, out, quiet),
            Format::Json => self.write_json(findings, out, quiet),
            Format::Text => self.write_text(findings, out, quiet),
        }
    }

    // ── Pretty (cargo-like) ───────────────────────────────────────────────────

    fn write_pretty<W: Write>(
        &self,
        findings: &[Finding],
        out: &mut W,
        quiet: bool,
    ) -> std::io::Result<()> {
        let use_color = self.interactive;

        for f in findings {
            let sev_label = match f.severity {
                Severity::Error => {
                    if use_color {
                        format!("error[{}]", f.rule_id).red().bold().to_string()
                    } else {
                        format!("error[{}]", f.rule_id)
                    }
                }
                Severity::Warning => {
                    if use_color {
                        format!("warning[{}]", f.rule_id)
                            .yellow()
                            .bold()
                            .to_string()
                    } else {
                        format!("warning[{}]", f.rule_id)
                    }
                }
                Severity::Info => {
                    if use_color {
                        format!("info[{}]", f.rule_id).cyan().bold().to_string()
                    } else {
                        format!("info[{}]", f.rule_id)
                    }
                }
            };

            // Header line
            writeln!(out, "{}: {}", sev_label, f.message)?;

            // Compute gutter dimensions up front so --> and | share the same indent.
            // gutter_width = digits in line number (e.g. 3 for "334").
            // All structural characters ( --> and | ) are at column gutter_width + 1.
            let line_num_str = f.line.to_string();
            let gutter_width = line_num_str.len(); // just the digit count
            let margin = " ".repeat(gutter_width); // blank prefix, same width as line number

            let pipe = if use_color {
                "|".blue().bold().to_string()
            } else {
                "|".to_string()
            };
            let arrow = if use_color {
                "-->".blue().bold().to_string()
            } else {
                "-->".to_string()
            };

            // "   --> path:line:col"  (margin + space + --> + space + location)
            writeln!(
                out,
                "{} {} {}:{}:{}",
                margin,
                arrow,
                f.path.display(),
                f.line,
                f.col
            )?;

            // "   |"
            writeln!(out, "{} {}", margin, pipe)?;

            // Truncate very long snippets
            let snippet = truncate_snippet(&f.snippet, 120);

            // "334 | <snippet>"  (line number right-aligned to gutter_width, then space + | + space)
            writeln!(
                out,
                "{:>width$} {} {}",
                line_num_str,
                pipe,
                snippet,
                width = gutter_width
            )?;

            // Caret underline: "   | <padding><carets>"
            let col0 = f.col.saturating_sub(1);
            let len = f.match_len().max(1);
            let padding = " ".repeat(col0.min(snippet.len()));
            let carets = "^".repeat(len.min(snippet.len().saturating_sub(col0).max(1)));
            let underline = if use_color {
                format!("{}{}", padding, carets).red().to_string()
            } else {
                format!("{}{}", padding, carets)
            };
            writeln!(out, "{} {} {}", margin, pipe, underline)?;

            // "   = help: ..."  (margin + space + = help: + space + text)
            if let Some(help) = f.help.as_deref() {
                let note_label = if use_color {
                    "= help:".blue().bold().to_string()
                } else {
                    "= help:".to_string()
                };
                writeln!(out, "{} {} {}", margin, note_label, help)?;
            }

            // Show suppression reason when --show-suppressed
            if let Some(ref reason) = f.suppressed_by {
                let label = if use_color {
                    "= suppressed:".dimmed().to_string()
                } else {
                    "= suppressed:".to_string()
                };
                writeln!(out, "{} {} {}", margin, label, reason)?;
            }

            writeln!(out)?;
        }

        if !quiet {
            self.write_summary_pretty(findings, out, use_color)?;
        }

        Ok(())
    }

    fn write_summary_pretty<W: Write>(
        &self,
        findings: &[Finding],
        out: &mut W,
        use_color: bool,
    ) -> std::io::Result<()> {
        let errors = findings
            .iter()
            .filter(|f| f.severity == Severity::Error && f.suppressed_by.is_none())
            .count();
        let warnings = findings
            .iter()
            .filter(|f| f.severity == Severity::Warning && f.suppressed_by.is_none())
            .count();
        let infos = findings
            .iter()
            .filter(|f| f.severity == Severity::Info && f.suppressed_by.is_none())
            .count();
        let suppressed = findings
            .iter()
            .filter(|f| f.suppressed_by.is_some())
            .count();

        let active_total = errors + warnings + infos;
        if active_total == 0 && suppressed == 0 {
            let msg = "no findings";
            if use_color {
                writeln!(out, "{}", msg.green().bold())?;
            } else {
                writeln!(out, "{}", msg)?;
            }
            return Ok(());
        }

        let sup_str = if suppressed > 0 {
            format!(", {} suppressed", suppressed)
        } else {
            String::new()
        };
        let summary = format!(
            "found {} error{}, {} warning{}, {} note{}{}",
            errors,
            if errors == 1 { "" } else { "s" },
            warnings,
            if warnings == 1 { "" } else { "s" },
            infos,
            if infos == 1 { "" } else { "s" },
            sup_str,
        );

        if use_color {
            if errors > 0 {
                writeln!(out, "{}", summary.red().bold())?;
            } else if warnings > 0 {
                writeln!(out, "{}", summary.yellow().bold())?;
            } else {
                writeln!(out, "{}", summary.cyan())?;
            }
        } else {
            writeln!(out, "{}", summary)?;
        }

        Ok(())
    }

    // ── JSON ──────────────────────────────────────────────────────────────────

    fn write_json<W: Write>(
        &self,
        findings: &[Finding],
        out: &mut W,
        quiet: bool,
    ) -> std::io::Result<()> {
        for f in findings {
            let line = serde_json::to_string(f).unwrap_or_else(|_| "{}".to_string());
            writeln!(out, "{}", line)?;
        }
        if !quiet {
            // Summary as a JSON meta object on stderr
            let errors = findings
                .iter()
                .filter(|f| f.severity == Severity::Error)
                .count();
            let warnings = findings
                .iter()
                .filter(|f| f.severity == Severity::Warning)
                .count();
            let infos = findings
                .iter()
                .filter(|f| f.severity == Severity::Info)
                .count();
            eprintln!(
                "{{\"summary\":{{\"errors\":{},\"warnings\":{},\"infos\":{}}}}}",
                errors, warnings, infos
            );
        }
        Ok(())
    }

    // ── Plain text ────────────────────────────────────────────────────────────

    fn write_text<W: Write>(
        &self,
        findings: &[Finding],
        out: &mut W,
        quiet: bool,
    ) -> std::io::Result<()> {
        for f in findings {
            // path:line:col:severity:rule:message
            writeln!(
                out,
                "{}:{}:{}:{}:{}:{}",
                f.path.display(),
                f.line,
                f.col,
                f.severity,
                f.rule_id,
                f.message,
            )?;
        }
        if !quiet {
            let errors = findings
                .iter()
                .filter(|f| f.severity == Severity::Error)
                .count();
            let warnings = findings
                .iter()
                .filter(|f| f.severity == Severity::Warning)
                .count();
            let infos = findings
                .iter()
                .filter(|f| f.severity == Severity::Info)
                .count();
            writeln!(
                out,
                "# errors={} warnings={} infos={}",
                errors, warnings, infos
            )?;
        }
        Ok(())
    }
}

fn truncate_snippet(s: &str, max_len: usize) -> &str {
    if s.len() <= max_len {
        s.trim_end_matches(['\r', '\n'])
    } else {
        // Try to truncate on a char boundary
        let mut end = max_len;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    }
}
