use thiserror::Error;

pub type Result<T> = std::result::Result<T, NpmStatsError>;

#[derive(Error, Debug)]
pub enum NpmStatsError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Package '{0}' not found")]
    PackageNotFound(String),

    #[error("Rate limited by npm, retry after {0} seconds")]
    RateLimited(u64),

    #[error("Invalid date range: {0}")]
    InvalidDateRange(String),

    #[error("JSON parsing error: {0}")]
    JsonParse(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    #[error("No download data available for package '{0}' in the requested date range")]
    NoDataAvailable(String),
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
