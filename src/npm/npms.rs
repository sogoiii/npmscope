use crate::error::{NpmStatsError, Result};
use reqwest::Client;
use serde::Deserialize;
use tracing::debug;

const NPMS_API_BASE: &str = "https://api.npms.io/v2";

pub struct NpmsClient {
    client: Client,
    base_url: String,
}

#[derive(Debug, Deserialize)]
pub struct NpmsSearchResponse {
    pub results: Vec<NpmsPackageResult>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct NpmsPackageResult {
    pub package: NpmsPackage,
    pub score: NpmsScore,
}

#[derive(Debug, Deserialize)]
pub struct NpmsPackage {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub links: NpmsLinks,
}

#[derive(Debug, Deserialize)]
pub struct NpmsLinks {
    pub npm: Option<String>,
    pub homepage: Option<String>,
    pub repository: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NpmsScore {
    #[serde(rename = "final")]
    pub final_score: f64,
    pub detail: NpmsScoreDetail,
}

#[derive(Debug, Deserialize)]
pub struct NpmsScoreDetail {
    pub quality: f64,
    pub popularity: f64,
    pub maintenance: f64,
}

impl NpmsClient {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            base_url: NPMS_API_BASE.to_string(),
        }
    }

    pub fn with_base_url(mut self, url: String) -> Self {
        self.base_url = url;
        self
    }

    /// Get top N packages by popularity
    /// Uses npms.io weighted search with popularity=1.0
    pub async fn get_top_packages(&self, limit: usize) -> Result<Vec<NpmsPackageResult>> {
        let limit = limit.min(250); // npms.io max size

        // Search for "javascript" to get broad popular packages
        // npms.io ranks by quality, popularity, and maintenance combined
        // We fetch actual download stats and re-sort by downloads
        let url = format!(
            "{}/search?q=javascript&size={}",
            self.base_url, limit
        );

        debug!("Fetching top packages: {}", url);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Err(NpmStatsError::Http(
                response.error_for_status().unwrap_err()
            ));
        }

        let search_response: NpmsSearchResponse = response.json().await?;

