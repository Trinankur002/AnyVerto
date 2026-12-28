<#
.SYNOPSIS
    Safely cleans Cargo target/build artifacts inside the AnyVert repository
    to reclaim disk space. Does not touch source code or global caches.
#>
[CmdletBinding(SupportsShouldProcess)]
param(
    [switch]$IncrementalOnly
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$targets = @(
    (Join-Path $repoRoot 'target'),
    (Join-Path $repoRoot '_poc_gpui\target')
)

foreach ($dir in $targets) {
    if (-not (Test-Path $dir)) { continue }

    if ($IncrementalOnly) {
        $inc = Join-Path $dir 'debug\incremental'
        if (Test-Path $inc) {
            if ($PSCmdlet.ShouldProcess($inc, 'Remove incremental cache')) {
                Remove-Item -Recurse -Force $inc
                Write-Host "Cleaned: $inc" -ForegroundColor Green
            }
        }
    } else {
        if ($PSCmdlet.ShouldProcess($dir, 'Remove target directory')) {
            Remove-Item -Recurse -Force $dir
            Write-Host "Cleaned: $dir" -ForegroundColor Green
        }
    }
}

$drive = [System.IO.DriveInfo]::new('C')
Write-Host ("C:\ free space: {0:N2} GB" -f ($drive.AvailableFreeSpace / 1GB))
