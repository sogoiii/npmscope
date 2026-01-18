//! Type definitions for npm registry API responses.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// npm API response for `/downloads/range/{period}/{package}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmRangeResponse {
    /// Package name.
    pub package: String,
    /// Daily download counts.
    pub downloads: Vec<NpmDailyDownload>,
    /// Start date (YYYY-MM-DD).
    pub start: String,
    /// End date (YYYY-MM-DD).
    pub end: String,
}

/// A single day's download count from the npm API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmDailyDownload {
    /// Number of downloads on this day.
    pub downloads: u64,
    /// Date in YYYY-MM-DD format.
    pub day: String,
}

impl NpmDailyDownload {
    /// Parse the day string into a `NaiveDate`.
    pub fn parse_date(&self) -> Result<NaiveDate, chrono::ParseError> {
        NaiveDate::parse_from_str(&self.day, "%Y-%m-%d")
    }
}

/// npm API response for `/downloads/point/{period}/{package}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmPointResponse {
    /// Total downloads in the period.
    pub downloads: u64,
    /// Package name.
    pub package: String,
    /// Start date (YYYY-MM-DD).
    pub start: String,
    /// End date (YYYY-MM-DD).
    pub end: String,
}
