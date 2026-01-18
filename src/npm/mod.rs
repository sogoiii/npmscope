//! npm API client module.
//!
//! Provides HTTP clients for interacting with:
//! - **npm registry API** ([`NpmClient`]) - Download statistics
//! - **npms.io API** ([`NpmsClient`]) - Package search and popularity data
//!
//! ## Automatic Chunking
//!
//! The npm API silently truncates responses for date ranges exceeding ~549 days.
//! [`NpmClient`] automatically splits large requests into 500-day chunks and
//! aggregates the results.

pub mod client;
pub mod npms;
pub mod types;

pub use client::NpmClient;
pub use npms::{NpmsClient, NpmsPackageResult};
pub use types::{NpmDailyDownload, NpmPointResponse, NpmRangeResponse};
