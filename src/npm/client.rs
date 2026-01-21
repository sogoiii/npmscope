//! HTTP client for the npm registry downloads API.

use crate::error::{NpmStatsError, Result};
use crate::models::{DateRange, DailyDownload, DownloadStats};
use crate::npm::types::NpmRangeResponse;
use chrono::{NaiveDate, Utc};
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use tracing::debug;

/// Base URL for the npm registry downloads API.
const NPM_API_BASE: &str = "https://api.npmjs.org";

/// Maximum days per API request to avoid npm's silent truncation.
///
/// The npm API silently truncates responses for date ranges exceeding ~549 days
/// (approximately 18 months). We use 500 days as a safe buffer to avoid edge
/// cases with leap years and timezone boundaries.
const MAX_CHUNK_DAYS: i64 = 500;

/// HTTP client for the npm registry downloads API.
///
/// Handles automatic chunking for large date ranges, URL encoding for scoped
/// packages, and progress reporting for multi-chunk requests.
///
/// # Example
///
/// ```no_run
/// use npm_stats::{NpmClient, DateRange};
///
/// # async fn example() -> npm_stats::Result<()> {
/// let client = NpmClient::new().with_progress(false);
/// let stats = client.get_downloads("react", DateRange::last_week()).await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct NpmClient {
    client: Client,
    base_url: String,
    show_progress: bool,
}

impl NpmClient {
    /// Create a new client with default settings.
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .user_agent(format!("npm-stats-cli/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: NPM_API_BASE.to_string(),
            show_progress: true,
        }
    }

    /// Create a client using an existing reqwest Client.
    pub fn with_client(client: Client) -> Self {
        Self {
            client,
            base_url: NPM_API_BASE.to_string(),
            show_progress: true,
        }
    }

    /// Override the base URL (useful for testing).
    pub fn with_base_url(mut self, url: String) -> Self {
        self.base_url = url;
        self
    }

    /// Enable or disable progress bar display.
    pub fn with_progress(mut self, show: bool) -> Self {
        self.show_progress = show;
        self
    }

    /// Get download statistics for a package.
    pub async fn get_downloads(
        &self,
        package: &str,
        range: DateRange,
    ) -> Result<DownloadStats> {
        let chunks = chunk_date_range(range.start, range.end);

        if chunks.len() > 1 {
            debug!("Splitting request into {} chunks", chunks.len());
            self.get_downloads_chunked(package, chunks).await
        } else {
            self.get_downloads_single(package, range).await
        }
    }

    async fn get_downloads_single(
        &self,
        package: &str,
        range: DateRange,
    ) -> Result<DownloadStats> {
        let encoded_package = encode_package_name(package);
        let url = format!(
            "{}/downloads/range/{}/{}",
            self.base_url,
            range.to_api_format(),
            encoded_package
        );

        debug!("Fetching: {}", url);

        let response = self.client.get(&url).send().await?;

        // Check for rate limiting
        if let Some(err) = NpmStatsError::from_response(&response) {
            return Err(err);
        }

        // Check for 404
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(NpmStatsError::PackageNotFound(package.to_string()));
        }

        // Ensure success
        if !response.status().is_success() {
            return Err(NpmStatsError::Http(
                response.error_for_status().unwrap_err()
            ));
        }

        let npm_response: NpmRangeResponse = response.json().await?;

