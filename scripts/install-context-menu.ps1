<#
.SYNOPSIS
    Registers "Convert to..." in Windows File Explorer.
    Supports single and multi-file selection (coalesced via AnyVerto named-pipe IPC).
.PARAMETER Mode
    SendTo           Creates a shortcut in %APPDATA%\Microsoft\Windows\SendTo (no registry, no admin).
    LegacyRegistry   Adds per-user HKCU "Convert to..." verb (no admin).
    ElevatedRegistry Adds system-wide HKLM "Convert to..." verb with MultiSelectModel=Player (requires Admin / UAC).
.PARAMETER ExePath
    Path to anyverto-ui.exe (defaults to .\target\release\anyverto-ui.exe or .\target\debug\anyverto-ui.exe).
#>
[CmdletBinding(SupportsShouldProcess)]
param(
    [ValidateSet('SendTo', 'LegacyRegistry', 'ElevatedRegistry')]
    [string]$Mode = 'ElevatedRegistry',
    [string]$ExePath
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot

if (-not $ExePath) {
    $rel = Join-Path $repoRoot 'target\release\anyverto-ui.exe'
    $dbg = Join-Path $repoRoot 'target\debug\anyverto-ui.exe'
    $ExePath = if (Test-Path $rel) { $rel } elseif (Test-Path $dbg) { $dbg } else { throw 'Build anyverto-ui.exe first.' }
}

$ExePath = (Resolve-Path $ExePath).Path

if ($Mode -eq 'SendTo') {
    $sendToDir = Join-Path $env:APPDATA 'Microsoft\Windows\SendTo'
    $lnkPath = Join-Path $sendToDir 'AnyVerto.lnk'
    $legacyLnkPath = Join-Path $sendToDir 'Anyvert.lnk'
    if (Test-Path -LiteralPath $legacyLnkPath) { Remove-Item -LiteralPath $legacyLnkPath -Force -ErrorAction SilentlyContinue }
    if ($PSCmdlet.ShouldProcess($lnkPath, "Create SendTo shortcut to $ExePath")) {
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($lnkPath)
        $shortcut.TargetPath = $ExePath
        $shortcut.WorkingDirectory = Split-Path -Parent $ExePath
        $shortcut.Description = 'Convert files locally with AnyVerto'
        $shortcut.Save()
        Write-Host "Registered SendTo shortcut: $lnkPath" -ForegroundColor Green
    }
} elseif ($Mode -eq 'LegacyRegistry') {
    $baseKey = 'HKCU:\Software\Classes\*\shell\AnyvertConvert'
    $cmdKey = "$baseKey\command"
    if ($PSCmdlet.ShouldProcess($baseKey, "Add per-user Explorer verb pointing to $ExePath")) {
        New-Item -Path $cmdKey -Force | Out-Null
        Set-ItemProperty -Path $baseKey -Name '(default)' -Value 'Convert to...'
        Set-ItemProperty -Path $baseKey -Name 'Icon' -Value $ExePath
        Set-ItemProperty -Path $baseKey -Name 'MultiSelectModel' -Value 'Player'
        Set-ItemProperty -Path $cmdKey -Name '(default)' -Value "`"$ExePath`" `"%1`""
        Write-Host "Registered per-user Explorer verb: $baseKey" -ForegroundColor Green
    }
} else {
    $isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator
    )
    if (-not $isAdmin) {
        Write-Host 'Requesting Administrator elevation to register HKLM context menu...' -ForegroundColor Yellow
        Start-Process powershell.exe -Verb RunAs -ArgumentList @(
            '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"",
            '-Mode', 'ElevatedRegistry', '-ExePath', "`"$ExePath`""
        )
        exit 0
    }
    $baseKey = 'HKLM:\Software\Classes\*\shell\AnyvertConvert'
    $cmdKey = "$baseKey\command"
    if ($PSCmdlet.ShouldProcess($baseKey, "Add system-wide Explorer verb pointing to $ExePath")) {
        New-Item -Path $cmdKey -Force | Out-Null
        Set-ItemProperty -Path $baseKey -Name '(default)' -Value 'Convert to...'
        Set-ItemProperty -Path $baseKey -Name 'Icon' -Value $ExePath
        Set-ItemProperty -Path $baseKey -Name 'MultiSelectModel' -Value 'Player'
        Set-ItemProperty -Path $cmdKey -Name '(default)' -Value "`"$ExePath`" `"%1`""
        Write-Host "Registered system-wide Explorer verb: $baseKey" -ForegroundColor Green
        Write-Host "Single and multi-file selections automatically import into AnyVerto." -ForegroundColor Cyan
    }
}
