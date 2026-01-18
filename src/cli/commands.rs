//! Command execution handlers.

use crate::cli::args::{Commands, OutputFormat, Period};
use crate::error::Result;
use crate::models::DateRange;
use crate::npm::{NpmClient, NpmsClient};
use crate::output;
use chrono::NaiveDate;
use futures::stream::{self, StreamExt};
use reqwest::Client;
use tracing::info;

/// Execute a CLI command with the given options.
///
/// Dispatches to the appropriate handler based on the command variant.
pub async fn execute(
    command: Commands,
    format: OutputFormat,
    chart: bool,
    no_color: bool,
    no_progress: bool,
    pretty: bool,
) -> Result<()> {
    match command {
        Commands::Package {
            package,
            period,
            start,
            end,
        } => {
            let range = resolve_date_range(period, start, end)?;
            execute_package(&package, range, format, chart, no_color, no_progress, pretty).await
        }
        Commands::Compare {
            packages,
            period,
            start,
            end,
        } => {
            let range = resolve_date_range(period, start, end)?;
            execute_compare(&packages, range, format, no_color, no_progress, pretty).await
        }
        Commands::Top { n, period } => {
            let range = period.to_date_range();
            execute_top(n, range, format, no_color, no_progress, pretty).await
        }
        Commands::Config => {
            execute_config();
            Ok(())
        }
    }
}

async fn execute_package(
    package: &str,
    range: DateRange,
    format: OutputFormat,
    chart: bool,
    _no_color: bool,
    no_progress: bool,
    pretty: bool,
) -> Result<()> {
    info!("Fetching stats for package: {}", package);

    let client = NpmClient::new().with_progress(!no_progress);
    let stats = client.get_downloads(package, range).await?;

    // Show chart if requested
    if chart {
        println!("{}", output::format_chart(&stats));
        return Ok(());
    }

    let output = match format {
        OutputFormat::Table => output::format_table(&stats),
        OutputFormat::Json => output::format_json(&stats, pretty)?,
        OutputFormat::Csv => output::format_csv(&stats)?,
    };

    println!("{output}");
    Ok(())
}

async fn execute_compare(
    packages: &[String],
    range: DateRange,
    format: OutputFormat,
    _no_color: bool,
    no_progress: bool,
    pretty: bool,
) -> Result<()> {
    info!("Comparing {} packages", packages.len());

    let client = NpmClient::new().with_progress(!no_progress);

    // Fetch packages in parallel with bounded concurrency (max 10 concurrent)
    let futures = packages.iter().map(|package| {
        let pkg = package.clone();
        let client = client.clone();
        async move {
            info!("Fetching stats for: {}", pkg);
            client.get_downloads(&pkg, range).await
        }
    });

    let results: Vec<_> = stream::iter(futures)
        .buffer_unordered(10)
        .collect()
        .await;

    // Collect successful results, log errors
    let mut all_stats = Vec::with_capacity(packages.len());
    for result in results {
        match result {
            Ok(stats) => all_stats.push(stats),
            Err(e) => eprintln!("Warning: Failed to fetch package - {}", e),
        }
    }

    if all_stats.is_empty() {
        return Err(crate::error::NpmStatsError::NoDataAvailable("all packages".to_string()));
    }

    let output = match format {
        OutputFormat::Table => output::format_table_comparison(&all_stats),
        OutputFormat::Json => output::format_json_comparison(&all_stats, pretty)?,
        OutputFormat::Csv => output::format_csv_comparison(&all_stats)?,
    };

    println!("{output}");
    Ok(())
}

async fn execute_top(
    n: usize,
    range: DateRange,
    format: OutputFormat,
    _no_color: bool,
    no_progress: bool,
    pretty: bool,
) -> Result<()> {
    info!("Fetching top {} packages", n);

    // Get top packages from npms.io
    let http_client = Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent(format!("npm-stats-cli/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .expect("Failed to create HTTP client");
    let npms_client = NpmsClient::new(http_client.clone());
    let top_packages = npms_client.get_top_packages(n).await?;

    if top_packages.is_empty() {
        println!("No packages found");
        return Ok(());
    }

    // Fetch download stats for each package in parallel (sharing the same HTTP client)
    let npm_client = NpmClient::with_client(http_client).with_progress(!no_progress);

    // Fetch packages in parallel with bounded concurrency (max 10 concurrent)
    let futures = top_packages.iter().take(n).map(|pkg_result| {
        let pkg_name = pkg_result.package.name.clone();
        let npm_client = npm_client.clone();
        async move {
            info!("Fetching stats for: {}", pkg_name);
            npm_client.get_downloads(&pkg_name, range).await
        }
    });

    let results: Vec<_> = stream::iter(futures)
        .buffer_unordered(10)
        .collect()
        .await;

    // Collect successful results, log errors
    let mut all_stats = Vec::with_capacity(n);
    for result in results {
        match result {
            Ok(stats) => all_stats.push(stats),
            Err(e) => eprintln!("Warning: Failed to fetch package - {}", e),
        }
    }

    if all_stats.is_empty() {
        println!("No download stats available");
        return Ok(());
    }

    // Sort by total downloads (descending)
    all_stats.sort_by(|a, b| b.total_downloads.cmp(&a.total_downloads));

    let output = match format {
        OutputFormat::Table => output::format_table_comparison(&all_stats),
        OutputFormat::Json => output::format_json_comparison(&all_stats, pretty)?,
        OutputFormat::Csv => output::format_csv_comparison(&all_stats)?,
    };

    println!("{output}");
    Ok(())
}

fn execute_config() {
    println!("npm-stats configuration:");
    println!("  Version: {}", env!("CARGO_PKG_VERSION"));
    println!("  npm API: https://api.npmjs.org");
    println!("  Max chunk size: 500 days");
    println!();
    println!("No authentication required for npm API.");
}

fn resolve_date_range(
    period: Period,
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
) -> Result<DateRange> {
    if let (Some(start), Some(end)) = (start, end) {
        DateRange::new(start, end).map_err(crate::error::NpmStatsError::InvalidDateRange)
    } else {
        Ok(period.to_date_range())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_resolve_date_range_custom() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();

        let range = resolve_date_range(Period::LastWeek, Some(start), Some(end)).unwrap();

        assert_eq!(range.start, start);
        assert_eq!(range.end, end);
    }

    #[test]
    fn test_resolve_date_range_preset() {
        let range = resolve_date_range(Period::LastWeek, None, None).unwrap();

        assert_eq!(range.days(), 7);
    }

    #[test]
    fn test_resolve_date_range_invalid() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        let result = resolve_date_range(Period::LastWeek, Some(start), Some(end));

        assert!(result.is_err());
    }

    #[test]
    fn test_resolve_date_range_month_preset() {
        let range = resolve_date_range(Period::LastMonth, None, None).unwrap();
        assert_eq!(range.days(), 30);
    }

    #[test]
    fn test_resolve_date_range_year_preset() {
        let range = resolve_date_range(Period::LastYear, None, None).unwrap();
        assert_eq!(range.days(), 365);
    }

    #[test]
    fn test_resolve_date_range_custom_same_day() {
        let day = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let range = resolve_date_range(Period::LastWeek, Some(day), Some(day)).unwrap();
        assert_eq!(range.start, day);
        assert_eq!(range.end, day);
        assert_eq!(range.days(), 0);
    }

    #[test]
    fn test_execute_config_runs() {
        // Just verify execute_config doesn't panic
        execute_config();
    }
}