        Ok(convert_npm_response(npm_response, range))
    }

    async fn get_downloads_chunked(
        &self,
        package: &str,
        chunks: Vec<DateRange>,
    ) -> Result<DownloadStats> {
        let pb = if self.show_progress {
            let pb = ProgressBar::new(chunks.len() as u64);
            pb.set_style(
                ProgressStyle::default_bar()
                    .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} Fetching chunks...")
                    .expect("Progress bar template is invalid - this is a bug in the template string")
                    .progress_chars("#>-"),
            );
            Some(pb)
        } else {
            None
        };

        let mut all_daily_downloads = Vec::with_capacity(chunks.len() * 365);
        let mut total = 0u64;

        for chunk in chunks {
            let stats = self.get_downloads_single(package, chunk).await?;
            total += stats.total_downloads;
            all_daily_downloads.extend(stats.daily_downloads);

            if let Some(ref pb) = pb {
                pb.inc(1);
            }
        }

        if let Some(pb) = pb {
            pb.finish_with_message("Done");
        }

        // Check if we got any data at all
        if all_daily_downloads.is_empty() {
            return Err(NpmStatsError::NoDataAvailable(package.to_string()));
        }

        // Reconstruct full date range
        // Safety: all_daily_downloads is guaranteed non-empty due to check above
        let overall_range = DateRange {
            start: all_daily_downloads.first().unwrap().date,
            end: all_daily_downloads.last().unwrap().date,
        };

        Ok(DownloadStats {
            package: package.to_string(),
            period: overall_range,
            total_downloads: total,
            daily_downloads: all_daily_downloads,
            fetched_at: Utc::now(),
            moving_averages: None,
        })
    }
}

impl Default for NpmClient {
    fn default() -> Self {
        Self::new()
    }
}

/// Encode package name for URL (only encode /, keep @ as-is)
fn encode_package_name(package: &str) -> String {
    package.replace('/', "%2F")
}

/// Split date range into chunks that don't exceed npm's 549-day limit
fn chunk_date_range(start: NaiveDate, end: NaiveDate) -> Vec<DateRange> {
    let total_days = (end - start).num_days();

    if total_days <= MAX_CHUNK_DAYS {
        return vec![DateRange { start, end }];
    }

    let mut chunks = Vec::with_capacity(((total_days / MAX_CHUNK_DAYS) + 1) as usize);
    let mut current = start;

    while current < end {
        let chunk_end = std::cmp::min(
            current + chrono::Duration::days(MAX_CHUNK_DAYS),
            end,
        );
        chunks.push(DateRange {
            start: current,
            end: chunk_end,
        });
        current = chunk_end + chrono::Duration::days(1);
    }

    chunks
}

