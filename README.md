# npmscope

[![CI](https://github.com/sogoiii/npmscope/actions/workflows/ci.yml/badge.svg)](https://github.com/sogoiii/npmscope/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust 1.70+](https://img.shields.io/badge/rust-1.70%2B-blue.svg)](https://www.rust-lang.org)

> A fast, cross-platform CLI tool for querying npm package download statistics.

## Overview

`npmscope` is a Rust-based command-line tool that provides download statistics for npm packages. It queries the npm registry API directly and supports multiple output formats, with automatic chunking for historical data beyond npm's 18-month API limit.

## Why npmscope?

**Problem:** Existing npm download stats tools are either slow (Node.js-based), limited to 18 months of data, or require complicated setups.

**Solution:**
- ⚡ **Fast**: Rust performance delivers sub-second queries
- 📊 **Unlimited history**: Auto-chunking breaks through npm's 18-month API limit
- 🎨 **Beautiful output**: Tables, ASCII charts, JSON, and CSV formats
- 🔓 **No auth needed**: Works instantly, no API keys or setup required
- 🌍 **Cross-platform**: Linux, macOS, Windows, and BSD support
- 🚀 **Lightweight**: ~8MB binary, <5MB memory footprint

### Comparison with Alternatives

| Feature | npmscope | npm-stat.com | bundlephobia |
|---------|-----------|--------------|--------------|
| **Language** | Rust | Web | Web |
| **Speed** | Sub-second | Network-dependent | Network-dependent |
| **History** | Unlimited (auto-chunking) | 18 months | N/A |
| **CLI** | Native | None | None |
| **Compare packages** | Yes | Limited | Yes |
| **Charts** | ASCII (terminal) | Web charts | Web charts |
| **Export formats** | Table, JSON, CSV | None | None |
| **Offline capable** | Yes (after install) | No | No |

## Features

- ✅ Query download statistics from npm registry API
- ✅ Multiple output formats: table (default), JSON, CSV
- ✅ ASCII chart visualization for download trends
- ✅ Top N most downloaded packages (via npms.io + npm API)
- ✅ Automatic chunking for historical data (>500 days)
- ✅ Support for scoped packages (`@scope/package`)
- ✅ Compare multiple packages side-by-side
- ✅ Cross-platform support (macOS, Linux, Windows)
- ✅ Fast and lightweight (built with Rust)

## Installation

### Quick Install (Cargo)

If you have Rust installed:

```bash
cargo install npmscope
```

### Pre-built Binaries

Download the latest release from [GitHub Releases](https://github.com/sogoiii/npmscope/releases).

| Platform | Architecture | Download |
|----------|-------------|----------|
| Linux | x86_64 | `npmscope-linux-x86_64.tar.gz` |
| macOS | x86_64 | `npmscope-darwin-x86_64.tar.gz` |
| macOS | ARM64 (Apple Silicon) | `npmscope-darwin-aarch64.tar.gz` |
| Windows | x86_64 | `npmscope-windows-x86_64.zip` |

### Package Managers

<details>
<summary><b>macOS (Homebrew)</b></summary>

```bash
# Coming soon
brew install npmscope
```
</details>

<details>
<summary><b>Windows (Scoop)</b></summary>

```bash
# Coming soon
scoop install npmscope
```
</details>

<details>
<summary><b>Windows (Chocolatey)</b></summary>

```bash
# Coming soon
choco install npmscope
```
</details>

### Build from Source

```bash
git clone https://github.com/sogoiii/npmscope
cd npmscope
cargo build --release
./target/release/npmscope --help
```

## Usage

### Basic Syntax

```bash
npmscope <COMMAND> [OPTIONS]
```

### Commands

| Command | Description |
|---------|-------------|
| `package <name>` | Get download stats for a specific package |
| `compare <pkg1> <pkg2>...` | Compare download stats between packages |
| `top [n]` | Get top N most downloaded packages (default: 10) |
| `config` | Display current settings (format, color, progress options) |

### Global Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--format <FORMAT>` | `-o` | Output format: `table`, `json`, `csv` | `table` |
| `--chart` | `-c` | Display ASCII chart of download trends | `false` |
| `--pretty` | | Pretty-print JSON output (only applies to `-o json`) | `false` |
| `--no-color` | | Disable colored output | `false` |
| `--no-progress` | | Disable progress bars | `false` |
| `--verbose` | `-v` | Enable verbose logging | `false` |

### Package Command Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--period <PERIOD>` | `-p` | Time period: `week`, `month`, `year` | `week` |
| `--start <DATE>` | | Custom start date (YYYY-MM-DD) | - |
| `--end <DATE>` | | Custom end date (YYYY-MM-DD) | - |

## Examples

### Get Package Statistics

```bash
# Default: last week, table output
npmscope package react

# Output:
# ╭─────────────────┬──────────────────────────╮
# │ Metric          ┆ Value                    │
# ╞═════════════════╪══════════════════════════╡
# │ Package         ┆ react                    │
# ├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
# │ Period          ┆ 2026-01-10 to 2026-01-17 │
# ├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
# │ Total Downloads ┆ 53,945,233               │
# ├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
# │ Daily Average   ┆ 6,743,154                │
# ├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
# │ Days            ┆ 8                        │
# ╰─────────────────┴──────────────────────────╯
```

### Scoped Packages

```bash
npmscope package @types/node --period month
```

### Compare Packages

```bash
npmscope compare react vue svelte --period week

# Output:
# ╭─────────┬─────────────────┬───────────────┬──────╮
# │ Package ┆ Total Downloads ┆ Daily Average ┆ Days │
# ╞═════════╪═════════════════╪═══════════════╪══════╡
# │ react   ┆ 53,945,233      ┆ 6,743,154     ┆ 8    │
# ├╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌┤
# │ vue     ┆ 6,652,522       ┆ 831,565       ┆ 8    │
# ├╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌┤
# │ svelte  ┆ 2,001,645       ┆ 250,205       ┆ 8    │
# ╰─────────┴─────────────────┴───────────────┴──────╯
```

### Output Formats

#### JSON Output

```bash
# Compact JSON (default)
npmscope package axios -o json --no-progress

# Pretty-printed JSON (formatted)
npmscope package axios -o json --pretty --no-progress

# Output:
# {
#   "package": "axios",
#   "period": {
#     "start": "2026-01-10",
#     "end": "2026-01-17"
#   },
#   "total_downloads": 45234567,
#   "daily_downloads": [
#     { "date": "2026-01-10", "downloads": 5234567 },
#     ...
#   ],
#   "fetched_at": "2026-01-17T12:34:56.789Z"
# }
```

#### CSV Output

```bash
npmscope package axios -o csv --no-progress

# Output:
# date,downloads
# 2026-01-10,5234567
# 2026-01-11,5345678
# ...
```

### ASCII Chart Visualization

```bash
npmscope package react --chart --no-progress

# Output:
# Downloads for 'react' (2026-01-10 to 2026-01-17)
#
# ⠀⠀⠀...⠀⠀ 13372696.0
# ⠀⠀⠀...⠀⠀
# [ASCII line chart showing download trends over time]
#
# Total: 53,945,233 | Daily Avg: 6,743,154
```

### Top N Packages

Get the top most downloaded packages:

```bash
# Top 10 (default)
npmscope top

# Top 5
npmscope top 5 --no-progress

# Output:
# ╭──────────────────────────────────────┬─────────────────┬───────────────┬──────╮
# │ Package                              ┆ Total Downloads ┆ Daily Average ┆ Days │
# ╞══════════════════════════════════════╪═════════════════╪═══════════════╪══════╡
# │ @babel/parser                        ┆ 84,647,928      ┆ 10,580,991    ┆ 8    │
# │ @typescript-eslint/typescript-estree ┆ 75,329,642      ┆ 9,416,205     ┆ 8    │
# │ eslint                               ┆ 61,220,966      ┆ 7,652,620     ┆ 8    │
# │ jquery                               ┆ 14,317,428      ┆ 1,789,678     ┆ 8    │
# │ javascript                           ┆ 219             ┆ 27            ┆ 8    │
# ╰──────────────────────────────────────┴─────────────────┴───────────────┴──────╯

# With different time period
npmscope top 10 --period month
```

**Note**: The `top` command queries npms.io for popular packages, then fetches actual download statistics from npm API and sorts by download count.

### Custom Date Ranges

```bash
# Specific period
npmscope package react --period year

# Custom date range
npmscope package react --start 2023-01-01 --end 2025-01-01
```

### Historical Data (>500 days)

The tool automatically chunks requests for date ranges exceeding 500 days to work around npm API's 18-month limit:

```bash
# This will automatically split into multiple API requests
npmscope package react --start 2020-01-01 --end 2025-01-01
```

## How It Works

### Automatic Chunking

The npm API silently truncates requests beyond ~549 days (18 months). This tool automatically:

1. Detects when a date range exceeds 500 days
2. Splits the request into multiple 500-day chunks
3. Fetches each chunk sequentially
4. Aggregates the results

Example for a 2-year request:
- Chunk 1: 2023-01-01 to 2024-05-16 (500 days)
- Chunk 2: 2024-05-17 to 2025-01-01 (remaining days)
- Total: Aggregated results from both chunks

### Scoped Packages

Scoped packages (`@scope/package`) are automatically URL-encoded:
- `@types/node` → `@types%2Fnode` in API requests

### No Authentication Required

The npm registry API is public and doesn't require authentication for download statistics.

## Technical Details

### Technology Stack

| Category | Technology |
|----------|-----------|
| Language | Rust 2021 |
| HTTP Client | reqwest (async) |
| CLI Parsing | clap v4 (derive) |
| Async Runtime | tokio |
| Output | comfy-table, serde_json, csv |
| Progress | indicatif |

### Project Structure

```
src/
├── main.rs         # Entry point
├── lib.rs          # Library exports
├── cli/
│   ├── args.rs     # Command-line arguments
│   └── commands.rs # Command handlers
├── npm/
│   ├── client.rs   # npm API client with chunking
│   └── types.rs    # API response types
├── output/
│   ├── table.rs    # Table formatter
│   ├── json.rs     # JSON formatter
│   └── csv.rs      # CSV formatter
├── models.rs       # Data models
└── error.rs        # Error types
```

### Performance

- **Binary Size**: ~8MB (release build with LTO)
- **Memory**: <5MB for typical queries
- **Speed**: Sub-second for single queries, ~1s per chunk for long ranges

### Key Dependencies

| Package | Purpose | Why |
|---------|---------|-----|
| **clap** | CLI argument parsing | Industry-standard derive macros for type-safe CLI |
| **reqwest** | HTTP client | Async HTTP with rustls for secure npm API requests |
| **tokio** | Async runtime | Multi-threaded async for concurrent chunk requests |
| **comfy-table** | Table formatting | Rich terminal tables with Unicode box drawing |
| **rasciigraph** | ASCII charts | Terminal-friendly data visualization |
| **indicatif** | Progress bars | User feedback during long-running queries |
| **chrono** | Date/time handling | Date arithmetic for period calculations |
| **serde/serde_json** | JSON serialization | Type-safe npm API response parsing |
| **urlencoding** | URL encoding | Proper encoding for scoped package names (@scope/pkg) |
| **thiserror** | Error types | Ergonomic error handling with context |

## Development

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests (requires network)
cargo test -- --ignored

# All tests
cargo test --all-features
```

### Building for Release

```bash
cargo build --release --locked
```

### Code Quality

```bash
# Format
cargo fmt

# Lint
cargo clippy --all-targets --all-features
```

### Releasing

```bash
node scripts/sync-version.js 0.2.0
git add -A && git commit -m "chore: release v0.2.0"
git tag v0.2.0
git push && git push --tags
```

Pushing the tag triggers CI to build all platforms and publish to npm. See [docs/RELEASING.md](docs/RELEASING.md) for details.

## Troubleshooting

### Rate Limit Errors

If you encounter rate limit errors:

```bash
# Reduce request frequency by disabling progress bars
npmscope package react --no-progress

# Wait 60 seconds between large requests
```

### Slow Queries for Multi-Year Ranges

This is expected behavior. The tool automatically chunks requests:
- Each 500-day chunk takes ~1 second
- A 3-year query = 3 chunks = ~3 seconds

### Package Not Found

```bash
# Check spelling
npmscope package raect  # Wrong
npmscope package react  # Correct

# Scoped packages require @
npmscope package types/node      # Wrong
npmscope package @types/node     # Correct
```

### Connection Errors

```bash
# Check your internet connection
# Try with verbose mode for more details
npmscope package react --verbose
```

## Limitations

1. **npm API Rate Limits**: The npm API doesn't publish rate limits, but implements them. Use `--no-progress` to reduce request frequency if needed.

2. **Historical Data**: npm's public dataset only goes back to January 10, 2015.

3. **Per-Version Downloads**: Only total package downloads are supported. Per-version statistics are limited to the last 7 days by the npm API.

## Exit Codes

| Code | Description |
|------|-------------|
| `0` | Success |
| `1` | General error (network, parsing, etc.) |

## FAQ

**Q: Why does npmscope show different numbers than npmjs.com?**

A: The npm website shows the last 7 days by default. Use `--period week` to match. Also, npmscope uses the public API which may have slight delays.

**Q: Can I get per-version download stats?**

A: Unfortunately, no. The npm API only provides per-version stats for the last 7 days, and even then it's limited. We fetch total package downloads instead.

**Q: Is this tool affiliated with npm?**

A: No. This is an independent, open-source tool that uses npm's public API. Not affiliated with npm, Inc.

**Q: Why is my query slow for long date ranges?**

A: The npm API limits requests to ~18 months. We automatically chunk longer ranges, with each chunk taking ~1 second. A 3-year query needs 3 chunks.

**Q: Does this work with private packages?**

A: No. The npm registry API only provides download stats for public packages. Private package stats are not available through the public API.

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

**Quick start:**
1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Run `cargo test` and `cargo clippy`
5. Submit a pull request

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Acknowledgments

- Inspired by [TanStack's blog post](https://tanstack.com/blog/npmscope-the-right-way) on npm API limitations
- Built with Rust's amazing async ecosystem

## Changelog

### v0.1.0 (2026-01-16)

- Initial release
- npm registry API integration
- Automatic chunking for >500-day ranges
- Table, JSON, and CSV output formats
- Package comparison support
- Scoped package support
