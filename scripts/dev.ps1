param(
    [ValidateSet('cli', 'desktop', 'test')]
    [string]$Mode = 'desktop'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root
New-Item -ItemType Directory -Force "$root/.cache" | Out-Null
$env:CARGO_HOME = "$root/.cache/cargo"
$env:npm_config_cache = "$root/.cache/npm"
$env:TEMP = "$root/.cache"
$env:TMP = $env:TEMP
$env:IMGCONV_DATA_DIR = "$root/.cache/app-data"

# Older CMake installations cannot generate projects for Visual Studio 2026.
$vsCmake = 'C:/Program Files/Microsoft Visual Studio/18/Community/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe'
if ((Test-Path $vsCmake) -and -not $env:CMAKE) {
    $env:CMAKE = $vsCmake
    $env:CMAKE_GENERATOR = 'Visual Studio 18 2026'
}
# Avoid shared PDB contention in native dependency debug builds.
if (-not $env:CFLAGS) { $env:CFLAGS = '/Z7 /FS' }
switch ($Mode) {
    'cli' { cargo run -j 1 -p imgconv-cli -- --help }
    'test' { cargo test -j 1 --workspace --exclude imgconv-desktop }
    'desktop' {
        Set-Location "$root/apps/desktop"
        npm run tauri dev -- --no-watch
    }
}
exit $LASTEXITCODE
