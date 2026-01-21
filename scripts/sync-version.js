#!/usr/bin/env node

/**
 * Sync version across Cargo.toml and all npm packages
 * Usage: node scripts/sync-version.js <version>
 * Example: node scripts/sync-version.js 0.2.0
 */

const fs = require('fs');
const path = require('path');

const VERSION = process.argv[2];

if (!VERSION) {
  console.error('Usage: node scripts/sync-version.js <version>');
  console.error('Example: node scripts/sync-version.js 0.2.0');
  process.exit(1);
}

// Validate semver format (basic check)
if (!/^\d+\.\d+\.\d+(-[\w.]+)?$/.test(VERSION)) {
  console.error(`Invalid version format: ${VERSION}`);
  console.error('Expected format: MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-prerelease');
  process.exit(1);
}

const ROOT = path.resolve(__dirname, '..');

// Update Cargo.toml
const cargoPath = path.join(ROOT, 'Cargo.toml');
let cargoContent = fs.readFileSync(cargoPath, 'utf8');
cargoContent = cargoContent.replace(/^version = ".*"$/m, `version = "${VERSION}"`);
fs.writeFileSync(cargoPath, cargoContent);
console.log(`Updated: Cargo.toml -> ${VERSION}`);

// Update main npm package
const mainPkgPath = path.join(ROOT, 'npm/npm-stats/package.json');
const mainPkg = JSON.parse(fs.readFileSync(mainPkgPath, 'utf8'));
mainPkg.version = VERSION;
// Update optionalDependencies versions
for (const dep of Object.keys(mainPkg.optionalDependencies || {})) {
  mainPkg.optionalDependencies[dep] = VERSION;
}
fs.writeFileSync(mainPkgPath, JSON.stringify(mainPkg, null, 2) + '\n');
console.log(`Updated: npm/npm-stats/package.json -> ${VERSION}`);

// Update platform packages
const platforms = [
  'darwin-arm64',
  'darwin-x64',
  'linux-arm64',
  'linux-x64',
  'linux-arm64-musl',
  'linux-x64-musl',
  'win32-x64',
];

for (const platform of platforms) {
  const pkgPath = path.join(ROOT, `npm/platforms/${platform}/package.json`);
  const pkg = JSON.parse(fs.readFileSync(pkgPath, 'utf8'));
  pkg.version = VERSION;
  fs.writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + '\n');
  console.log(`Updated: npm/platforms/${platform}/package.json -> ${VERSION}`);
}

console.log(`\nVersion sync complete: ${VERSION}`);
console.log('\nNext steps:');
console.log(`  git add -A && git commit -m "chore: release v${VERSION}"`);
console.log(`  git tag v${VERSION}`);
console.log(`  git push && git push --tags`);