/// Convert npm API response to our internal model
fn convert_npm_response(response: NpmRangeResponse, range: DateRange) -> DownloadStats {
    let daily_downloads: Vec<DailyDownload> = response
        .downloads
        .into_iter()
        .filter_map(|d| {
            d.parse_date().ok().map(|date| DailyDownload {
                date,
                downloads: d.downloads,
            })
        })
        .collect();

    let total_downloads: u64 = daily_downloads.iter().map(|d| d.downloads).sum();

    DownloadStats {
        package: response.package,
        period: range,
        total_downloads,
        daily_downloads,
        fetched_at: Utc::now(),
        moving_averages: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_package_name_unscoped() {
        assert_eq!(encode_package_name("react"), "react");
    }

    #[test]
    fn test_encode_package_name_scoped() {
        assert_eq!(encode_package_name("@types/node"), "@types%2Fnode");
        assert_eq!(
            encode_package_name("@tanstack/react-query"),
            "@tanstack%2Freact-query"
        );
    }

    #[test]
    fn test_chunk_date_range_under_limit() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 3, 1).unwrap();

        let chunks = chunk_date_range(start, end);

        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].start, start);
        assert_eq!(chunks[0].end, end);
    }

    #[test]
    fn test_chunk_date_range_exactly_at_limit() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = start + chrono::Duration::days(500);

        let chunks = chunk_date_range(start, end);

        assert_eq!(chunks.len(), 1);
    }

    #[test]
    fn test_chunk_date_range_over_limit() {
        let start = NaiveDate::from_ymd_opt(2022, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(); // 730 days

        let chunks = chunk_date_range(start, end);

        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].start, start);
        assert_eq!(chunks[1].end, end);

        // Verify no gaps
        let expected_boundary = chunks[0].end + chrono::Duration::days(1);
        assert_eq!(chunks[1].start, expected_boundary);
    }

    #[test]
    fn test_chunk_date_range_never_exceeds_549_days() {
        let start = NaiveDate::from_ymd_opt(2020, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();

        let chunks = chunk_date_range(start, end);

        for chunk in chunks {
            let days = chunk.days();
            assert!(
                days <= 549,
                "Chunk exceeded npm API limit: {} days",
                days
            );
        }
    }

    #[test]
    fn test_chunk_coverage_complete() {
        let start = NaiveDate::from_ymd_opt(2020, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();

        let chunks = chunk_date_range(start, end);

        // First chunk starts at requested start
        assert_eq!(chunks[0].start, start);

        // Last chunk ends at requested end
        assert_eq!(chunks.last().unwrap().end, end);

        // Adjacent chunks are continuous (no gaps, no overlaps)
        for window in chunks.windows(2) {
            let expected_next_start = window[0].end + chrono::Duration::days(1);
            assert_eq!(
                window[1].start, expected_next_start,
                "Gap detected between chunks"
            );
        }
    }

    #[test]
    fn test_convert_npm_response() {
        use crate::npm::types::NpmDailyDownload;

        let response = NpmRangeResponse {
            package: "react".to_string(),
            downloads: vec![
                NpmDailyDownload {
                    downloads: 1000,
                    day: "2024-01-01".to_string(),
                },
                NpmDailyDownload {
                    downloads: 2000,
                    day: "2024-01-02".to_string(),
                },
            ],
            start: "2024-01-01".to_string(),
            end: "2024-01-02".to_string(),
        };

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        let stats = convert_npm_response(response, range);

        assert_eq!(stats.package, "react");
        assert_eq!(stats.total_downloads, 3000);
        assert_eq!(stats.daily_downloads.len(), 2);
    }

    #[test]
    fn test_convert_npm_response_empty_downloads() {
        let response = NpmRangeResponse {
            package: "unpublished-pkg".to_string(),
            downloads: vec![],
            start: "2024-01-01".to_string(),
            end: "2024-01-02".to_string(),
        };

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        let stats = convert_npm_response(response, range);

        assert_eq!(stats.package, "unpublished-pkg");
        assert_eq!(stats.total_downloads, 0);
        assert_eq!(stats.daily_downloads.len(), 0);
    }

    #[test]
    fn test_convert_npm_response_with_invalid_dates() {
        // Test that invalid dates are filtered out gracefully
        use crate::npm::types::NpmDailyDownload;

        let response = NpmRangeResponse {
            package: "test-pkg".to_string(),
            downloads: vec![
                NpmDailyDownload {
                    downloads: 1000,
                    day: "2024-01-01".to_string(),
                },
                NpmDailyDownload {
                    downloads: 2000,
                    day: "invalid-date".to_string(), // This should be filtered out
                },
                NpmDailyDownload {
                    downloads: 3000,
                    day: "2024-01-03".to_string(),
                },
            ],
            start: "2024-01-01".to_string(),
            end: "2024-01-03".to_string(),
        };

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(),
        };

        let stats = convert_npm_response(response, range);

        assert_eq!(stats.package, "test-pkg");
        assert_eq!(stats.total_downloads, 4000); // Only valid dates counted
        assert_eq!(stats.daily_downloads.len(), 2); // Invalid date filtered out
    }

    #[test]
    fn test_npm_client_default() {
        let client = NpmClient::default();
        assert_eq!(client.base_url, NPM_API_BASE);
        assert!(client.show_progress);
    }

    #[test]
    fn test_npm_client_with_base_url() {
        let client = NpmClient::new().with_base_url("https://test.example.com".to_string());
        assert_eq!(client.base_url, "https://test.example.com");
    }

    #[test]
    fn test_npm_client_with_progress_disabled() {
        let client = NpmClient::new().with_progress(false);
        assert!(!client.show_progress);
    }

    #[test]
    fn test_npm_client_builder_chain() {
        let client = NpmClient::new()
            .with_base_url("https://custom.api".to_string())
            .with_progress(false);
        assert_eq!(client.base_url, "https://custom.api");
        assert!(!client.show_progress);
    }
}

#[cfg(test)]
mod http_tests {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_get_downloads_single_success() {
        let mock_server = MockServer::start().await;

        let response_body = serde_json::json!({
            "package": "react",
            "downloads": [
                {"downloads": 1000, "day": "2024-01-01"},
                {"downloads": 2000, "day": "2024-01-02"}
            ],
            "start": "2024-01-01",
            "end": "2024-01-02"
        });

