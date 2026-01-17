# npm-stats

> A fast, cross-platform CLI tool for querying npm package download statistics.

## Overview

`npm-stats` is a Rust-based command-line tool that provides download statistics for npm packages. It queries the npm registry API directly and supports multiple output formats, with automatic chunking for historical data beyond npm's 18-month API limit.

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

### From Source (Cargo)

```bash
cargo install --path .
```

### Build from Source

```bash
git clone https://github.com/yourusername/npm-stats
cd npm-stats
cargo build --release
./target/release/npm-stats --help
```

## Usage

### Basic Syntax

```bash
npm-stats <COMMAND> [OPTIONS]
```

### Commands

| Command | Description |
|---------|-------------|
| `package <name>` | Get download stats for a specific package |
| `compare <pkg1> <pkg2>...` | Compare download stats between packages |
| `top [n]` | Get top N most downloaded packages (default: 10) |
| `config` | Show current configuration |

### Global Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--format <FORMAT>` | `-o` | Output format: `table`, `json`, `csv` | `table` |
| `--chart` | `-c` | Display ASCII chart of download trends | `false` |
| `--no-color` | | Disable colored output | `false` |
| `--no-progress` | | Disable progress bars | `false` |
| `--verbose` | `-v` | Enable verbose logging | `false` |

### Package Command Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--period <PERIOD>` | `-p` | Time period: `last-day`, `last-week`, `last-month`, `last-year` | `last-week` |
| `--start <DATE>` | | Custom start date (YYYY-MM-DD) | - |
| `--end <DATE>` | | Custom end date (YYYY-MM-DD) | - |

## Examples

### Get Package Statistics

```bash
# Default: last week, table output
npm-stats package react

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
npm-stats package @types/node --period last-month
```

### Compare Packages

```bash
npm-stats compare react vue svelte --period last-week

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
npm-stats package axios -o json --no-progress

# Output:
# {
#   "package": "axios",
#   "period": {
#     "start": "2026-01-10",
#     "end": "2026-01-17"
#   },
#   "total_downloads": 45234567,
#   "daily_downloads": [...]
# }
```

#### CSV Output

```bash
npm-stats package axios -o csv --no-progress

# Output:
# date,downloads
# 2026-01-10,5234567
# 2026-01-11,5345678
# ...
```

### ASCII Chart Visualization

```bash
npm-stats package react --chart --no-progress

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
npm-stats top

# Top 5
npm-stats top 5 --no-progress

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
npm-stats top 10 --period last-month
```

**Note**: The `top` command queries npms.io for popular packages, then fetches actual download statistics from npm API and sorts by download count.

### Custom Date Ranges

```bash
# Specific period
npm-stats package react --period last-year

# Custom date range
npm-stats package react --start 2023-01-01 --end 2025-01-01
```

### Historical Data (>500 days)

The tool automatically chunks requests for date ranges exceeding 500 days to work around npm API's 18-month limit:

```bash
# This will automatically split into multiple API requests
npm-stats package react --start 2020-01-01 --end 2025-01-01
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

## Limitations

1. **npm API Rate Limits**: The npm API doesn't publish rate limits, but implements them. Use `--no-progress` to reduce request frequency if needed.

2. **Historical Data**: npm's public dataset only goes back to January 10, 2015.

3. **Per-Version Downloads**: Only total package downloads are supported. Per-version statistics are limited to the last 7 days by the npm API.

## Exit Codes

| Code | Description |
|------|-------------|
| `0` | Success |
| `1` | General error (network, parsing, etc.) |

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Run `cargo test` and `cargo clippy`
5. Submit a pull request

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Acknowledgments

- Inspired by [TanStack's blog post](https://tanstack.com/blog/npm-stats-the-right-way) on npm API limitations
- Built with Rust's amazing async ecosystem

## Changelog

### v0.1.0 (2026-01-16)

- Initial release
- npm registry API integration
- Automatic chunking for >500-day ranges
- Table, JSON, and CSV output formats
- Package comparison support
- Scoped package support
