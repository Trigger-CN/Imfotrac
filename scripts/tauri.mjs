import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import path from 'node:path';
import { buildEnv, desktop } from './build-env.mjs';

const require = createRequire(path.join(desktop, 'package.json'));
const entry = require.resolve('@tauri-apps/cli/tauri.js');
const result = spawnSync(process.execPath, [entry, ...process.argv.slice(2)], {
  cwd: desktop,
  env: buildEnv(),
  stdio: 'inherit',
});
if (result.error) {
  console.error(`无法启动 Tauri CLI：${result.error.message}`);
  process.exitCode = 1;
} else {
  process.exitCode = result.status ?? 1;
}
