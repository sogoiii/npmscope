pub mod cli;
pub mod error;
pub mod models;
pub mod npm;
pub mod output;

pub use error::{NpmStatsError, Result};
pub use models::{DateRange, DailyDownload, DownloadStats};
pub use npm::NpmClient;
