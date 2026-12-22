#!/usr/bin/env node
// Runs the prebuilt web-routes binary that npm installed for this platform.
const { spawnSync } = require('node:child_process');

// the Windows package is named "windows": npm's spam filter blocks "web-routes-win32-x64"
const os = process.platform === 'win32' ? 'windows' : process.platform;
const pkg = `web-routes-${os}-${process.arch}`;
const exe = process.platform === 'win32' ? 'web-routes.exe' : 'web-routes';
let bin;
try {
  bin = require.resolve(`${pkg}/bin/${exe}`);
} catch {
  console.error(`web-routes: no prebuilt binary for ${process.platform}-${process.arch}.`);
  console.error('Install from source instead: cargo install web-routes');
  process.exit(1);
}
const run = spawnSync(bin, process.argv.slice(2), { stdio: 'inherit' });
if (run.error) console.error(`web-routes: could not run ${bin}: ${run.error.message}`);
process.exit(run.status ?? 1);
