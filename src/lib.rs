//! # npm-stats
//!
//! A fast CLI tool for querying npm package download statistics.
//!
//! ## Features
//!
//! - Query download statistics from the npm registry API
//! - Automatic chunking for date ranges exceeding npm's 18-month limit
//! - Multiple output formats: table, JSON, CSV
//! - ASCII chart visualization
//! - Package comparison support
//!
//! ## Example
//!
//! ```no_run
//! use npm_stats::{NpmClient, DateRange};
//!
//! # async fn example() -> npm_stats::Result<()> {
//! let client = NpmClient::new();
//! let stats = client.get_downloads("react", DateRange::last_week()).await?;
//! println!("Total downloads: {}", stats.total_downloads);
//! # Ok(())
//! # }
//! ```

// Warn on missing documentation for public items
#![warn(missing_docs)]

// Pedantic lint exceptions - these are intentional design choices for this CLI:
// - similar_names: npm_client vs npms_client are legitimately different APIs
// - excessive_bools: CLI flags are naturally boolean
// - must_use_candidate/return_self_not_must_use: this is a CLI tool, not a library API
// - missing_errors_doc/missing_panics_doc: verbose for a small CLI
// - cast_precision_loss/cast_possible_truncation: intentional for chart display
#![allow(
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::fn_params_excessive_bools,
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation
)]

pub mod analytics;
pub mod cli;
pub mod error;
pub mod models;
pub mod npm;
pub mod output;

pub use error::{NpmStatsError, Result};
pub use models::{DateRange, DailyDownload, DownloadStats};
pub use npm::NpmClient;
