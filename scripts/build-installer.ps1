<#
.SYNOPSIS
    Builds the professional Windows x64 Inno Setup installer executable for AnyVerto:
    dist\AnyVerto-Setup-v<version>-win64.exe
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
    throw 'target\release\anyverto-ui.exe not found. Run cargo build --release --workspace first.'
}
if (-not (Test-Path -LiteralPath $shellExtDll)) {
    throw 'target\release\anyverto_shell_ext.dll not found. Run cargo build --release --workspace first.'
}

# Verify GUI binary uses IMAGE_SUBSYSTEM_WINDOWS_GUI (2) so no console window ever opens.
function Get-PeSubsystem([string]$Path) {
    $bytes = [System.IO.File]::ReadAllBytes($Path)
    $peOffset = [BitConverter]::ToInt32($bytes, 0x3C)
    return [BitConverter]::ToUInt16($bytes, $peOffset + 0x5C)
}
$sub = Get-PeSubsystem $uiExe
if ($sub -ne 2) {
    throw "anyverto-ui.exe must use WINDOWS GUI subsystem (2), got $sub."
}

$issPath = Join-Path $root 'packaging\inno\AnyVerto.iss'
if (-not (Test-Path -LiteralPath $issPath)) {
    throw "Missing Inno Setup script: $issPath"
}

$isccCandidates = @(
    (Get-Command ISCC.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
    'C:\Program Files\Inno Setup 6\ISCC.exe'
) | Where-Object { $_ -and (Test-Path -LiteralPath $_) }

$iscc = $isccCandidates | Select-Object -First 1
if (-not $iscc) {
    throw 'Inno Setup 6 (ISCC.exe) not found. Install it via: winget install JRSoftware.InnoSetup'
}

$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Path $dist -Force | Out-Null
$outExe = Join-Path $dist "AnyVerto-Setup-v$Version-win64.exe"
if (Test-Path -LiteralPath $outExe) {
    Remove-Item -LiteralPath $outExe -Force
}

Write-Host "Compiling installer with Inno Setup: $iscc" -ForegroundColor Cyan
& $iscc `
    "/DAppVersion=$Version" `
    "/DRepoRoot=$root" `
    "/DOutputDir=$dist" `
    $issPath

if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $outExe)) {
    throw "Inno Setup compilation failed (exit code $LASTEXITCODE)."
}

Write-Host "Created installer: $outExe" -ForegroundColor Green
