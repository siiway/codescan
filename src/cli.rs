use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "codescan",
    version,
    about = "Fast, configurable source code security scanner",
    after_help = "Examples:\n  codescan ./src\n  codescan -e vendor/ -e '*.min.js' ./\n  codescan --format json -o results.json ./src\n  codescan --only-rules SECRET001,SECRET002 --severity error ."
)]
pub struct Cli {
    /// Paths to scan (positional)
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,

    /// Input paths to scan (flag form of PATH)
    #[arg(short, long, value_name = "PATH")]
    pub input: Vec<PathBuf>,

    /// Output file (default: stdout)
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,

    /// Glob patterns to exclude (can be specified multiple times)
    #[arg(short, long, value_name = "PATTERN")]
    pub exclude: Vec<String>,

    /// Config file path
    #[arg(short, long, value_name = "FILE", default_value = "codescan.toml")]
    pub config: PathBuf,

    /// Output format: auto, pretty, json, text
    #[arg(short, long, value_name = "FORMAT", default_value = "auto")]
    pub format: String,

    /// Force interactive mode on/off (auto-detected from tty if omitted)
    #[arg(long, value_name = "BOOL", num_args = 0..=1, default_missing_value = "true")]
    pub interactive: Option<bool>,

    /// Minimum severity to report: info, warning, error
    #[arg(long, value_name = "LEVEL", default_value = "warning")]
    pub severity: String,

    /// Only run these rules (comma-separated rule IDs)
    #[arg(long, value_name = "RULES", value_delimiter = ',')]
    pub only_rules: Vec<String>,

    /// Skip these rules (comma-separated rule IDs)
    #[arg(long, value_name = "RULES", value_delimiter = ',')]
    pub skip_rules: Vec<String>,

    /// Number of scanner threads (default: number of logical CPUs)
    #[arg(short = 'j', long, value_name = "N")]
    pub threads: Option<usize>,

    /// Do not respect .gitignore files
    #[arg(long)]
    pub no_gitignore: bool,

    /// Include hidden files and directories
    #[arg(long)]
    pub hidden: bool,

    /// Skip files larger than BYTES (default: 10 MiB)
    #[arg(long, value_name = "BYTES", default_value = "10485760")]
    pub max_filesize: u64,

    /// Suppress progress and summary output
    #[arg(short, long)]
    pub quiet: bool,

    /// Exit with code 1 only when findings at this severity or above are found.
    /// Use "never" to always exit 0 (informational mode).
    #[arg(long, value_name = "LEVEL", default_value = "error")]
    pub fail_on: String,

    /// Paths to JSON files with additional custom rules (can be specified multiple times)
    #[arg(long, value_name = "FILE")]
    pub rules_file: Vec<PathBuf>,

    /// Include suppressed findings in output (tagged with suppression reason)
    #[arg(long)]
    pub show_suppressed: bool,

    /// List all available rules and exit
    #[arg(long)]
    pub list_rules: bool,
}

impl Cli {
    /// Merged list of all input paths (positional + --input)
    pub fn all_input_paths(&self) -> Vec<PathBuf> {
        let mut paths = self.paths.clone();
        paths.extend(self.input.iter().cloned());
        if paths.is_empty() {
            paths.push(PathBuf::from("."));
        }
        paths
    }
}
