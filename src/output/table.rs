//! Terminal table output formatter.

use super::format_number;
use crate::models::DownloadStats;
use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Cell, Table};

/// Format download statistics as a terminal table.
pub fn format_table(stats: &DownloadStats) -> String {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_header(vec!["Metric", "Value"]);

    // Package name
    table.add_row(vec!["Package", &stats.package]);

    // Period
    let period = format!("{} to {}", stats.period.start, stats.period.end);
    table.add_row(vec!["Period", &period]);

    // Total downloads with formatting
    let total = format_number(stats.total_downloads);
    table.add_row(vec!["Total Downloads", &total]);

    // Daily average
    let days = stats.daily_downloads.len() as u64;
    let daily_avg = if days > 0 {
        format_number(stats.total_downloads / days)
    } else {
        "N/A".to_string()
    };
    table.add_row(vec!["Daily Average", &daily_avg]);

    // Number of days with data
    table.add_row(vec!["Days", &days.to_string()]);

    // MA rows (if present)
    if let Some(ref mas) = stats.moving_averages {
        for ma_result in mas {
            if let Some(latest) = ma_result.latest() {
                let label = format!("{}-day MA", ma_result.window);
                table.add_row(vec![&label, &format_number(latest as u64)]);

                // Trend row
                if let Some(trend) = ma_result.trend_percent() {
                    let trend_label = format!("{}-day MA Trend", ma_result.window);
                    let arrow = if trend > 0.0 {
                        "↑"
                    } else if trend < 0.0 {
                        "↓"
                    } else {
                        "—"
                    };
                    let trend_str = format!("{} {:.1}%", arrow, trend.abs());
                    table.add_row(vec![&trend_label, &trend_str]);
                }
            }
        }
    }

    table.to_string()
}

/// Format comparison statistics as a terminal table.
pub fn format_table_comparison(all_stats: &[DownloadStats]) -> String {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS);

    // Dynamic header based on MA windows present
    let mut headers: Vec<String> = vec![
        "Package".to_string(),
        "Total Downloads".to_string(),
        "Daily Average".to_string(),
        "Days".to_string(),
    ];

    // Detect MA windows from first package
    if let Some(first) = all_stats.first() {
        if let Some(ref mas) = first.moving_averages {
            for ma in mas {
                headers.push(format!("{}-day MA", ma.window));
                headers.push(format!("{}-day Trend", ma.window));
            }
        }
    }

    table.set_header(headers);

    // Rows
    for stats in all_stats {
        let days = stats.daily_downloads.len() as u64;
        let daily_avg = if days > 0 {
            stats.total_downloads / days
        } else {
            0
        };

        let mut row = vec![
            Cell::new(&stats.package),
            Cell::new(format_number(stats.total_downloads)),
            Cell::new(format_number(daily_avg)),
            Cell::new(days),
        ];

        // Add MA cells
        if let Some(ref mas) = stats.moving_averages {
            for ma in mas {
                if let Some(latest) = ma.latest() {
                    row.push(Cell::new(format_number(latest as u64)));
                } else {
                    row.push(Cell::new("—"));
                }

                if let Some(trend) = ma.trend_percent() {
                    let arrow = if trend > 0.0 {
                        "↑"
                    } else if trend < 0.0 {
                        "↓"
                    } else {
                        "—"
                    };
                    row.push(Cell::new(format!("{}{:.1}%", arrow, trend.abs())));
                } else {
                    row.push(Cell::new("—"));
                }
            }
        }

        table.add_row(row);
    }

    table.to_string()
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
                end: NaiveDate::from_ymd_opt(2024, 1, 7).unwrap(),
            },
            total_downloads: 14_000_000,
            daily_downloads: vec![
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                    downloads: 2_000_000,
                },
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
                    downloads: 2_000_000,
                },
            ],
            fetched_at: Utc::now(),
            moving_averages: None,
        }
    }

    #[test]
    fn test_format_table_contains_package_name() {
        let stats = mock_stats();
        let output = format_table(&stats);

        assert!(output.contains("react"));
    }

    #[test]
    fn test_format_table_contains_total() {
        let stats = mock_stats();
        let output = format_table(&stats);

        assert!(output.contains("14,000,000"));
    }

    #[test]
    fn test_format_table_comparison() {
        let stats1 = mock_stats();
        let mut stats2 = mock_stats();
        stats2.package = "vue".to_string();
        stats2.total_downloads = 5_000_000;

        let output = format_table_comparison(&[stats1, stats2]);

        assert!(output.contains("react"));
        assert!(output.contains("vue"));
        assert!(output.contains("14,000,000"));
        assert!(output.contains("5,000,000"));
    }

    fn mock_stats_with_ma() -> DownloadStats {
        let mut stats = mock_stats();
        // Add 7-day MA with trend data (need >= window values for trend)
        stats.moving_averages = Some(vec![MovingAverageResult {
            window: 7,
            values: (0..10)
                .map(|i| MovingAveragePoint {
                    date: NaiveDate::from_ymd_opt(2024, 1, 7 + i).unwrap(),
                    value: 1_000_000.0 + (i as f64 * 10_000.0), // Increasing trend
                })
                .collect(),
        }]);
        stats
    }

    #[test]
    fn test_format_table_with_ma_rows() {
        let stats = mock_stats_with_ma();
        let output = format_table(&stats);

        // Should contain MA label and value
        assert!(output.contains("7-day MA"));
        assert!(output.contains("1,090,000")); // Latest MA value
    }

    #[test]
    fn test_format_table_with_ma_trend() {
        let stats = mock_stats_with_ma();
        let output = format_table(&stats);

        // Should contain trend row with arrow
        assert!(output.contains("7-day MA Trend"));
        assert!(output.contains("↑")); // Increasing trend
    }

    #[test]
    fn test_format_table_comparison_with_ma_columns() {
        let stats = mock_stats_with_ma();
        let output = format_table_comparison(&[stats]);

        // Header should include MA columns
        assert!(output.contains("7-day MA"));
        assert!(output.contains("7-day Trend"));
    }
}
