use crate::models::DownloadStats;
use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Cell, Table};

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

    table.to_string()
}

pub fn format_table_comparison(all_stats: &[DownloadStats]) -> String {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_header(vec!["Package", "Total Downloads", "Daily Average", "Days"]);

    for stats in all_stats {
        let days = stats.daily_downloads.len() as u64;
        let daily_avg = if days > 0 {
            stats.total_downloads / days
        } else {
            0
        };

        table.add_row(vec![
            Cell::new(&stats.package),
            Cell::new(format_number(stats.total_downloads)),
            Cell::new(format_number(daily_avg)),
            Cell::new(days),
        ]);
    }

    table.to_string()
}

fn format_number(n: u64) -> String {
    n.to_string()
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(std::str::from_utf8)
        .collect::<Result<Vec<&str>, _>>()
        .expect("u64 string conversion produced invalid UTF-8 - this should never happen")
        .join(",")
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
        }
    }

    #[test]
    fn test_format_number() {
        assert_eq!(format_number(1000), "1,000");
        assert_eq!(format_number(1000000), "1,000,000");
        assert_eq!(format_number(14000000), "14,000,000");
        assert_eq!(format_number(999), "999");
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
}
