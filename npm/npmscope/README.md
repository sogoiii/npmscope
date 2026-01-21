# npmscope

CLI for querying npm package download statistics.

## Installation

```bash
npm install -g npmscope
```

Or run directly with npx:

```bash
npx npmscope package react
```

## Usage

```bash
# Get download stats for a package
npmscope package react

# Get stats for multiple packages
npmscope package react vue angular

# Get stats for a specific time period
npmscope package react --period last-month

# Output as JSON
npmscope package react --format json

# Output as CSV
npmscope package react --format csv

# Show ASCII chart
npmscope package react --chart
```

## Commands

- `npmscope package <name>` - Get download statistics for a package
- `npmscope --help` - Show help
- `npmscope --version` - Show version

## Supported Platforms

- macOS (Apple Silicon & Intel)
- Linux (x64 & ARM64, glibc & musl)
- Windows (x64)

## License

MIT
