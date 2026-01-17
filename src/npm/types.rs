use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// npm API response for /downloads/range/{period}/{package}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmRangeResponse {
    pub package: String,
    pub downloads: Vec<NpmDailyDownload>,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmDailyDownload {
    pub downloads: u64,
    pub day: String, // Format: YYYY-MM-DD
}

impl NpmDailyDownload {
    pub fn parse_date(&self) -> Result<NaiveDate, chrono::ParseError> {
        NaiveDate::parse_from_str(&self.day, "%Y-%m-%d")
    }
}

/// npm API response for /downloads/point/{period}/{package}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmPointResponse {
    pub downloads: u64,
    pub package: String,
    pub start: String,
    pub end: String,
}
