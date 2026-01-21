//! CLI argument definitions using clap derive macros.

use chrono::NaiveDate;
use clap::{Parser, Subcommand, ValueEnum};

/// CLI argument parser.
#[derive(Parser, Debug)]
#[command(
    name = "npm-stats",
    version,
    about = "CLI for querying npm package download statistics",
    long_about = None
)]
#[allow(missing_docs)] // Fields have clap help attrs
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Output format
    #[arg(long, short = 'o', global = true, value_enum, default_value = "table")]
    pub format: OutputFormat,

    /// Display ASCII chart of download trends
    #[arg(long, short = 'c', global = true)]
    pub chart: bool,

    /// Disable progress bars
    #[arg(long, global = true)]
    pub no_progress: bool,

    /// Enable verbose logging
    #[arg(long, short = 'v', global = true)]
    pub verbose: bool,

    /// Pretty-print JSON output (only applies to -o json)
    #[arg(long, global = true)]
    pub pretty: bool,

    /// Calculate moving averages (comma-separated windows, default: 7)
    #[arg(long, global = true, value_delimiter = ',', num_args = 0.., default_missing_value = "7")]
    pub ma: Option<Vec<usize>>,
}

/// CLI subcommands.
#[derive(Subcommand, Debug)]
#[allow(missing_docs)] // Variants have help attrs
pub enum Commands {
    /// Get download statistics for a package
    Package {
        /// Package name (e.g., "react", "@types/node")
        package: String,

        /// Time period
        #[arg(long, short = 'p', value_enum, default_value = "week")]
        period: Period,

        /// Custom start date (YYYY-MM-DD) - requires --end
        #[arg(long, requires = "end")]
        start: Option<NaiveDate>,

        /// Custom end date (YYYY-MM-DD) - requires --start
        #[arg(long, requires = "start")]
        end: Option<NaiveDate>,
    },

    /// Compare download statistics for multiple packages
    Compare {
        /// Package names to compare
        #[arg(required = true, num_args = 2..)]
        packages: Vec<String>,

        /// Time period
        #[arg(long, short = 'p', value_enum, default_value = "week")]
        period: Period,

        /// Custom start date (YYYY-MM-DD) - requires --end
        #[arg(long, requires = "end")]
        start: Option<NaiveDate>,

        /// Custom end date (YYYY-MM-DD) - requires --start
        #[arg(long, requires = "start")]
        end: Option<NaiveDate>,
    },

    /// Get top N most downloaded packages
    Top {
        /// Number of packages to show (max 250)
        #[arg(default_value = "10")]
        n: usize,

        /// Time period for download stats
        #[arg(long, short = 'p', value_enum, default_value = "week")]
        period: Period,
    },

    /// Show current configuration
    Config,
}

/// Time period presets.
#[derive(Debug, Clone, Copy, ValueEnum)]
#[allow(missing_docs)] // Variants have help attrs
pub enum Period {
    /// Last 7 days.
    #[value(name = "week")]
    LastWeek,
    /// Last 30 days.
    #[value(name = "month")]
    LastMonth,
    /// Last 365 days.
    #[value(name = "year")]
    LastYear,
}

impl Period {
    /// Convert to concrete [`DateRange`](crate::models::DateRange).
    pub fn to_date_range(self) -> crate::models::DateRange {
        use crate::models::DateRange;
        match self {
            Period::LastWeek => DateRange::last_week(),
            Period::LastMonth => DateRange::last_month(),
            Period::LastYear => DateRange::last_year(),
        }
    }
}

/// Output format options.
#[derive(Debug, Clone, Copy, ValueEnum)]
#[allow(missing_docs)] // Variants have help attrs
pub enum OutputFormat {
    /// Terminal table with Unicode borders.
    Table,
    /// JSON (use `--pretty` for formatted output).
    Json,
    /// CSV for spreadsheet import.
    Csv,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_period_to_date_range_last_week() {
        let range = Period::LastWeek.to_date_range();
        assert_eq!(range.days(), 7);
    }

    #[test]
    fn test_period_to_date_range_last_month() {
        let range = Period::LastMonth.to_date_range();
        assert_eq!(range.days(), 30);
    }

    #[test]
    fn test_period_to_date_range_last_year() {
        let range = Period::LastYear.to_date_range();
        assert_eq!(range.days(), 365);
    }

    #[test]
    fn test_ma_flag_with_values() {
        // --ma flag with comma-separated values placed after subcommand
        let cli = Cli::parse_from(["npm-stats", "package", "react", "--ma", "7,30"]);
        assert_eq!(cli.ma, Some(vec![7, 30]));
    }

    #[test]
    fn test_ma_flag_without_values_defaults_to_7() {
        // --ma without value defaults to 7-day window
        let cli = Cli::parse_from(["npm-stats", "package", "react", "--ma"]);
        assert_eq!(cli.ma, Some(vec![7]));
    }

    #[test]
    fn test_ma_flag_single_value() {
        let cli = Cli::parse_from(["npm-stats", "package", "react", "--ma", "14"]);
        assert_eq!(cli.ma, Some(vec![14]));
    }

    #[test]
    fn test_ma_flag_not_set() {
        let cli = Cli::parse_from(["npm-stats", "package", "react"]);
        assert!(cli.ma.is_none());
    }
}