        Mock::given(method("GET"))
            .and(path_regex(r"/downloads/range/.*/react"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&response_body))
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(false);

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        let stats = client.get_downloads("react", range).await.unwrap();

        assert_eq!(stats.package, "react");
        assert_eq!(stats.total_downloads, 3000);
        assert_eq!(stats.daily_downloads.len(), 2);
    }

    #[tokio::test]
    async fn test_get_downloads_package_not_found() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r"/downloads/range/.*/nonexistent-pkg"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(false);

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        let result = client.get_downloads("nonexistent-pkg", range).await;

        assert!(matches!(
            result,
            Err(NpmStatsError::PackageNotFound(pkg)) if pkg == "nonexistent-pkg"
        ));
    }

    #[tokio::test]
    async fn test_get_downloads_rate_limited() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r"/downloads/range/.*/rate-limited-pkg"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("retry-after", "120"),
            )
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(false);

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        let result = client.get_downloads("rate-limited-pkg", range).await;

        assert!(matches!(result, Err(NpmStatsError::RateLimited(120))));
    }

    #[tokio::test]
    async fn test_get_downloads_rate_limited_no_retry_header() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r"/downloads/range/.*/rate-limited-pkg"))
            .respond_with(ResponseTemplate::new(429))
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(false);

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        let result = client.get_downloads("rate-limited-pkg", range).await;

        // Default retry-after should be 60
        assert!(matches!(result, Err(NpmStatsError::RateLimited(60))));
    }

    #[tokio::test]
    async fn test_get_downloads_scoped_package() {
        let mock_server = MockServer::start().await;

        let response_body = serde_json::json!({
            "package": "@types/node",
            "downloads": [
                {"downloads": 5000, "day": "2024-01-01"}
            ],
            "start": "2024-01-01",
            "end": "2024-01-01"
        });

        // Note: scoped packages have / encoded as %2F
        Mock::given(method("GET"))
            .and(path_regex(r"/downloads/range/.*/@types%2Fnode"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&response_body))
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(false);

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
        };

        let stats = client.get_downloads("@types/node", range).await.unwrap();

        assert_eq!(stats.package, "@types/node");
        assert_eq!(stats.total_downloads, 5000);
    }

    #[tokio::test]
    async fn test_get_downloads_chunked() {
        let mock_server = MockServer::start().await;

        // For 730 days (2 years), we'll get 2 chunks of 500 days each
        // Chunk 1: 2022-01-01 to 2023-05-16 (500 days)
        // Chunk 2: 2023-05-17 to 2024-01-01 (230 days)
        let response_body = serde_json::json!({
            "package": "react",
            "downloads": [
                {"downloads": 1000, "day": "2022-01-01"}
            ],
            "start": "2022-01-01",
            "end": "2024-01-01"
        });

        // Use wildcard matching for any date range pattern
        Mock::given(method("GET"))
            .and(path_regex(r"/downloads/range/.*/react"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&response_body))
            .expect(2) // Expect exactly 2 chunk requests
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(false);

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2022, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
        };

        let stats = client.get_downloads("react", range).await.unwrap();

        assert_eq!(stats.package, "react");
        // 2 chunks, each returning 1000 downloads
        assert_eq!(stats.total_downloads, 2000);
    }

    #[tokio::test]
    async fn test_get_downloads_chunked_with_progress() {
        let mock_server = MockServer::start().await;

        let response_body = serde_json::json!({
            "package": "react",
            "downloads": [
                {"downloads": 1000, "day": "2022-01-01"}
            ],
            "start": "2022-01-01",
            "end": "2023-06-15"
        });

        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&response_body))
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(true); // Enable progress bar

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2022, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
        };

        // Should work even with progress bar enabled
        let stats = client.get_downloads("react", range).await.unwrap();
        assert_eq!(stats.package, "react");
    }

    #[tokio::test]
    async fn test_get_downloads_server_error() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path_regex(r"/downloads/range/.*/error-pkg"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        let client = NpmClient::new()
            .with_base_url(mock_server.uri())
            .with_progress(false);

        let range = DateRange {
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        };

        let result = client.get_downloads("error-pkg", range).await;

        assert!(matches!(result, Err(NpmStatsError::Http(_))));
    }
}
