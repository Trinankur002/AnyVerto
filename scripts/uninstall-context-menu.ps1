<#
.SYNOPSIS
    Cleanly removes AnyVerto Windows File Explorer entries (SendTo, HKCU, and HKLM).
#>
[CmdletBinding(SupportsShouldProcess)]
param()

$ErrorActionPreference = 'Stop'

foreach ($lnkName in @('AnyVerto.lnk', 'Anyvert.lnk')) {
    $lnkPath = Join-Path $env:APPDATA "Microsoft\Windows\SendTo\$lnkName"
    if (Test-Path $lnkPath) {
        if ($PSCmdlet.ShouldProcess($lnkPath, 'Remove SendTo shortcut')) {
            Remove-Item -Force $lnkPath
            Write-Host "Removed: $lnkPath" -ForegroundColor Green
        }
    }
}

$hkcuKey = 'HKCU:\Software\Classes\*\shell\AnyvertConvert'
if (Test-Path $hkcuKey) {
    if ($PSCmdlet.ShouldProcess($hkcuKey, 'Remove HKCU Explorer verb')) {
        Remove-Item -Recurse -Force $hkcuKey
        Write-Host "Removed: $hkcuKey" -ForegroundColor Green
    }
}

$hklmKey = 'HKLM:\Software\Classes\*\shell\AnyvertConvert'
if (Test-Path $hklmKey) {
    $isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator
    )
    if ($isAdmin) {
        if ($PSCmdlet.ShouldProcess($hklmKey, 'Remove HKLM Explorer verb')) {
            Remove-Item -Recurse -Force $hklmKey
            Write-Host "Removed: $hklmKey" -ForegroundColor Green
        }
    } else {
        Write-Host 'Requesting Administrator elevation to remove HKLM context menu...' -ForegroundColor Yellow
        Start-Process powershell.exe -Verb RunAs -ArgumentList @(
            '-NoProfile', '-WindowStyle', 'Hidden', '-Command',
            "Remove-Item -Recurse -Force '$hklmKey' -ErrorAction SilentlyContinue"
        )
    }
}
