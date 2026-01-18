//! Command-line interface module.
//!
//! Handles argument parsing and command execution using [`clap`].
//!
//! ## Commands
//!
//! - `package` - Get download stats for a single package
//! - `compare` - Compare download stats across multiple packages
//! - `top` - List top N most downloaded packages
//! - `config` - Display current configuration

pub mod args;
pub mod commands;

pub use args::{Cli, Commands, OutputFormat, Period};
pub use commands::{execute, OutputConfig};
