use clap::{Parser as ClapParser, Subcommand};
use mgtg::config::{Config, OutputFormat, SeverityFilter};
use mgtg::scanner::Scanner;

#[derive(ClapParser)]
#[command(name = "mgtg", version, about = "Mathematical static analysis suite for memory, complexity, gaps, and computation")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scan a file or directory for potential issues
    Scan {
        /// Path to file or directory
        path: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,

        /// Quiet output (just health score)
        #[arg(long)]
        quiet: bool,

        /// Minimum severity: error, warning, info (default: info)
        #[arg(long, default_value = "info")]
        min_severity: String,

        /// Disable memory analysis
        #[arg(long)]
        no_memory: bool,

        /// Disable complexity analysis
        #[arg(long)]
        no_complexity: bool,

        /// Disable gap analysis
        #[arg(long)]
        no_gaps: bool,

        /// Disable computation analysis
        #[arg(long)]
        no_computation: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Scan {
            path,
            json,
            quiet,
            min_severity,
            no_memory,
            no_complexity,
            no_gaps,
            no_computation,
        } => {
            let format = if json {
                OutputFormat::Json
            } else if quiet {
                OutputFormat::Quiet
            } else {
                OutputFormat::Pretty
            };

            let severity = match min_severity.as_str() {
                "error" => SeverityFilter::Error,
                "warning" => SeverityFilter::Warning,
                _ => SeverityFilter::Info,
            };

            let config = Config {
                memory: !no_memory,
                complexity: !no_complexity,
                gaps: !no_gaps,
                computation: !no_computation,
                min_severity: severity,
                output_format: format,
            };

            let scanner = Scanner::new(config);
            match scanner.scan_path(&path) {
                Ok(output) => println!("{}", output),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
    }
}
