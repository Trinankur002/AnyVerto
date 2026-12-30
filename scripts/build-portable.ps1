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
$shellExtDll = Join-Path $root 'target\release\anyverto_shell_ext.dll'
if (-not (Test-Path -LiteralPath $uiExe)) {
    throw 'Run cargo build --release --workspace first.'
}
if (-not (Test-Path -LiteralPath $shellExtDll)) {
    throw 'target\release\anyverto_shell_ext.dll not found. Run cargo build --release --workspace first.'
}

# Verify GUI binary uses IMAGE_SUBSYSTEM_WINDOWS_GUI (2) so no console window ever opens.
$bytes = [System.IO.File]::ReadAllBytes($uiExe)
$peOffset = [BitConverter]::ToInt32($bytes, 0x3C)
$sub = [BitConverter]::ToUInt16($bytes, $peOffset + 0x5C)
if ($sub -ne 2) {
    throw "anyverto-ui.exe must use WINDOWS GUI subsystem (2), got $sub."
}

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist "AnyVerto-v$Version-Portable-win64"
$zip = "$stage.zip"

if (Test-Path -LiteralPath $stage) { Remove-Item -Recurse -Force -LiteralPath $stage }
if (Test-Path -LiteralPath $zip) { Remove-Item -Force -LiteralPath $zip }
New-Item -ItemType Directory -Path (Join-Path $stage 'scripts') -Force | Out-Null

Copy-Item -LiteralPath $uiExe -Destination $stage
Copy-Item -LiteralPath $shellExtDll -Destination $stage
Copy-Item -LiteralPath (Join-Path $root 'packaging\sparse\AppxManifest.xml') -Destination $stage
New-Item -ItemType Directory -Path (Join-Path $stage 'Assets') -Force | Out-Null
Copy-Item -Path (Join-Path $root 'packaging\sparse\Assets\*.png') -Destination (Join-Path $stage 'Assets') -Force
Copy-Item -LiteralPath (Join-Path $root 'README.md'), (Join-Path $root 'LICENSE') -Destination $stage -ErrorAction SilentlyContinue
Copy-Item -LiteralPath (Join-Path $root 'scripts\install-context-menu.ps1'), (Join-Path $root 'scripts\uninstall-context-menu.ps1') -Destination (Join-Path $stage 'scripts')
Set-Content -LiteralPath (Join-Path $stage 'portable.flag') -Value "portable=true`nversion=$Version" -Encoding ascii

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip)
Remove-Item -Recurse -Force -LiteralPath $stage
Write-Host "Created portable package: $zip" -ForegroundColor Green
