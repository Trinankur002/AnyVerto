<#
.SYNOPSIS
    Cleanly removes AnyVerto Windows File Explorer entries (SendTo, HKCU, and HKLM,
    including legacy AnyvertConvert / Anyvert.lnk entries).
#>
[CmdletBinding(SupportsShouldProcess)]
param()

$ErrorActionPreference = 'Stop'

# Remove Windows 11 modern context menu sparse package if registered.
$sparsePkg = Get-AppxPackage -Name 'AnyVerto.Desktop' -ErrorAction SilentlyContinue
if ($sparsePkg) {
    if ($PSCmdlet.ShouldProcess($sparsePkg.PackageFullName, 'Remove Windows 11 modern context menu sparse package')) {
        $sparsePkg | Remove-AppxPackage
        Write-Host "Removed modern sparse package: $($sparsePkg.PackageFullName)" -ForegroundColor Green
    }
}

foreach ($lnkName in @('AnyVerto.lnk', 'Anyvert.lnk')) {
    $lnkPath = Join-Path $env:APPDATA "Microsoft\Windows\SendTo\$lnkName"
    if (Test-Path -LiteralPath $lnkPath) {
        if ($PSCmdlet.ShouldProcess($lnkPath, 'Remove SendTo shortcut')) {
            Remove-Item -Force -LiteralPath $lnkPath
            Write-Host "Removed: $lnkPath" -ForegroundColor Green
        }
    }
}

foreach ($hkcuKey in @(
    'HKCU:\Software\Classes\*\shell\AnyVertoConvert',
    'HKCU:\Software\Classes\*\shell\AnyvertConvert'
)) {
    if (Test-Path -LiteralPath $hkcuKey) {
        if ($PSCmdlet.ShouldProcess($hkcuKey, 'Remove HKCU Explorer verb')) {
            Remove-Item -Recurse -Force -LiteralPath $hkcuKey
            Write-Host "Removed: $hkcuKey" -ForegroundColor Green
        }
    }
}

$hklmKeys = @(
    'HKLM:\Software\Classes\*\shell\AnyVertoConvert',
    'HKLM:\Software\Classes\*\shell\AnyvertConvert'
) | Where-Object { Test-Path -LiteralPath $_ }

if ($hklmKeys) {
    $isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator
    )
    if ($isAdmin) {
        foreach ($hklmKey in $hklmKeys) {
            if ($PSCmdlet.ShouldProcess($hklmKey, 'Remove HKLM Explorer verb')) {
                Remove-Item -Recurse -Force -LiteralPath $hklmKey
                Write-Host "Removed: $hklmKey" -ForegroundColor Green
            }
        }
    } else {
        Write-Host 'Requesting Administrator elevation to remove HKLM context menu...' -ForegroundColor Yellow
        $removeCmd = ($hklmKeys | ForEach-Object { "Remove-Item -Recurse -Force -LiteralPath '$_' -ErrorAction SilentlyContinue" }) -join '; '
        Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -ArgumentList @(
            '-NoProfile', '-NonInteractive', '-Command', $removeCmd
        )
    }
}
