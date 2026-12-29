<#
.SYNOPSIS
    Initializes the existing Visual Studio 2022 Build Tools environment
    and VS-bundled CMake/Ninja strictly for the current PowerShell process.
    Does NOT modify global PATH, registry, or system environment variables.
#>
[CmdletBinding()]
param(
    [switch]$Quiet
)

$ErrorActionPreference = 'Stop'

$vsBuildTools = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools'
$vsDevCmd = Join-Path $vsBuildTools 'Common7\Tools\VsDevCmd.bat'
$vsWhere = 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'

if (Test-Path $vsWhere) {
    $discovered = & $vsWhere -latest -products * -property installationPath 2>$null
    if ($discovered -and (Test-Path (Join-Path $discovered 'Common7\Tools\VsDevCmd.bat'))) {
        $vsBuildTools = $discovered.Trim()
        $vsDevCmd = Join-Path $vsBuildTools 'Common7\Tools\VsDevCmd.bat'
    }
}

if (-not (Test-Path $vsDevCmd)) {
    throw "VsDevCmd.bat not found at '$vsDevCmd'. Verify Visual Studio 2022 Build Tools installation."
}

# Import environment variables produced by VsDevCmd.bat into this PowerShell process only.
$cmdLine = "`"$vsDevCmd`" -arch=x64 -host_arch=x64 -no_logo >nul && set"
$output = & cmd.exe /d /s /c $cmdLine
if ($LASTEXITCODE -ne 0) {
    throw "VsDevCmd.bat failed with exit code $LASTEXITCODE."
}

foreach ($line in $output) {
    if ($line -match '^([^=]+)=(.*)$') {
        $name = $matches[1]
        $value = $matches[2]
        [System.Environment]::SetEnvironmentVariable($name, $value, 'Process')
    }
}

# Ensure VS-bundled CMake & Ninja are visible in this process if not already present.
$extraDirs = @(
    (Join-Path $vsBuildTools 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin'),
    (Join-Path $vsBuildTools 'Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja')
)

$currentPath = [System.Environment]::GetEnvironmentVariable('Path', 'Process')
foreach ($dir in $extraDirs) {
    if ((Test-Path $dir) -and ($currentPath -notlike "*$dir*")) {
        $currentPath = "$dir;$currentPath"
    }
}
[System.Environment]::SetEnvironmentVariable('Path', $currentPath, 'Process')

if (-not $Quiet) {
    Write-Host "AnyVerto dev shell initialized (process-local only)." -ForegroundColor Green
    Write-Host "  VS Root : $vsBuildTools"
    foreach ($tool in 'cl.exe', 'link.exe', 'cmake.exe', 'ninja.exe', 'rustc.exe', 'cargo.exe') {
        $cmd = Get-Command $tool -ErrorAction SilentlyContinue
        if ($cmd) {
            Write-Host "  $($tool.PadRight(10)): $($cmd.Source)"
        } else {
            Write-Host "  $($tool.PadRight(10)): NOT FOUND" -ForegroundColor Yellow
        }
    }
}
