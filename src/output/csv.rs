//! CSV output formatter.

use crate::error::Result;
use crate::models::DownloadStats;
use csv::Writer;

/// Format download statistics as CSV with date and download columns.
pub fn format_csv(stats: &DownloadStats) -> Result<String> {
    let mut wtr = Writer::from_writer(vec![]);

    // Write header
    wtr.write_record(["date", "downloads"])?;

    // Write daily data
    for daily in &stats.daily_downloads {
        wtr.write_record(&[daily.date.to_string(), daily.downloads.to_string()])?;
    }

    let bytes = wtr.into_inner().map_err(std::io::Error::other)?;
    let data = String::from_utf8(bytes)
        .expect("CSV writer produced invalid UTF-8 - this is a bug in csv crate");
    Ok(data)
}

/// Format comparison statistics as CSV with summary columns.
pub fn format_csv_comparison(all_stats: &[DownloadStats]) -> Result<String> {
    let mut wtr = Writer::from_writer(vec![]);

    // Write header
    wtr.write_record(["package", "total_downloads", "daily_average", "days"])?;

    // Write summary for each package
    for stats in all_stats {
        let days = stats.daily_downloads.len() as u64;
        let daily_avg = if days > 0 {
            stats.total_downloads / days
        } else {
            0
        };

        wtr.write_record([
            &stats.package,
            &stats.total_downloads.to_string(),
            &daily_avg.to_string(),
            &days.to_string(),
        ])?;
    }

    let bytes = wtr.into_inner().map_err(std::io::Error::other)?;
    let data = String::from_utf8(bytes)
        .expect("CSV writer produced invalid UTF-8 - this is a bug in csv crate");
    Ok(data)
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
                end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
            },
            total_downloads: 3_000,
            daily_downloads: vec![
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                    downloads: 1_000,
                },
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
                    downloads: 2_000,
                },
            ],
            fetched_at: Utc::now(),
        }
    }

    #[test]
    fn test_format_csv_has_header() {
        let stats = mock_stats();
        let csv = format_csv(&stats).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines[0], "date,downloads");
    }

    #[test]
    fn test_format_csv_has_data() {
        let stats = mock_stats();
        let csv = format_csv(&stats).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 3); // header + 2 data rows
        assert!(lines[1].contains("2024-01-01"));
        assert!(lines[1].contains("1000"));
        assert!(lines[2].contains("2024-01-02"));
        assert!(lines[2].contains("2000"));
    }

    #[test]
    fn test_format_csv_comparison() {
        let stats1 = mock_stats();
        let mut stats2 = mock_stats();
        stats2.package = "vue".to_string();

        let csv = format_csv_comparison(&[stats1, stats2]).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines[0], "package,total_downloads,daily_average,days");
        assert!(lines[1].contains("react"));
        assert!(lines[2].contains("vue"));
    }

    #[test]
    fn test_format_csv_empty_downloads() {
        let mut stats = mock_stats();
        stats.daily_downloads.clear();
        stats.total_downloads = 0;

        let csv = format_csv(&stats).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 1); // Only header row
        assert_eq!(lines[0], "date,downloads");
    }

    #[test]
    fn test_format_csv_comparison_with_empty_data() {
        let stats1 = mock_stats();
        let mut stats2 = mock_stats();
        stats2.package = "empty-pkg".to_string();
        stats2.daily_downloads.clear();
        stats2.total_downloads = 0;

        let csv = format_csv_comparison(&[stats1, stats2]).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 3); // header + 2 packages
        assert!(lines[1].contains("react"));
        assert!(lines[2].contains("empty-pkg"));
        assert!(lines[2].contains(",0,0,0")); // total=0, avg=0, days=0
    }
}
