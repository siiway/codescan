mod cli;
mod config;
mod finding;
mod output;
mod rules;
mod scanner;
mod suppress;

use clap::Parser;
use cli::Cli;
use config::Config;
use finding::Severity;
use output::{Format, Formatter};
use scanner::Scanner;
use std::{
    fs::File,
    io::{self, BufWriter, IsTerminal},
    path::PathBuf,
};
use tracing::{debug, error, info, warn};

fn main() {
    let cli = Cli::parse();

    // ── Logging ───────────────────────────────────────────────────────────────
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .without_time()
        .init();

    // ── Config ────────────────────────────────────────────────────────────────
    debug!(path = %cli.config.display(), "loading config");
    let config = Config::load(&cli.config);

    // ── Custom rules ──────────────────────────────────────────────────────────
    // Sources: --rules-file flags + [rules] extra_files in config
    let custom_rule_paths: Vec<PathBuf> = cli
        .rules_file
        .iter()
        .cloned()
        .chain(config.rules.extra_files.iter().map(|s| PathBuf::from(s)))
        .collect();

    let mut custom_rules: Vec<rules::CompiledRule> = Vec::new();
    for path in &custom_rule_paths {
        debug!(path = %path.display(), "loading custom rules");
        let loaded = rules::load_custom_rules(path);
        info!(path = %path.display(), count = loaded.len(), "loaded custom rules");
        custom_rules.extend(loaded);
    }

    // ── List rules and exit ───────────────────────────────────────────────────
    if cli.list_rules {
        rules::list_rules(&custom_rules);
        std::process::exit(0);
    }

    // ── Suppressions ──────────────────────────────────────────────────────────
    let suppressions = suppress::compile_all(config.suppressions.clone());
    debug!(count = suppressions.len(), "loaded config suppressions");

    // ── Interactive / format ──────────────────────────────────────────────────
    let interactive = cli
        .interactive
        .unwrap_or_else(|| io::stdout().is_terminal());
    let format = Format::resolve(&cli.format, interactive);

    // ── Scanner ───────────────────────────────────────────────────────────────
    let scanner = Scanner::new(&cli, &config);
    let input_paths = cli.all_input_paths();
    info!(paths = input_paths.len(), "starting scan");

    if !cli.quiet && interactive {
        eprint!("scanning {} path(s)...", input_paths.len());
    }

    let findings = scanner.scan(&input_paths, &cli, &config, &custom_rules, &suppressions);

    if !cli.quiet && interactive {
        eprintln!(" done ({} findings)", findings.len());
    }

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

    info!(errors, warnings, infos, suppressed, "scan complete");
    if errors > 0 {
        warn!(count = errors, "findings at error severity");
    }

    // ── Output ────────────────────────────────────────────────────────────────
    let exit_code = {
        let formatter = Formatter::new(format, interactive);

        let result = if let Some(out_path) = &cli.output {
            debug!(path = %out_path.display(), "writing findings to file");
            match File::create(out_path) {
                Ok(f) => {
                    let mut w = BufWriter::new(f);
                    formatter.write_findings(&findings, &mut w, cli.quiet)
                }
                Err(e) => {
                    error!(path = %out_path.display(), err = %e, "could not create output file");
                    std::process::exit(2);
                }
            }
        } else {
            let stdout = io::stdout();
            let mut w = BufWriter::new(stdout.lock());
            formatter.write_findings(&findings, &mut w, cli.quiet)
        };

        if let Err(e) = result {
            error!(err = %e, "failed to write output");
            std::process::exit(2);
        }

        let fail_threshold = match cli.fail_on.to_lowercase().as_str() {
            "never" => None,
            "info" | "i" => Some(Severity::Info),
            "warning" | "warn" | "w" => Some(Severity::Warning),
            _ => Some(Severity::Error),
        };
        match fail_threshold {
            Some(threshold) => {
                if findings
                    .iter()
                    .filter(|f| f.suppressed_by.is_none())
                    .any(|f| f.severity >= threshold)
                {
                    1
                } else {
                    0
                }
            }
            None => 0,
        }
    };

    std::process::exit(exit_code);
}
