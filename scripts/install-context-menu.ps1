<#
.SYNOPSIS
    OPT-IN script to register "Convert to... (Anyvert)" in Windows File Explorer.
    NEVER run automatically by Anyvert.
.PARAMETER Mode
    SendTo         Creates a shortcut in %APPDATA%\Microsoft\Windows\SendTo (zero registry edits, zero admin).
    LegacyRegistry Adds a per-user HKCU "Convert with Anyvert..." verb (appears under "Show more options" on Win11).
.PARAMETER ExePath
    Path to anyvert-ui.exe (defaults to .\target\release\anyvert-ui.exe or .\target\debug\anyvert-ui.exe).
#>
[CmdletBinding(SupportsShouldProcess)]
param(
    [ValidateSet('SendTo', 'LegacyRegistry')]
    [string]$Mode = 'SendTo',
    [string]$ExePath
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot

if (-not $ExePath) {
    $rel = Join-Path $repoRoot 'target\release\anyvert-ui.exe'
    $dbg = Join-Path $repoRoot 'target\debug\anyvert-ui.exe'
    $ExePath = if (Test-Path $rel) { $rel } elseif (Test-Path $dbg) { $dbg } else { throw 'Build anyvert-ui.exe first.' }
}

$ExePath = (Resolve-Path $ExePath).Path

if ($Mode -eq 'SendTo') {
    $sendToDir = Join-Path $env:APPDATA 'Microsoft\Windows\SendTo'
    $lnkPath = Join-Path $sendToDir 'Anyvert.lnk'
    if ($PSCmdlet.ShouldProcess($lnkPath, "Create SendTo shortcut to $ExePath")) {
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($lnkPath)
        $shortcut.TargetPath = $ExePath
        $shortcut.WorkingDirectory = Split-Path -Parent $ExePath
        $shortcut.Description = 'Convert files locally with Anyvert'
        $shortcut.Save()
        Write-Host "Registered SendTo shortcut: $lnkPath" -ForegroundColor Green
    }
} else {
    $baseKey = 'HKCU:\Software\Classes\*\shell\AnyvertConvert'
    $cmdKey = "$baseKey\command"
    if ($PSCmdlet.ShouldProcess($baseKey, "Add per-user Explorer verb pointing to $ExePath")) {
        New-Item -Path $cmdKey -Force | Out-Null
        Set-ItemProperty -Path $baseKey -Name '(default)' -Value 'Convert to... (Anyvert)'
        Set-ItemProperty -Path $baseKey -Name 'Icon' -Value $ExePath
        Set-ItemProperty -Path $cmdKey -Name '(default)' -Value "`"$ExePath`" `"%1`""
        Write-Host "Registered per-user Explorer verb: $baseKey" -ForegroundColor Green
        Write-Host "Multi-select launches coalesce automatically via Anyvert's named-pipe IPC." -ForegroundColor Cyan
    }
}
