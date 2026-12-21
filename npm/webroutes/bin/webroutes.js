#!/usr/bin/env node
// Runs the prebuilt webroutes binary that npm installed for this platform.
const { spawnSync } = require('node:child_process');

// the Windows package is named "windows": npm's spam filter blocks "webroutes-win32-x64"
const os = process.platform === 'win32' ? 'windows' : process.platform;
const pkg = `webroutes-${os}-${process.arch}`;
const exe = process.platform === 'win32' ? 'webroutes.exe' : 'webroutes';
let bin;
try {
  bin = require.resolve(`${pkg}/bin/${exe}`);
} catch {
  console.error(`webroutes: no prebuilt binary for ${process.platform}-${process.arch}.`);
  console.error('Install from source instead: cargo install webroutes');
  process.exit(1);
}
const run = spawnSync(bin, process.argv.slice(2), { stdio: 'inherit' });
if (run.error) console.error(`webroutes: could not run ${bin}: ${run.error.message}`);
process.exit(run.status ?? 1);
