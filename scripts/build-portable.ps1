<#
.SYNOPSIS
    Packages the portable Windows x64 distribution zip for AnyVert.
    By default packages the GUI only (CLI tool is optional via -IncludeCli).
#>
param(
    [string]$Version = '0.5.0',
    [switch]$IncludeCli
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$uiExe = Join-Path $root 'target\release\anyvert-ui.exe'
$cliExe = Join-Path $root 'target\release\anyvert-cli.exe'
if (-not (Test-Path $uiExe)) {
    throw 'Run cargo build --release --workspace first.'
}

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist "AnyVert-v$Version-portable-win64"
$zip = "$stage.zip"

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
if (Test-Path $zip) { Remove-Item -Force $zip }
New-Item -ItemType Directory -Path (Join-Path $stage 'scripts') -Force | Out-Null

Copy-Item $uiExe -Destination $stage
if ($IncludeCli -and (Test-Path $cliExe)) {
    Copy-Item $cliExe -Destination $stage
}
Copy-Item (Join-Path $root 'README.md'), (Join-Path $root 'LICENSE') -Destination $stage -ErrorAction SilentlyContinue
Copy-Item (Join-Path $root 'scripts\install-context-menu.ps1'), (Join-Path $root 'scripts\uninstall-context-menu.ps1') -Destination (Join-Path $stage 'scripts')
Set-Content -Path (Join-Path $stage 'portable.flag') -Value "portable=true`nversion=$Version" -Encoding ascii

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip)
Write-Host "Created portable package: $zip" -ForegroundColor Green
