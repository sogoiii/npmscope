use chrono::NaiveDate;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(
    name = "npm-stats",
    version,
    about = "CLI for querying npm package download statistics",
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Output format
    #[arg(long, short = 'o', global = true, value_enum, default_value = "table")]
    pub format: OutputFormat,

    /// Display ASCII chart of download trends
    #[arg(long, short = 'c', global = true)]
    pub chart: bool,

    /// Disable colored output
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Disable progress bars
    #[arg(long, global = true)]
    pub no_progress: bool,

    /// Enable verbose logging
    #[arg(long, short = 'v', global = true)]
    pub verbose: bool,

    /// Pretty-print JSON output (only applies to -o json)
    #[arg(long, global = true)]
    pub pretty: bool,
}

#[derive(Subcommand, Debug)]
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

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Period {
    #[value(name = "week")]
    LastWeek,
    #[value(name = "month")]
    LastMonth,
    #[value(name = "year")]
    LastYear,
}

impl Period {
    pub fn to_date_range(self) -> crate::models::DateRange {
        use crate::models::DateRange;
        match self {
            Period::LastWeek => DateRange::last_week(),
            Period::LastMonth => DateRange::last_month(),
            Period::LastYear => DateRange::last_year(),
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
