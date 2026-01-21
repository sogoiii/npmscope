//! ASCII chart output formatter.

use super::format_number;
use crate::models::DownloadStats;
use rasciigraph::{plot, Config};
use std::fmt::Write;

const CHART_HEIGHT: usize = 15;
const MAX_CHART_WIDTH: usize = 80;

/// Format download statistics as an ASCII line chart.
pub fn format_chart(stats: &DownloadStats) -> String {
    if stats.daily_downloads.is_empty() {
        return "No data available for chart".to_string();
    }

    let mut output = String::new();

    // If MA present, show MA chart(s) instead of raw
    if let Some(ref mas) = stats.moving_averages {
        for ma_result in mas {
            let ma_values: Vec<f64> = ma_result.values.iter().map(|p| p.value).collect();

            if ma_values.is_empty() {
                let _ = writeln!(
                    output,
                    "\n{}-day Moving Average: No data (window too large)",
                    ma_result.window
                );
                continue;
            }

            let _ = writeln!(
                output,
                "\n{}-day Moving Average for '{}' ({} to {})",
                ma_result.window, stats.package, stats.period.start, stats.period.end
            );

            // Downsample if needed
            let original_len = ma_values.len();
            let (chart_data, bucket_info) = if ma_values.len() > MAX_CHART_WIDTH {
                let (downsampled, bucket_size) = downsample(&ma_values, MAX_CHART_WIDTH);
                (downsampled, Some(bucket_size))
            } else {
                (ma_values.clone(), None)
            };

            // Show aggregation info if downsampled
            if let Some(bucket_size) = bucket_info {
                let _ = writeln!(
                    output,
                    "({} days aggregated into {} buckets, ~{} days/bucket)",
                    original_len,
                    chart_data.len(),
                    bucket_size
                );
            }
            output.push('\n');

            // Generate chart
            let first_date = ma_result.values.first().map(|p| p.date).unwrap();
            let last_date = ma_result.values.last().map(|p| p.date).unwrap();

            let chart = plot(
                chart_data,
                Config::default()
                    .with_height(CHART_HEIGHT as u32)
                    .with_caption(format!(
                        "{} to {}",
                        first_date.format("%m/%d"),
                        last_date.format("%m/%d")
                    )),
            );

            output.push_str(&chart);

            // MA stats
            if let Some(latest) = ma_result.latest() {
                let _ = write!(output, "\n\nLatest MA: {}", format_number(latest as u64));
                if let Some(trend) = ma_result.trend_percent() {
                    let arrow = if trend > 0.0 {
                        "↑"
                    } else if trend < 0.0 {
                        "↓"
                    } else {
                        "—"
                    };
                    let _ = writeln!(output, " | Trend: {}{:.1}%", arrow, trend.abs());
                } else {
                    output.push('\n');
                }
            }

            output.push('\n');
        }
        return output;
    }

    // Original raw downloads chart (when no MA)
    // Convert downloads to f64
    let downloads: Vec<f64> = stats
        .daily_downloads
        .iter()
        .map(|d| d.downloads as f64)
        .collect();

    // Trim trailing incomplete data (zeros or very low values at the end)
    let downloads = trim_trailing_incomplete(&downloads);

    if downloads.is_empty() {
        return "No data available for chart".to_string();
    }

    // Downsample if too many data points
    let original_len = downloads.len();
    let (chart_data, bucket_info) = if downloads.len() > MAX_CHART_WIDTH {
        let (downsampled, bucket_size) = downsample(&downloads, MAX_CHART_WIDTH);
        (downsampled, Some(bucket_size))
    } else {
        // Use the downloads directly when no downsampling needed
        (downloads, None)
    };

    let max_download = stats
        .daily_downloads
        .iter()
        .map(|d| d.downloads)
        .max()
        .unwrap_or(0);

    let _ = writeln!(
        output,
        "\nDownloads for '{}' ({} to {})",
        stats.package, stats.period.start, stats.period.end
    );

    // Show aggregation info if downsampled
    if let Some(bucket_size) = bucket_info {
        let _ = writeln!(
            output,
            "({} days aggregated into {} buckets, ~{} days/bucket)",
            original_len,
            chart_data.len(),
            bucket_size
        );
    }
    output.push('\n');

    // Generate ASCII line chart using rasciigraph
    let chart = plot(
        chart_data,
        Config::default()
            .with_height(CHART_HEIGHT as u32)
            .with_caption(format!(
                "{} to {}",
                stats.period.start.format("%m/%d"),
                stats.period.end.format("%m/%d")
            )),
    );

    output.push_str(&chart);
    let _ = writeln!(
        output,
        "\n\nTotal: {} | Daily Avg: {} | Peak: {}",
        format_number(stats.total_downloads),
        format_number(stats.total_downloads / stats.daily_downloads.len().max(1) as u64),
        format_number(max_download)
    );

    output
}

