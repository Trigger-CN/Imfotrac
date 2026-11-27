param(
    [string]$Target = 'x86_64-pc-windows-msvc',
    [string]$Codecs,
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'
$arguments = @((Join-Path $PSScriptRoot 'package.mjs'), 'windows', '--target', $Target)
if ($Codecs) { $arguments += @('--codecs', $Codecs) }
if ($DryRun) { $arguments += '--dry-run' }
& node @arguments
exit $LASTEXITCODE
