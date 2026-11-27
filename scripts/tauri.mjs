import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const desktop = path.join(root, 'apps', 'desktop');
const cache = path.join(root, '.cache');
const env = { ...process.env };
mkdirSync(cache, { recursive: true });
env.CARGO_HOME ||= path.join(cache, 'cargo');
env.npm_config_cache ||= path.join(cache, 'npm');
env.IMGCONV_DATA_DIR ||= path.join(cache, 'app-data');

if (process.platform === 'win32') {
  env.TEMP = cache;
  env.TMP = cache;
  env.CARGO_BUILD_JOBS ||= '1';
  // Native debug builds previously hit shared PDB errors on MSVC.
  env.CFLAGS ||= '/Z7 /FS';
  env.CXXFLAGS ||= '/Z7 /FS';

  // Prefer CMake distributed with Visual Studio: PATH may contain an older
  // version that cannot generate projects for the installed MSVC toolchain.
  if (!env.CMAKE) {
    const base = path.join(env.ProgramFiles || 'C:\\Program Files', 'Microsoft Visual Studio');
    if (existsSync(base)) {
      const versions = readdirSync(base, { withFileTypes: true })
        .filter(entry => entry.isDirectory())
        .map(entry => entry.name)
        .sort((a, b) => Number(b) - Number(a));
      for (const version of versions) {
        const versionDir = path.join(base, version);
        const editions = readdirSync(versionDir, { withFileTypes: true }).filter(entry => entry.isDirectory());
        for (const edition of editions) {
          const cmake = path.join(versionDir, edition.name, 'Common7', 'IDE', 'CommonExtensions', 'Microsoft', 'CMake', 'CMake', 'bin', 'cmake.exe');
          if (existsSync(cmake)) {
            env.CMAKE = cmake;
            break;
          }
        }
        if (env.CMAKE) break;
      }
    }
  }
}

const require = createRequire(path.join(desktop, 'package.json'));
const entry = require.resolve('@tauri-apps/cli/tauri.js');
const result = spawnSync(process.execPath, [entry, ...process.argv.slice(2)], {
  cwd: desktop,
  env,
  stdio: 'inherit',
});
if (result.error) {
  console.error(`无法启动 Tauri CLI：${result.error.message}`);
  process.exitCode = 1;
} else {
  process.exitCode = result.status ?? 1;
}