/// Trim trailing incomplete data (zeros or very low values)
/// npm API often returns incomplete data for the most recent day
fn trim_trailing_incomplete(data: &[f64]) -> Vec<f64> {
    if data.len() < 3 {
        return data.to_vec();
    }

    // Calculate median of non-trailing data (exclude last 3 points for calculation)
    let calc_slice = &data[..data.len().saturating_sub(3)];
    if calc_slice.is_empty() {
        return data.to_vec();
    }

    // Use select_nth_unstable for O(n) median finding instead of O(n log n) sort
    let mut working: Vec<f64> = calc_slice.to_vec();
    let median_idx = working.len() / 2;
    working.select_nth_unstable_by(median_idx, |a, b| {
        a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
    });
    let median = working[median_idx];

    // Threshold: values below 10% of median are considered incomplete
    let threshold = median * 0.1;

    // Find where to trim from the end
    let mut trim_from = data.len();
    for i in (0..data.len()).rev() {
        if data[i] > threshold {
            trim_from = i + 1;
            break;
        }
    }

    data[..trim_from].to_vec()
}

/// Downsample data by averaging into buckets
/// Returns (`downsampled_data`, `bucket_size`)
fn downsample(data: &[f64], max_points: usize) -> (Vec<f64>, usize) {
    let len = data.len();
    if len <= max_points {
        return (data.to_vec(), 1);
    }

    // Calculate bucket size (ceiling division to ensure we don't exceed max_points)
    let bucket_size = len.div_ceil(max_points);

    let mut result = Vec::with_capacity(max_points);

    for chunk in data.chunks(bucket_size) {
        let sum: f64 = chunk.iter().sum();
        let avg = sum / chunk.len() as f64;
        result.push(avg);
    }

    (result, bucket_size)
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
                    downloads: 2_100_000,
                },
                DailyDownload {
                    date: NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(),
                    downloads: 2_200_000,
                },
            ],
            fetched_at: Utc::now(),
            moving_averages: None,
        }
    }

    #[test]
    fn test_format_chart_contains_package_name() {
        let stats = mock_stats();
        let output = format_chart(&stats);

        assert!(output.contains("react"));
    }

    #[test]
    fn test_format_chart_contains_total() {
        let stats = mock_stats();
        let output = format_chart(&stats);

        assert!(output.contains("14,000,000"));
    }

    #[test]
    fn test_format_chart_empty_data() {
        let mut stats = mock_stats();
        stats.daily_downloads.clear();

        let output = format_chart(&stats);
        assert!(output.contains("No data available"));
    }

    #[test]
    fn test_chart_output_visual() {
        let stats = mock_stats();
        let output = format_chart(&stats);
        println!("{}", output);
        // Just verify it doesn't panic and produces output
        assert!(!output.is_empty());
    }

    #[test]
    fn test_downsample_no_change_when_under_limit() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let (result, bucket_size) = downsample(&data, 10);

        assert_eq!(result, data);
        assert_eq!(bucket_size, 1);
    }

    #[test]
    fn test_downsample_reduces_to_max_points() {
        let data: Vec<f64> = (1..=100).map(|x| x as f64).collect();
        let (result, bucket_size) = downsample(&data, 10);

        assert!(result.len() <= 10);
        assert_eq!(bucket_size, 10);
    }

    #[test]
    fn test_downsample_averages_correctly() {
        // 10 points, downsample to 5 -> buckets of 2
        let data = vec![1.0, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0, 17.0, 19.0];
        let (result, bucket_size) = downsample(&data, 5);

        assert_eq!(bucket_size, 2);
        assert_eq!(result.len(), 5);
        // Averages: (1+3)/2=2, (5+7)/2=6, (9+11)/2=10, (13+15)/2=14, (17+19)/2=18
        assert_eq!(result, vec![2.0, 6.0, 10.0, 14.0, 18.0]);
    }

    #[test]
    fn test_downsample_365_days_to_weekly() {
        // Simulate 365 days of data
        let data: Vec<f64> = (1..=365).map(|x| x as f64 * 1000.0).collect();
        let (result, bucket_size) = downsample(&data, 60);

        // Should produce ~52-60 buckets with ~6-7 days each
        assert!(result.len() <= 60);
        assert!(bucket_size >= 6); // ~weekly buckets
    }

    #[test]
    fn test_trim_trailing_incomplete_removes_zeros() {
        let data = vec![100.0, 110.0, 105.0, 95.0, 100.0, 0.0, 0.0];
        let result = trim_trailing_incomplete(&data);
        assert_eq!(result.len(), 5);
        assert_eq!(result.last(), Some(&100.0));
    }

    #[test]
    fn test_trim_trailing_incomplete_removes_low_values() {
        // Median ~100, threshold 10% = 10
        let data = vec![100.0, 110.0, 105.0, 95.0, 100.0, 5.0];
        let result = trim_trailing_incomplete(&data);
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_trim_trailing_incomplete_keeps_normal_data() {
        let data = vec![100.0, 110.0, 105.0, 95.0, 100.0];
        let result = trim_trailing_incomplete(&data);
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_trim_trailing_incomplete_short_data() {
        let data = vec![100.0, 0.0];
        let result = trim_trailing_incomplete(&data);
        // Returns unchanged for data < 3 points
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_format_chart_handles_division_edge_case() {
        // Regression test for division by zero protection
        // Even though empty data returns early, defensive .max(1) protects against edge cases
        let stats = DownloadStats {
            package: "test-pkg".to_string(),
            period: DateRange {
                start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                end: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            },
            total_downloads: 1000,
            daily_downloads: vec![DailyDownload {
                date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                downloads: 1000,
            }],
            fetched_at: Utc::now(),
            moving_averages: None,
        };

        let output = format_chart(&stats);
        // Should calculate average correctly with single data point
        assert!(output.contains("1,000"));
        assert!(!output.is_empty());
    }

    fn mock_stats_with_ma() -> DownloadStats {
        let mut stats = mock_stats();
        // Add 7-day MA with enough data for trend calculation
        stats.moving_averages = Some(vec![MovingAverageResult {
            window: 7,
            values: (0..14)
                .map(|i| MovingAveragePoint {
                    date: NaiveDate::from_ymd_opt(2024, 1, 7 + i).unwrap(),
                    value: 2_000_000.0 + (i as f64 * 50_000.0), // Increasing trend
                })
                .collect(),
        }]);
        stats
    }

    #[test]
    fn test_format_chart_with_ma_shows_ma_title() {
        let stats = mock_stats_with_ma();
        let output = format_chart(&stats);

        assert!(output.contains("7-day Moving Average"));
        assert!(output.contains("react")); // Package name
    }

    #[test]
    fn test_format_chart_with_ma_shows_latest_value() {
        let stats = mock_stats_with_ma();
        let output = format_chart(&stats);

        assert!(output.contains("Latest MA:"));
    }

    #[test]
    fn test_format_chart_with_ma_shows_trend() {
        let stats = mock_stats_with_ma();
        let output = format_chart(&stats);

        // Should show trend with arrow
        assert!(output.contains("Trend:"));
        assert!(output.contains("↑")); // Increasing
    }

    #[test]
    fn test_format_chart_with_ma_empty_values() {
        let mut stats = mock_stats();
        stats.moving_averages = Some(vec![MovingAverageResult {
            window: 30,
            values: vec![], // Empty (window too large)
        }]);

        let output = format_chart(&stats);
        assert!(output.contains("No data (window too large)"));
    }

    #[test]
    fn test_format_chart_with_multiple_ma_windows() {
        let mut stats = mock_stats();
        stats.moving_averages = Some(vec![
            MovingAverageResult {
                window: 7,
                values: (0..10)
                    .map(|i| MovingAveragePoint {
                        date: NaiveDate::from_ymd_opt(2024, 1, 7 + i).unwrap(),
                        value: 1_000_000.0,
                    })
                    .collect(),
            },
            MovingAverageResult {
                window: 14,
                values: (0..10)
                    .map(|i| MovingAveragePoint {
                        date: NaiveDate::from_ymd_opt(2024, 1, 14 + i).unwrap(),
                        value: 1_500_000.0,
                    })
                    .collect(),
            },
        ]);

        let output = format_chart(&stats);
        assert!(output.contains("7-day Moving Average"));
        assert!(output.contains("14-day Moving Average"));
    }
}
