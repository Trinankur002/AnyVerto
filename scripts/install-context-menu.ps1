<#
.SYNOPSIS
    Registers "Convert to..." in Windows File Explorer.
    Supports single and multi-file selection (coalesced via AnyVerto per-executable named-pipe IPC).
.PARAMETER Mode
    ModernSparse     Registers Windows 11 primary right-click menu via Sparse Package + IExplorerCommand DLL (Developer Mode or signed MSIX).
    SendTo           Creates a shortcut in %APPDATA%\Microsoft\Windows\SendTo (no registry, no admin).
    PerUserRegistry  Adds per-user HKCU "Convert to..." verb with MultiSelectModel=Player (no admin, recommended classic fallback).
    LegacyRegistry   Alias for PerUserRegistry (kept for backward compatibility).
    ElevatedRegistry Adds system-wide HKLM "Convert to..." verb with MultiSelectModel=Player (requires Admin / UAC).
.PARAMETER ExePath
    Path to anyverto-ui.exe (defaults to .\anyverto-ui.exe, .\target\release\anyverto-ui.exe, or .\target\debug\anyverto-ui.exe).
#>
[CmdletBinding(SupportsShouldProcess)]
param(
    [ValidateSet('ModernSparse', 'SendTo', 'PerUserRegistry', 'LegacyRegistry', 'ElevatedRegistry')]
    [string]$Mode = 'PerUserRegistry',
    [string]$ExePath
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot

if (-not $ExePath) {
    $sib = Join-Path $repoRoot 'anyverto-ui.exe'
    $rel = Join-Path $repoRoot 'target\release\anyverto-ui.exe'
    $dbg = Join-Path $repoRoot 'target\debug\anyverto-ui.exe'
    $ExePath = if (Test-Path -LiteralPath $sib) { $sib } elseif (Test-Path -LiteralPath $rel) { $rel } elseif (Test-Path -LiteralPath $dbg) { $dbg } else { throw 'Build anyverto-ui.exe first.' }
}

$ExePath = (Resolve-Path -LiteralPath $ExePath).Path

if ($Mode -eq 'ModernSparse') {
    $appDir = Split-Path -Parent $ExePath
    $dllPath = Join-Path $appDir 'anyverto_shell_ext.dll'
    $manifestPath = Join-Path $appDir 'AppxManifest.xml'
    $msixPath = Join-Path $appDir 'AnyVerto.msix'
    if (-not (Test-Path -LiteralPath $dllPath)) {
        throw "Missing anyverto_shell_ext.dll beside $ExePath"
    }
    if ($PSCmdlet.ShouldProcess('AnyVerto.Desktop', "Register Windows 11 modern context menu sparse package from $appDir")) {
        Get-AppxPackage -Name 'AnyVerto.Desktop' -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue
        if (Test-Path -LiteralPath $msixPath) {
            Add-AppxPackage -Path $msixPath -ExternalLocation $appDir -ForceApplicationShutdown
        } elseif (Test-Path -LiteralPath $manifestPath) {
            Add-AppxPackage -Register $manifestPath -ExternalLocation $appDir -ForceApplicationShutdown
        } else {
            throw "Missing AppxManifest.xml or AnyVerto.msix beside $ExePath"
        }
        Write-Host "Registered Windows 11 primary context menu (AnyVerto.Desktop) from $appDir" -ForegroundColor Green
    }
} elseif ($Mode -eq 'SendTo') {
    $sendToDir = Join-Path $env:APPDATA 'Microsoft\Windows\SendTo'
    $lnkPath = Join-Path $sendToDir 'AnyVerto.lnk'
    $legacyLnkPath = Join-Path $sendToDir 'Anyvert.lnk'
    if (Test-Path -LiteralPath $legacyLnkPath) { Remove-Item -LiteralPath $legacyLnkPath -Force -ErrorAction SilentlyContinue }
    if ($PSCmdlet.ShouldProcess($lnkPath, "Create SendTo shortcut to $ExePath")) {
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($lnkPath)
        $shortcut.TargetPath = $ExePath
        $shortcut.WorkingDirectory = Split-Path -Parent $ExePath
        $shortcut.IconLocation = "$ExePath,0"
        $shortcut.Description = 'Convert files locally with AnyVerto'
        $shortcut.Save()
        Write-Host "Registered SendTo shortcut: $lnkPath" -ForegroundColor Green
    }
} elseif ($Mode -in @('PerUserRegistry', 'LegacyRegistry')) {
    $baseKey = 'HKCU:\Software\Classes\*\shell\AnyVertoConvert'
    $legacyKey = 'HKCU:\Software\Classes\*\shell\AnyvertConvert'
    $cmdKey = "$baseKey\command"
    if ($PSCmdlet.ShouldProcess($baseKey, "Add per-user Explorer verb pointing to $ExePath")) {
        New-Item -Path $cmdKey -Force | Out-Null
        Set-ItemProperty -Path $baseKey -Name '(default)' -Value 'Convert to...'
        Set-ItemProperty -Path $baseKey -Name 'Icon' -Value "`"$ExePath`",0"
        Set-ItemProperty -Path $baseKey -Name 'MultiSelectModel' -Value 'Player'
        Set-ItemProperty -Path $cmdKey -Name '(default)' -Value "`"$ExePath`" `"%1`""
        if (Test-Path -LiteralPath $legacyKey) {
            Remove-Item -Recurse -Force -LiteralPath $legacyKey -ErrorAction SilentlyContinue
        }
        Write-Host "Registered per-user Explorer verb: $baseKey" -ForegroundColor Green
    }
} else {
    $isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator
    )
    if (-not $isAdmin) {
        Write-Host 'Requesting Administrator elevation to register HKLM context menu...' -ForegroundColor Yellow
        Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -ArgumentList @(
            '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"",
            '-Mode', 'ElevatedRegistry', '-ExePath', "`"$ExePath`""
        )
        exit 0
    }
    $baseKey = 'HKLM:\Software\Classes\*\shell\AnyVertoConvert'
    $legacyKey = 'HKLM:\Software\Classes\*\shell\AnyvertConvert'
    $cmdKey = "$baseKey\command"
    if ($PSCmdlet.ShouldProcess($baseKey, "Add system-wide Explorer verb pointing to $ExePath")) {
        New-Item -Path $cmdKey -Force | Out-Null
        Set-ItemProperty -Path $baseKey -Name '(default)' -Value 'Convert to...'
        Set-ItemProperty -Path $baseKey -Name 'Icon' -Value "`"$ExePath`",0"
        Set-ItemProperty -Path $baseKey -Name 'MultiSelectModel' -Value 'Player'
        Set-ItemProperty -Path $cmdKey -Name '(default)' -Value "`"$ExePath`" `"%1`""
        if (Test-Path -LiteralPath $legacyKey) {
            Remove-Item -Recurse -Force -LiteralPath $legacyKey -ErrorAction SilentlyContinue
        }
        Write-Host "Registered system-wide Explorer verb: $baseKey" -ForegroundColor Green
        Write-Host 'Single and multi-file selections automatically import into AnyVerto.' -ForegroundColor Cyan
    }
}
