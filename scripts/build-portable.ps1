<#
.SYNOPSIS
    Packages the portable Windows x64 GUI distribution zip for AnyVerto.
    The optional CLI tool (AnyVerto-CLI-v<version>-win64.exe) is distributed separately
    and can be installed or removed anytime from Settings inside the app.
#>
param(
    [string]$Version
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Version) {
    $cargoToml = Get-Content (Join-Path $root 'Cargo.toml') -Raw
    if ($cargoToml -match '(?ms)\[workspace\.package\].*?version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw 'Could not determine workspace version from Cargo.toml; pass -Version explicitly.'
    }
}
$uiExe = Join-Path $root 'target\release\anyverto-ui.exe'
if (-not (Test-Path $uiExe)) {
    throw 'Run cargo build --release --workspace first.'
}

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist "AnyVerto-v$Version-Portable-win64"
$zip = "$stage.zip"

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
if (Test-Path $zip) { Remove-Item -Force $zip }
New-Item -ItemType Directory -Path (Join-Path $stage 'scripts') -Force | Out-Null

Copy-Item $uiExe -Destination $stage
Copy-Item (Join-Path $root 'README.md'), (Join-Path $root 'LICENSE') -Destination $stage -ErrorAction SilentlyContinue
Copy-Item (Join-Path $root 'scripts\install-context-menu.ps1'), (Join-Path $root 'scripts\uninstall-context-menu.ps1') -Destination (Join-Path $stage 'scripts')
Set-Content -Path (Join-Path $stage 'portable.flag') -Value "portable=true`nversion=$Version" -Encoding ascii

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip)
Remove-Item -Recurse -Force $stage
Write-Host "Created portable package: $zip" -ForegroundColor Green