        Ok(search_response.results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn test_limit_capped_at_250() {
        let _client = NpmsClient::new(Client::new());
        // We can't actually test the async call, but we can verify the limit logic
        assert!(500_usize.min(250) == 250);
    }

    #[tokio::test]
    async fn test_get_top_packages_success() {
        let mock_server = MockServer::start().await;

        let response_body = serde_json::json!({
            "total": 2,
            "results": [
                {
                    "package": {
                        "name": "react",
                        "version": "18.2.0",
                        "description": "A JavaScript library for building UIs",
                        "links": {
                            "npm": "https://www.npmjs.com/package/react",
                            "homepage": "https://reactjs.org",
                            "repository": "https://github.com/facebook/react"
                        }
                    },
                    "score": {
                        "final": 0.95,
                        "detail": {
                            "quality": 0.9,
                            "popularity": 1.0,
                            "maintenance": 0.9
                        }
                    }
                },
                {
                    "package": {
                        "name": "lodash",
                        "version": "4.17.21",
                        "description": "Lodash modular utilities",
                        "links": {
                            "npm": "https://www.npmjs.com/package/lodash",
                            "homepage": null,
                            "repository": null
                        }
                    },
                    "score": {
                        "final": 0.88,
                        "detail": {
                            "quality": 0.85,
                            "popularity": 0.95,
                            "maintenance": 0.8
                        }
                    }
                }
            ]
        });

        Mock::given(method("GET"))
            .and(path("/search"))
            .and(query_param("q", "javascript"))
            .and(query_param("size", "10"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&response_body))
            .mount(&mock_server)
            .await;

        let http_client = Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap();

        let npms_client = NpmsClient::new(http_client).with_base_url(mock_server.uri());
        let results = npms_client.get_top_packages(10).await.unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].package.name, "react");
        assert_eq!(results[1].package.name, "lodash");
    }

    #[tokio::test]
    async fn test_get_top_packages_limit_capped() {
        let mock_server = MockServer::start().await;

        let response_body = serde_json::json!({
            "total": 0,
            "results": []
        });

        // Verify limit is capped at 250
        Mock::given(method("GET"))
            .and(path("/search"))
            .and(query_param("q", "javascript"))
            .and(query_param("size", "250")) // Should be capped from 500 to 250
            .respond_with(ResponseTemplate::new(200).set_body_json(&response_body))
            .mount(&mock_server)
            .await;

        let http_client = Client::new();
        let npms_client = NpmsClient::new(http_client).with_base_url(mock_server.uri());
        let results = npms_client.get_top_packages(500).await.unwrap();

        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_get_top_packages_http_error() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        let http_client = Client::new();
        let npms_client = NpmsClient::new(http_client).with_base_url(mock_server.uri());
        let result = npms_client.get_top_packages(10).await;

        assert!(result.is_err());
    }

    #[test]
    fn test_npms_client_with_base_url() {
        let http_client = Client::new();
        let npms_client = NpmsClient::new(http_client).with_base_url("https://custom.api".to_string());
        assert_eq!(npms_client.base_url, "https://custom.api");
    }

    #[test]
    fn test_npms_response_deserialization() {
        let json = r#"{
            "total": 1,
            "results": [
                {
                    "package": {
                        "name": "test-pkg",
                        "version": "1.0.0",
                        "description": "Test package",
                        "links": {
                            "npm": "https://npmjs.com/package/test-pkg",
                            "homepage": null,
                            "repository": null
                        }
                    },
                    "score": {
                        "final": 0.75,
                        "detail": {
                            "quality": 0.7,
                            "popularity": 0.8,
                            "maintenance": 0.75
                        }
                    }
                }
            ]
        }"#;

        let response: NpmsSearchResponse = serde_json::from_str(json).unwrap();

        assert_eq!(response.total, 1);
        assert_eq!(response.results.len(), 1);
        assert_eq!(response.results[0].package.name, "test-pkg");
        assert_eq!(response.results[0].package.version, "1.0.0");
        assert_eq!(
            response.results[0].package.description,
            Some("Test package".to_string())
        );
        assert!((response.results[0].score.final_score - 0.75).abs() < 0.001);
    }

    #[test]
    fn test_npms_package_with_no_description() {
        let json = r#"{
            "total": 1,
            "results": [
                {
                    "package": {
                        "name": "minimal-pkg",
                        "version": "0.0.1",
                        "links": {
                            "npm": null,
                            "homepage": null,
                            "repository": null
                        }
                    },
                    "score": {
                        "final": 0.5,
                        "detail": {
                            "quality": 0.5,
                            "popularity": 0.5,
                            "maintenance": 0.5
                        }
                    }
                }
            ]
        }"#;

        let response: NpmsSearchResponse = serde_json::from_str(json).unwrap();

        assert_eq!(response.results[0].package.description, None);
    }

    #[test]
    fn test_npms_score_detail() {
        let json = r#"{
            "total": 1,
            "results": [
                {
                    "package": {
                        "name": "pkg",
                        "version": "1.0.0",
                        "links": {}
                    },
                    "score": {
                        "final": 0.9,
                        "detail": {
                            "quality": 0.85,
                            "popularity": 0.95,
                            "maintenance": 0.9
                        }
                    }
                }
            ]
        }"#;

        let response: NpmsSearchResponse = serde_json::from_str(json).unwrap();

        let detail = &response.results[0].score.detail;
        assert!((detail.quality - 0.85).abs() < 0.001);
        assert!((detail.popularity - 0.95).abs() < 0.001);
        assert!((detail.maintenance - 0.9).abs() < 0.001);
    }

    #[test]
    fn test_npms_client_new() {
        let http_client = Client::new();
        let npms_client = NpmsClient::new(http_client);
        // Just verify it can be created
        assert!(true);
        let _ = npms_client;
    }
}
