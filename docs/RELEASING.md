# Releasing npm-stats

## Overview

Releases are automated via GitHub Actions. Pushing a git tag (`v*`) triggers:
1. Cross-compilation for 7 platforms
2. Publishing to npm (`@apozo/npm-stats` + platform packages)
3. GitHub Release with downloadable binaries

## Quick Reference

```bash
# Bump version (updates Cargo.toml + all package.json files)
node scripts/sync-version.js 0.2.0

# Commit and tag
git add -A && git commit -m "chore: release v0.2.0"
git tag v0.2.0

# Push (triggers CI)
git push && git push --tags
```

## Detailed Steps

### 1. Prepare Changes

Fix bugs, add features, commit normally:

```bash
git add -A && git commit -m "fix: handle empty response from npm API"
```

### 2. Bump Version

Run the version sync script:

```bash
node scripts/sync-version.js 0.2.0
```

This updates:
- `Cargo.toml` → `version = "0.2.0"`
- `npm/npm-stats/package.json` → version + optionalDependencies
- All `npm/platforms/*/package.json` → version

### 3. Commit Version Bump

```bash
git add -A && git commit -m "chore: release v0.2.0"
```

### 4. Create Git Tag

```bash
git tag v0.2.0
```

### 5. Push

```bash
git push && git push --tags
```

### 6. Monitor CI

Check GitHub Actions for build status. The workflow:

| Job | What it does |
|-----|--------------|
| `build` | Compiles for all 7 platforms in parallel |
| `publish` | Publishes platform packages, then main package to npm |
| `github-release` | Creates GitHub Release with binaries |

## Local Testing Before Release

```bash
# Build
cargo build --release

# Copy binary to your platform (macOS ARM64 example)
cp target/release/npm-stats npm/platforms/darwin-arm64/bin/

# Link packages (one-time setup)
cd npm/platforms/darwin-arm64 && npm link
cd npm/npm-stats && npm link @apozo/npm-stats-darwin-arm64 && npm link

# Test
npm-stats --version
npm-stats package react --no-progress
```

## Supported Platforms

| Platform | npm Package | Rust Target |
|----------|-------------|-------------|
| macOS ARM64 | `@apozo/npm-stats-darwin-arm64` | `aarch64-apple-darwin` |
| macOS x64 | `@apozo/npm-stats-darwin-x64` | `x86_64-apple-darwin` |
| Linux x64 | `@apozo/npm-stats-linux-x64` | `x86_64-unknown-linux-gnu` |
| Linux ARM64 | `@apozo/npm-stats-linux-arm64` | `aarch64-unknown-linux-gnu` |
| Linux x64 musl | `@apozo/npm-stats-linux-x64-musl` | `x86_64-unknown-linux-musl` |
| Linux ARM64 musl | `@apozo/npm-stats-linux-arm64-musl` | `aarch64-unknown-linux-musl` |
| Windows x64 | `@apozo/npm-stats-win32-x64` | `x86_64-pc-windows-msvc` |

## Prerequisites

Before first release:

1. **npm account** with access to `@apozo` scope
2. **NPM_TOKEN** secret in GitHub repo settings
3. Code pushed to GitHub

## Versioning

Follow [semver](https://semver.org/):
- `0.1.0` → `0.1.1` for bug fixes
- `0.1.0` → `0.2.0` for new features (backward compatible)
- `0.x.x` → `1.0.0` for stable release / breaking changes

## Troubleshooting

### CI fails on build

Check the specific platform that failed. Common issues:
- Cross-compilation: Linux ARM/musl targets need `cross` tool
- Missing Rust target: Should be auto-installed by workflow

### npm publish fails

- Check `NPM_TOKEN` secret is valid
- Verify you have publish access to `@apozo` scope
- Platform packages must publish before main package

### Version mismatch

Run `node scripts/sync-version.js <version>` again to ensure all files are in sync.
