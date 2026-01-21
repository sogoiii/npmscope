const { spawnSync } = require('child_process');
const path = require('path');
const fs = require('fs');

function getBinaryPath() {
  const platform = process.platform;
  const arch = process.arch;

  let suffix = '';
  if (platform === 'win32') suffix = '.exe';

  // Linux libc detection (conservative)
  let variant = '';
  if (platform === 'linux') {
    // Check for musl libc by looking for the dynamic linker
    const muslPaths = ['/lib/ld-musl-x86_64.so.1', '/lib/ld-musl-aarch64.so.1'];
    if (muslPaths.some(p => fs.existsSync(p))) {
      variant = '-musl';
    }
  }

  const pkgName = `@apozo/npm-stats-${platform}-${arch}${variant}`;

  try {
    const pkgPath = path.dirname(require.resolve(`${pkgName}/package.json`));
    return path.join(pkgPath, 'bin', `npm-stats${suffix}`);
  } catch (e) {
    const supported = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'linux-arm64-musl', 'linux-x64-musl', 'win32-x64'];
    throw new Error(
      `Unsupported platform: ${platform}-${arch}${variant}\n` +
      `Supported: ${supported.join(', ')}\n` +
      `Try: npm install @apozo/npm-stats-${platform}-${arch}\n` +
      `Original error: ${e.message}`
    );
  }
}

exports.getBinaryPath = getBinaryPath;

exports.run = function() {
  const binary = getBinaryPath();
  const result = spawnSync(binary, process.argv.slice(2), { stdio: 'inherit' });
  process.exit(result.status ?? 1);
};
