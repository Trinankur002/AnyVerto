<#
.SYNOPSIS
    Cleanly removes opt-in Anyvert File Explorer entries (SendTo shortcut and/or HKCU verb).
#>
[CmdletBinding(SupportsShouldProcess)]
param()

$ErrorActionPreference = 'Stop'

$lnkPath = Join-Path $env:APPDATA 'Microsoft\Windows\SendTo\Anyvert.lnk'
if (Test-Path $lnkPath) {
    if ($PSCmdlet.ShouldProcess($lnkPath, 'Remove SendTo shortcut')) {
        Remove-Item -Force $lnkPath
        Write-Host "Removed: $lnkPath" -ForegroundColor Green
    }
}

$baseKey = 'HKCU:\Software\Classes\*\shell\AnyvertConvert'
if (Test-Path $baseKey) {
    if ($PSCmdlet.ShouldProcess($baseKey, 'Remove HKCU Explorer verb')) {
        Remove-Item -Recurse -Force $baseKey
        Write-Host "Removed: $baseKey" -ForegroundColor Green
    }
}
