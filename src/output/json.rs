//! JSON output formatter.

use crate::error::Result;
use crate::models::DownloadStats;
use serde::Serialize;

/// Summary stats for comparison output (matches table columns).
#[derive(Serialize)]
struct ComparisonSummary<'a> {
    package: &'a str,
    total_downloads: u64,
    daily_average: u64,
    days: usize,
}

impl<'a> From<&'a DownloadStats> for ComparisonSummary<'a> {
    fn from(stats: &'a DownloadStats) -> Self {
        let days = stats.daily_downloads.len();
        let daily_average = if days > 0 {
            stats.total_downloads / days as u64
        } else {
            0
        };
        ComparisonSummary {
            package: &stats.package,
            total_downloads: stats.total_downloads,
            daily_average,
            days,
        }
    }
}

/// Format download statistics as JSON.
pub fn format_json(stats: &DownloadStats, pretty: bool) -> Result<String> {
    if pretty {
        Ok(serde_json::to_string_pretty(stats)?)
    } else {
        Ok(serde_json::to_string(stats)?)
    }
}

/// Format comparison statistics as JSON array of summaries.
pub fn format_json_comparison(all_stats: &[DownloadStats], pretty: bool) -> Result<String> {
    let summaries: Vec<ComparisonSummary> = all_stats.iter().map(ComparisonSummary::from).collect();
    if pretty {
        Ok(serde_json::to_string_pretty(&summaries)?)
    } else {
        Ok(serde_json::to_string(&summaries)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DailyDownload, DateRange};
    use chrono::{NaiveDate, Utc};

    fn mock_stats() -> DownloadStats {
        DownloadStats {
            package: "react".to_string(),
            period: DateRange {
                start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                end: NaiveDate::from_ymd_opt(2024, 1, 7).unwrap(),
            },
            total_downloads: 14_000_000,
            daily_downloads: vec![DailyDownload {
                date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                downloads: 2_000_000,
            }],
            fetched_at: Utc::now(),
            moving_averages: None,
        }
    }

    #[test]
    fn test_format_json_valid() {
        let stats = mock_stats();
        let json = format_json(&stats, false).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["package"], "react");
        assert_eq!(parsed["total_downloads"], 14_000_000);
    }

    #[test]
    fn test_format_json_pretty() {
        let stats = mock_stats();
        let json = format_json(&stats, true).unwrap();

        assert!(json.contains('\n')); // Pretty print has newlines
        assert!(json.contains("  ")); // Pretty print has indentation
    }

    #[test]
    fn test_format_json_comparison() {
        let stats1 = mock_stats();
        let mut stats2 = mock_stats();
        stats2.package = "vue".to_string();

        let json = format_json_comparison(&[stats1, stats2], false).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert!(parsed.is_array());
        let arr = parsed.as_array().unwrap();
        assert_eq!(arr.len(), 2);

        // Verify summary fields exist and daily_downloads is NOT included
        assert_eq!(arr[0]["package"], "react");
        assert_eq!(arr[0]["total_downloads"], 14_000_000);
        assert_eq!(arr[0]["daily_average"], 14_000_000); // 14M / 1 day
        assert_eq!(arr[0]["days"], 1);
        assert!(arr[0].get("daily_downloads").is_none());
    }
}
