# @apozo/npm-stats

CLI for querying npm package download statistics.

## Installation

```bash
npm install -g @apozo/npm-stats
```

Or run directly with npx:

```bash
npx @apozo/npm-stats package react
```

## Usage

```bash
# Get download stats for a package
npm-stats package react

# Get stats for multiple packages
npm-stats package react vue angular

# Get stats for a specific time period
npm-stats package react --period last-month

# Output as JSON
npm-stats package react --format json

# Output as CSV
npm-stats package react --format csv

# Show ASCII chart
npm-stats package react --chart
```

## Commands

- `npm-stats package <name>` - Get download statistics for a package
- `npm-stats --help` - Show help
- `npm-stats --version` - Show version

## Supported Platforms

- macOS (Apple Silicon & Intel)
- Linux (x64 & ARM64, glibc & musl)
- Windows (x64)

## License

MIT
