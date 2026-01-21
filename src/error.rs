//! Error types for npm-stats.
//!
//! Uses [`thiserror`] for ergonomic error definitions with automatic
//! `Display` and `Error` trait implementations.

use thiserror::Error;

/// A specialized Result type for npm-stats operations.
pub type Result<T> = std::result::Result<T, NpmStatsError>;

/// Errors that can occur when using npm-stats.
#[derive(Error, Debug)]
pub enum NpmStatsError {
    /// Network error, timeout, or connection failure when contacting npm API.
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// npm API returned 404. Package may be unpublished or misspelled.
    #[error("Package '{0}' not found")]
    PackageNotFound(String),

    /// npm API returned 429. Wait the specified seconds before retrying.
    #[error("Rate limited by npm, retry after {0} seconds")]
    RateLimited(u64),

    /// Start date is after end date, or dates are malformed.
    #[error("Invalid date range: {0}")]
    InvalidDateRange(String),

    /// npm API returned malformed JSON, possibly due to API changes.
    #[error("JSON parsing error: {0}")]
    JsonParse(#[from] serde_json::Error),

    /// File system error when writing CSV output.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Invalid configuration value provided.
    #[error("Configuration error: {0}")]
    Config(String),

    /// Error during CSV serialization.
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    /// Package exists but has no download data for the requested period.
    /// Common for newly published or very old date ranges.
    #[error("No download data available for package '{0}' in the requested date range")]
    NoDataAvailable(String),

    /// Invalid moving average configuration: window size out of range or exceeds data.
    #[error("Invalid moving average configuration: {0}")]
    InvalidMovingAverage(String),
}

impl NpmStatsError {
    /// Extract retry-after duration from HTTP response headers
    pub fn from_response(response: &reqwest::Response) -> Option<Self> {
        if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(60);
            return Some(Self::RateLimited(retry_after));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_package_not_found() {
        let err = NpmStatsError::PackageNotFound("test-pkg".to_string());
        assert_eq!(format!("{}", err), "Package 'test-pkg' not found");
    }

    #[test]
    fn test_error_display_rate_limited() {
        let err = NpmStatsError::RateLimited(120);
        assert_eq!(
            format!("{}", err),
            "Rate limited by npm, retry after 120 seconds"
        );
    }

    #[test]
    fn test_error_display_invalid_date_range() {
        let err = NpmStatsError::InvalidDateRange("start > end".to_string());
        assert_eq!(format!("{}", err), "Invalid date range: start > end");
    }

    #[test]
    fn test_error_display_config() {
        let err = NpmStatsError::Config("bad config".to_string());
        assert_eq!(format!("{}", err), "Configuration error: bad config");
    }

    #[test]
    fn test_error_display_no_data_available() {
        let err = NpmStatsError::NoDataAvailable("missing-pkg".to_string());
        assert_eq!(
            format!("{}", err),
            "No download data available for package 'missing-pkg' in the requested date range"
        );
    }
}
