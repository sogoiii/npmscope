//! CSV output formatter.

use crate::error::Result;
use crate::models::DownloadStats;
use csv::Writer;

/// Format download statistics as CSV with date and download columns.
pub fn format_csv(stats: &DownloadStats) -> Result<String> {
    let mut wtr = Writer::from_writer(vec![]);

    // Build header dynamically
    let mut headers = vec!["date".to_string(), "downloads".to_string()];
    if let Some(ref mas) = stats.moving_averages {
        for ma in mas {
            headers.push(format!("ma_{}", ma.window));
        }
    }
    wtr.write_record(&headers)?;

    // Write daily data
    for daily in &stats.daily_downloads {
        let mut record = vec![daily.date.to_string(), daily.downloads.to_string()];

        // MA values (empty if truncated)
        if let Some(ref mas) = stats.moving_averages {
            for ma in mas {
                let ma_value = ma
                    .values
                    .iter()
                    .find(|p| p.date == daily.date)
                    .map(|p| p.value.to_string())
                    .unwrap_or_default(); // Empty string for truncated days
                record.push(ma_value);
            }
        }

        wtr.write_record(&record)?;
    }

    let bytes = wtr.into_inner().map_err(std::io::Error::other)?;
    let data = String::from_utf8(bytes)
        .expect("CSV writer produced invalid UTF-8 - this is a bug in csv crate");
    Ok(data)
}

/// Format comparison statistics as CSV with summary columns.
pub fn format_csv_comparison(all_stats: &[DownloadStats]) -> Result<String> {
    let mut wtr = Writer::from_writer(vec![]);

    // Build header dynamically
    let mut headers = vec![
        "package".to_string(),
        "total_downloads".to_string(),
        "daily_average".to_string(),
        "days".to_string(),
    ];
    if let Some(first) = all_stats.first() {
        if let Some(ref mas) = first.moving_averages {
            for ma in mas {
                headers.push(format!("ma_{}_latest", ma.window));
                headers.push(format!("ma_{}_trend", ma.window));
            }
        }
    }
    wtr.write_record(&headers)?;

    // Write summary for each package
    for stats in all_stats {
        let days = stats.daily_downloads.len() as u64;
        let daily_avg = if days > 0 {
            stats.total_downloads / days
        } else {
            0
        };

        let mut record = vec![
            stats.package.clone(),
            stats.total_downloads.to_string(),
            daily_avg.to_string(),
            days.to_string(),
        ];

        // Add MA cells
        if let Some(ref mas) = stats.moving_averages {
            for ma in mas {
                record.push(ma.latest().unwrap_or(0.0).to_string());
                record.push(ma.trend_percent().unwrap_or(0.0).to_string());
            }
        }

        wtr.write_record(&record)?;
    }

    let bytes = wtr.into_inner().map_err(std::io::Error::other)?;
    let data = String::from_utf8(bytes)
        .expect("CSV writer produced invalid UTF-8 - this is a bug in csv crate");
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DailyDownload, DateRange, MovingAveragePoint, MovingAverageResult};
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
            moving_averages: None,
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

    fn mock_stats_with_ma() -> DownloadStats {
        let mut stats = DownloadStats {
            package: "test-pkg".to_string(),
            period: DateRange {
                start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                end: NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(),
            },
            total_downloads: 5_000,
            daily_downloads: vec![
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                    downloads: 1_000,
                },
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
                    downloads: 1_000,
                },
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(),
                    downloads: 1_000,
                },
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 4).unwrap(),
                    downloads: 1_000,
                },
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(),
                    downloads: 1_000,
                },
            ],
            fetched_at: Utc::now(),
            moving_averages: None,
        };
        // 2-day MA: first day truncated, values for days 2-5
        stats.moving_averages = Some(vec![MovingAverageResult {
            window: 2,
            values: vec![
                MovingAveragePoint {
                    date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
                    value: 1000.0,
                },
                MovingAveragePoint {
                    date: NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(),
                    value: 1000.0,
                },
                MovingAveragePoint {
                    date: NaiveDate::from_ymd_opt(2024, 1, 4).unwrap(),
                    value: 1000.0,
                },
                MovingAveragePoint {
                    date: NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(),
                    value: 1000.0,
                },
            ],
        }]);
        stats
    }

    #[test]
    fn test_format_csv_with_ma_header() {
        let stats = mock_stats_with_ma();
        let csv = format_csv(&stats).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines[0], "date,downloads,ma_2");
    }

    #[test]
    fn test_format_csv_with_ma_truncated_days_empty() {
        let stats = mock_stats_with_ma();
        let csv = format_csv(&stats).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        // Day 1 should have empty MA (truncated)
        assert!(lines[1].ends_with(','), "First day should have empty MA");
        // Day 2 should have MA value
        assert!(lines[2].contains("1000"));
    }

    #[test]
    fn test_format_csv_comparison_with_ma_columns() {
        let stats = mock_stats_with_ma();
        let csv = format_csv_comparison(&[stats]).unwrap();

        let lines: Vec<&str> = csv.lines().collect();
        // Header should include MA columns
        assert!(lines[0].contains("ma_2_latest"));
        assert!(lines[0].contains("ma_2_trend"));
    }
}
