//! Output formatting module.
//!
//! Provides formatters for displaying download statistics in various formats:
//!
//! - [`format_table`] / [`format_table_comparison`] - Terminal tables with Unicode borders
//! - [`format_json`] / [`format_json_comparison`] - JSON output (compact or pretty)
//! - [`format_csv`] / [`format_csv_comparison`] - CSV for spreadsheet import
//! - [`format_chart`] - ASCII line charts for trend visualization

pub mod chart;
pub mod csv;
pub mod json;
pub mod table;
mod utils;

pub use self::chart::format_chart;
pub use self::csv::{format_csv, format_csv_comparison};
pub use self::json::{format_json, format_json_comparison};
pub use self::table::{format_table, format_table_comparison};
pub(crate) use self::utils::format_number;
