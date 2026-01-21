//! Core data models for npm download statistics.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// Download statistics for a single npm package over a date range.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(missing_docs)] // Fields are self-descriptive
pub struct DownloadStats {
    /// e.g., "react", "@types/node"
    pub package: String,
    pub period: DateRange,
    pub total_downloads: u64,
    pub daily_downloads: Vec<DailyDownload>,
    /// When fetched from npm API.
    pub fetched_at: DateTime<Utc>,
    /// Moving average results (if calculated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moving_averages: Option<Vec<MovingAverageResult>>,
}

/// A single day's download count.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(missing_docs)] // Fields are self-descriptive
pub struct DailyDownload {
    pub date: NaiveDate,
    pub downloads: u64,
}

/// Moving average calculation result for one window size.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(missing_docs)] // Fields are self-descriptive
pub struct MovingAverageResult {
    pub window: usize,
    pub values: Vec<MovingAveragePoint>,
}

impl MovingAverageResult {
    /// Get latest MA value (most recent date).
    pub fn latest(&self) -> Option<f64> {
        self.values.last().map(|p| p.value)
    }

    /// Calculate trend: percent change between latest MA and the MA value
    /// `window` points earlier in the series.
    pub fn trend_percent(&self) -> Option<f64> {
        if self.values.len() < self.window {
            return None;
        }
        let latest = self.values.last()?.value;
        let n_ago = self.values[self.values.len() - self.window].value;
        if n_ago == 0.0 {
            return None;
        }
        Some(((latest - n_ago) / n_ago) * 100.0)
    }
}

/// Single MA data point (truncated first n-1 days).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(missing_docs)] // Fields are self-descriptive
pub struct MovingAveragePoint {
    pub date: NaiveDate,
    pub value: f64,
}

/// A date range for querying npm download statistics.
///
/// Both `start` and `end` are inclusive.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[allow(missing_docs)] // Fields are self-descriptive
pub struct DateRange {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl DateRange {
    /// Create a new date range. Errors if start > end.
    pub fn new(start: NaiveDate, end: NaiveDate) -> Result<Self, String> {
        if start > end {
            return Err("Start date must be before or equal to end date".to_string());
        }
        Ok(Self { start, end })
    }

    /// Last 7 days.
    pub fn last_week() -> Self {
        let end = Utc::now().date_naive();
        let start = end - chrono::Duration::days(7);
        Self { start, end }
    }

    /// Last 30 days.
    pub fn last_month() -> Self {
        let end = Utc::now().date_naive();
        let start = end - chrono::Duration::days(30);
        Self { start, end }
    }

    /// Last 365 days.
    pub fn last_year() -> Self {
        let end = Utc::now().date_naive();
        let start = end - chrono::Duration::days(365);
        Self { start, end }
    }

    /// Number of days in this range.
    pub fn days(&self) -> i64 {
        (self.end - self.start).num_days()
    }

    /// Format as `YYYY-MM-DD:YYYY-MM-DD` for npm API.
    pub fn to_api_format(&self) -> String {
        format!("{}:{}", self.start, self.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_range_validation() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();

        assert!(DateRange::new(start, end).is_ok());
        assert!(DateRange::new(end, start).is_err());
    }

    #[test]
    fn test_date_range_days() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        let range = DateRange { start, end };

        assert_eq!(range.days(), 30);
    }

    #[test]
    fn test_date_range_api_format() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        let range = DateRange { start, end };

        assert_eq!(range.to_api_format(), "2024-01-01:2024-01-31");
    }

    #[test]
    fn test_date_range_last_week() {
        let range = DateRange::last_week();
        assert_eq!(range.days(), 7);
        assert!(range.start < range.end);
    }

    #[test]
    fn test_date_range_last_month() {
        let range = DateRange::last_month();
        assert_eq!(range.days(), 30);
        assert!(range.start < range.end);
    }

    #[test]
    fn test_date_range_last_year() {
        let range = DateRange::last_year();
        assert_eq!(range.days(), 365);
        assert!(range.start < range.end);
    }

    #[test]
    fn test_date_range_same_day() {
        let day = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let range = DateRange::new(day, day).unwrap();
        assert_eq!(range.days(), 0);
    }
}
