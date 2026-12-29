<#
.SYNOPSIS
    Read-only Phase 0 environment verification script for AnyVerto.
    Makes no modifications to the system, registry, or environment variables.
#>
[CmdletBinding()]
param()

function Report-Check {
    param(
        [string]$Name,
        [ValidateSet('PASS', 'FAIL', 'NEEDS MANUAL VERIFICATION', 'DEFERRED')]
        [string]$Status,
        [string]$Detail
    )
    $color = switch ($Status) {
        'PASS' { 'Green' }
        'FAIL' { 'Red' }
        'NEEDS MANUAL VERIFICATION' { 'Yellow' }
        'DEFERRED' { 'Cyan' }
    }
    Write-Host ("[{0}] {1}: {2}" -f $Status, $Name, $Detail) -ForegroundColor $color
}

Write-Host "=== AnyVerto Read-Only Environment Check ===" -ForegroundColor White

# 1. vswhere
$vswhere = 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path $vswhere) {
    $vsPath = (& $vswhere -all -products * -property installationPath 2>$null) | Select-Object -First 1
    if ($vsPath) {
        Report-Check 'vswhere.exe' 'PASS' "Discovered: $vsPath"
    } else {
        Report-Check 'vswhere.exe' 'NEEDS MANUAL VERIFICATION' 'Present, but returned no instances in this shell context (COM may be restricted).'
    }
} else {
    Report-Check 'vswhere.exe' 'FAIL' 'Not found.'
}

# 2. MSVC & SDK
$msvcRoot = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC'
$msvcVer = Get-ChildItem $msvcRoot -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
if ($msvcVer) {
    $cl = Join-Path $msvcVer.FullName 'bin\Hostx64\x64\cl.exe'
    $link = Join-Path $msvcVer.FullName 'bin\Hostx64\x64\link.exe'
    if (Test-Path $cl) { Report-Check 'MSVC cl.exe' 'PASS' $cl } else { Report-Check 'MSVC cl.exe' 'FAIL' "Missing at $cl" }
    if (Test-Path $link) { Report-Check 'MSVC link.exe' 'PASS' $link } else { Report-Check 'MSVC link.exe' 'FAIL' "Missing at $link" }
} else {
    Report-Check 'MSVC Build Tools' 'FAIL' "Not found under $msvcRoot"
}

$sdkBin = 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64'
$sdkInc = 'C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0\um\windows.h'
if ((Test-Path $sdkInc) -and (Test-Path (Join-Path $sdkBin 'fxc.exe')) -and (Test-Path (Join-Path $sdkBin 'dxc.exe'))) {
    Report-Check 'Windows 11 SDK 10.0.26100.0' 'PASS' 'Headers, fxc.exe, dxc.exe present.'
} else {
    Report-Check 'Windows 11 SDK 10.0.26100.0' 'FAIL' 'Incomplete SDK installation.'
}

# 3. CMake & Ninja (VS-bundled)
$cmake = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe'
$ninja = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja\ninja.exe'
if (Test-Path $cmake) { Report-Check 'CMake (VS-bundled)' 'PASS' $cmake } else { Report-Check 'CMake' 'FAIL' 'Not found.' }
if (Test-Path $ninja) { Report-Check 'Ninja (VS-bundled)' 'PASS' $ninja } else { Report-Check 'Ninja' 'FAIL' 'Not found.' }

# 4. Rust toolchain
foreach ($tool in @(
    @{ Name = 'rustc'; Cmd = 'rustc.exe'; Args = @('--version') },
    @{ Name = 'cargo'; Cmd = 'cargo.exe'; Args = @('--version') },
    @{ Name = 'rustfmt'; Cmd = 'rustfmt.exe'; Args = @('--version') },
    @{ Name = 'clippy'; Cmd = 'cargo.exe'; Args = @('clippy', '--version') }
)) {
    try {
        $cmdArgs = $tool.Args
        $ver = (& $tool.Cmd @cmdArgs) | Select-Object -First 1
        $code = $LASTEXITCODE
        if ($code -eq 0 -and $ver) {
            Report-Check $tool.Name 'PASS' ([string]$ver).Trim()
        } else {
            Report-Check $tool.Name 'FAIL' "Exit code $code (output: $ver)"
        }
    } catch {
        Report-Check $tool.Name 'FAIL' $_.Exception.Message
    }
}

# 5. Disk space
$drive = [System.IO.DriveInfo]::new('C')
$freeGb = [math]::Round($drive.AvailableFreeSpace / 1GB, 2)
$totalGb = [math]::Round($drive.TotalSize / 1GB, 2)
$diskStatus = if ($freeGb -ge 25) { 'PASS' } else { 'NEEDS MANUAL VERIFICATION' }
Report-Check 'Disk C:\' $diskStatus "$freeGb GB free / $totalGb GB total"

# 6. Antigravity IDE Rust LSP
$agExt = Join-Path $env:USERPROFILE '.antigravity-ide\extensions'
$hasRa = (Test-Path $agExt) -and [bool](Get-ChildItem $agExt -Directory -Filter '*rust-analyzer*' -ErrorAction SilentlyContinue)
if ($hasRa) {
    Report-Check 'IDE rust-analyzer' 'PASS' 'Found in Antigravity IDE extensions.'
} else {
    Report-Check 'IDE rust-analyzer' 'NEEDS MANUAL VERIFICATION' 'Not found in ~/.antigravity-ide/extensions; install Rust extension manually when convenient.'
}

# 7. Deferred external engines
foreach ($opt in 'ffmpeg', 'ffprobe', '7z', 'pandoc', 'soffice') {
    $cmd = Get-Command $opt -ErrorAction SilentlyContinue
    if ($cmd) {
        Report-Check "Optional $opt" 'PASS' $cmd.Source
    } else {
        Report-Check "Optional $opt" 'DEFERRED' 'Not installed (deferred to Phase 4).'
    }
}
