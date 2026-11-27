import { existsSync, mkdirSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const desktop = path.join(root, 'apps', 'desktop');
export function buildEnv() {
  const cache = path.join(root, '.cache');
  const env = { ...process.env };
  mkdirSync(cache, { recursive: true });
  env.CARGO_HOME ||= path.join(cache, 'cargo');
  env.npm_config_cache ||= path.join(cache, 'npm');
  env.IMGCONV_DATA_DIR ||= path.join(cache, 'app-data');
  env.XDG_CACHE_HOME ||= path.join(cache, 'xdg');
  env.TEMP = cache;
  env.TMP = cache;
  env.TMPDIR = cache;
  if (process.platform === 'win32') {
    env.CARGO_BUILD_JOBS ||= '1';
    // Avoid shared native debug PDBs on MSVC; keep explicit user overrides.
    env.CFLAGS ||= '/Z7 /FS';
    env.CXXFLAGS ||= '/Z7 /FS';
    if (!env.CMAKE) {
      const base = path.join(env.ProgramFiles || 'C:\\Program Files', 'Microsoft Visual Studio');
      if (existsSync(base)) {
        const versions = readdirSync(base, { withFileTypes: true }).filter(e => e.isDirectory())
          .map(e => e.name).sort((a, b) => Number(b) - Number(a));
        for (const version of versions) {
          const directory = path.join(base, version);
          for (const edition of readdirSync(directory, { withFileTypes: true }).filter(e => e.isDirectory())) {
            const cmake = path.join(directory, edition.name, 'Common7', 'IDE', 'CommonExtensions', 'Microsoft', 'CMake', 'CMake', 'bin', 'cmake.exe');
            if (existsSync(cmake)) { env.CMAKE = cmake; break; }
          }
          if (env.CMAKE) break;
        }
      }
    }
  }
  return env;
}
