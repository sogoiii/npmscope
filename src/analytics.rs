//! Moving average calculations for download statistics.

use crate::error::NpmStatsError;
use crate::models::{DailyDownload, MovingAveragePoint, MovingAverageResult};

/// Maximum window size for moving averages - no reasonable MA exceeds a year.
const MAX_WINDOW_DAYS: usize = 365;

/// Calculate Simple Moving Average for multiple window sizes.
pub fn calculate_moving_averages(
    daily_data: &[DailyDownload],
    windows: &[usize],
) -> Result<Vec<MovingAverageResult>, NpmStatsError> {
    windows
        .iter()
        .map(|&window| calculate_sma(daily_data, window))
        .collect()
}

/// Calculate SMA for single window size.
fn calculate_sma(
    daily_data: &[DailyDownload],
    window: usize,
) -> Result<MovingAverageResult, NpmStatsError> {
    // Validation
    validate_window(window, daily_data.len())?;

    let mut values = Vec::new();

    // Truncate first (window-1) days
    for i in (window - 1)..daily_data.len() {
        let start_idx = i + 1 - window; // Safe: i >= window-1, so i+1 >= window
        let slice = &daily_data[start_idx..=i];
        let sum: u64 = slice.iter().map(|d| d.downloads).sum();
        let avg = sum as f64 / window as f64;

        values.push(MovingAveragePoint {
            date: daily_data[i].date,
            value: avg.round(), // Round to integer for consistency
        });
    }

    Ok(MovingAverageResult { window, values })
}

fn validate_window(window: usize, data_len: usize) -> Result<(), NpmStatsError> {
    if window < 2 {
        return Err(NpmStatsError::InvalidMovingAverage(
            "Window must be at least 2 days".to_string(),
        ));
    }
    if window > MAX_WINDOW_DAYS {
        return Err(NpmStatsError::InvalidMovingAverage(format!(
            "Window must be ≤{} days, got {}",
            MAX_WINDOW_DAYS, window
        )));
    }
    if window > data_len {
        return Err(NpmStatsError::InvalidMovingAverage(format!(
            "Window {} exceeds data range ({} days)",
            window, data_len
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn mock_daily_downloads(days: usize, value: u64) -> Vec<DailyDownload> {
        let start_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        (0..days)
            .map(|i| DailyDownload {
                date: start_date + chrono::Duration::days(i as i64),
                downloads: value,
            })
            .collect()
    }

    #[test]
    fn test_sma_basic_calculation() {
        // 10 days of 1000 downloads each → 7-day MA should be 1000
        let data = mock_daily_downloads(10, 1000);
        let result = calculate_sma(&data, 7).unwrap();

        assert_eq!(result.window, 7);
        assert_eq!(result.values.len(), 4); // First 6 days truncated
        assert_eq!(result.values[0].value, 1000.0);
    }

    #[test]
    fn test_sma_window_too_small() {
        let data = mock_daily_downloads(10, 1000);
        let result = calculate_sma(&data, 1);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("at least 2 days"));
    }

    #[test]
    fn test_sma_window_too_large() {
        let data = mock_daily_downloads(10, 1000);
        let result = calculate_sma(&data, 366);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("≤365"));
    }

    #[test]
    fn test_sma_window_exceeds_data() {
        let data = mock_daily_downloads(5, 1000);
        let result = calculate_sma(&data, 10);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("exceeds data"));
    }

    #[test]
    fn test_multiple_windows() {
        let data = mock_daily_downloads(100, 1000);
        let result = calculate_moving_averages(&data, &[7, 30]).unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].window, 7);
        assert_eq!(result[1].window, 30);
    }

    #[test]
    fn test_trend_calculation_increasing() {
        let mut data = Vec::new();
        for i in 0..20 {
            data.push(DailyDownload {
                date: NaiveDate::from_ymd_opt(2024, 1, 1 + i).unwrap(),
                downloads: 1000 + (i as u64 * 100), // Increasing
            });
        }

        let result = calculate_sma(&data, 7).unwrap();
        let trend = result.trend_percent();

        assert!(trend.is_some());
        assert!(trend.unwrap() > 0.0); // Should be positive
    }

    #[test]
    fn test_trend_calculation_decreasing() {
        let mut data = Vec::new();
        for i in 0..20 {
            data.push(DailyDownload {
                date: NaiveDate::from_ymd_opt(2024, 1, 1 + i).unwrap(),
                downloads: 2000 - (i as u64 * 50), // Decreasing
            });
        }

        let result = calculate_sma(&data, 7).unwrap();
        let trend = result.trend_percent();

        assert!(trend.is_some());
        assert!(trend.unwrap() < 0.0); // Should be negative
    }
}
