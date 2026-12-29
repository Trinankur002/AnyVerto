<#
.SYNOPSIS
    Packages the installable Windows x64 bundle for AnyVert.
    Includes optional CLI installation and optional user PATH registration in Install-AnyVert.ps1.
#>
param(
    [string]$Version = '0.5.0'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$uiExe = Join-Path $root 'target\release\anyvert-ui.exe'
$cliExe = Join-Path $root 'target\release\anyvert-cli.exe'
if (-not (Test-Path $uiExe) -or -not (Test-Path $cliExe)) {
    throw 'Run cargo build --release --workspace first.'
}

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist "AnyVert-v$Version-installer-win64"
$zip = "$stage.zip"

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
if (Test-Path $zip) { Remove-Item -Force $zip }
New-Item -ItemType Directory -Path (Join-Path $stage 'scripts') -Force | Out-Null

Copy-Item $uiExe, $cliExe -Destination $stage
Copy-Item (Join-Path $root 'README.md'), (Join-Path $root 'LICENSE') -Destination $stage -ErrorAction SilentlyContinue
Copy-Item (Join-Path $root 'scripts\install-context-menu.ps1'), (Join-Path $root 'scripts\uninstall-context-menu.ps1') -Destination (Join-Path $stage 'scripts')

$installScript = @"
param(
    [switch]`$AddContextMenu,
    [switch]`$IncludeCli,
    [switch]`$AddToPath,
    [switch]`$NonInteractive
)
`$ErrorActionPreference = 'Stop'
`$installDir = Join-Path `$env:LOCALAPPDATA 'Programs\AnyVert'
New-Item -ItemType Directory -Path `$installDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path `$installDir 'scripts') -Force | Out-Null

if (-not `$NonInteractive) {
    if (-not `$PSBoundParameters.ContainsKey('AddContextMenu')) {
        `$ans = Read-Host 'Add "Convert to..." to Windows right-click menu? (Requires Admin/UAC) [y/N]'
        if (`$ans -match '^(y|yes)$') { `$AddContextMenu = `$true }
    }
    if (-not `$PSBoundParameters.ContainsKey('IncludeCli')) {
        `$ans = Read-Host 'Install optional CLI tool (anyvert-cli.exe)? [y/N]'
        if (`$ans -match '^(y|yes)$') { `$IncludeCli = `$true }
    }
    if (`$IncludeCli -and -not `$PSBoundParameters.ContainsKey('AddToPath')) {
        `$ans = Read-Host 'Add AnyVert CLI to your user PATH? [y/N]'
        if (`$ans -match '^(y|yes)$') { `$AddToPath = `$true }
    }
}

Copy-Item (Join-Path `$PSScriptRoot 'anyvert-ui.exe') -Destination `$installDir -Force
if (`$IncludeCli -and (Test-Path (Join-Path `$PSScriptRoot 'anyvert-cli.exe'))) {
    Copy-Item (Join-Path `$PSScriptRoot 'anyvert-cli.exe') -Destination `$installDir -Force
    if (`$AddToPath) {
        `$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
        `$parts = @(); if (`$cur) { `$parts = `$cur -split ';' | Where-Object { `$_ -ne '' } }
        if (-not (`$parts | Where-Object { `$_.TrimEnd('\') -ieq `$installDir.TrimEnd('\') })) {
            `$parts += `$installDir
            [Environment]::SetEnvironmentVariable('Path', (`$parts -join ';'), 'User')
            Write-Host "Added `$installDir to user PATH." -ForegroundColor Cyan
        }
    }
}
Copy-Item (Join-Path `$PSScriptRoot 'scripts\*.ps1') -Destination (Join-Path `$installDir 'scripts') -Force
Copy-Item (Join-Path `$PSScriptRoot 'uninstall.ps1') -Destination `$installDir -Force

# Start Menu shortcut
`$startMenu = Join-Path `$env:APPDATA 'Microsoft\Windows\Start Menu\Programs\AnyVert.lnk'
`$ws = New-Object -ComObject WScript.Shell
`$sc = `$ws.CreateShortcut(`$startMenu)
`$sc.TargetPath = Join-Path `$installDir 'anyvert-ui.exe'
`$sc.WorkingDirectory = `$installDir
`$sc.Description = 'AnyVert - Self-Contained File Conversion Toolbox'
`$sc.Save()

# Add / Remove Programs (HKCU Uninstall entry)
`$unKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AnyVert'
New-Item -Path `$unKey -Force | Out-Null
Set-ItemProperty -Path `$unKey -Name 'DisplayName' -Value 'AnyVert'
Set-ItemProperty -Path `$unKey -Name 'DisplayVersion' -Value '$Version'
Set-ItemProperty -Path `$unKey -Name 'Publisher' -Value 'Trinankur002'
Set-ItemProperty -Path `$unKey -Name 'InstallLocation' -Value `$installDir
Set-ItemProperty -Path `$unKey -Name 'DisplayIcon' -Value (Join-Path `$installDir 'anyvert-ui.exe')
Set-ItemProperty -Path `$unKey -Name 'UninstallString' -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"`$installDir\uninstall.ps1`""
Set-ItemProperty -Path `$unKey -Name 'NoModify' -Value 1 -Type DWord
Set-ItemProperty -Path `$unKey -Name 'NoRepair' -Value 1 -Type DWord

if (`$AddContextMenu) {
    & (Join-Path `$installDir 'scripts\install-context-menu.ps1') -Mode ElevatedRegistry -ExePath (Join-Path `$installDir 'anyvert-ui.exe')
}
Write-Host "Installed AnyVert v$Version to `$installDir" -ForegroundColor Green
"@

$uninstallScript = @'
$ErrorActionPreference = 'SilentlyContinue'
$installDir = $PSScriptRoot
$scriptsDir = Join-Path $installDir 'scripts'
if (Test-Path (Join-Path $scriptsDir 'uninstall-context-menu.ps1')) {
    & (Join-Path $scriptsDir 'uninstall-context-menu.ps1')
}
# Remove from user PATH if previously added
$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($cur) {
    $parts = $cur -split ';' | Where-Object { $_ -ne '' -and $_.TrimEnd('\') -ine $installDir.TrimEnd('\') }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}
$startMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\AnyVert.lnk'
if (Test-Path $startMenu) { Remove-Item -Force $startMenu }
$unKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AnyVert'
if (Test-Path $unKey) { Remove-Item -Recurse -Force $unKey }
Start-Process cmd.exe -WindowStyle Hidden -ArgumentList "/C timeout /t 2 /nobreak >nul & rmdir /s /q `"$installDir`""
'@

Set-Content -Path (Join-Path $stage 'Install-AnyVert.ps1') -Value $installScript -Encoding utf8
Set-Content -Path (Join-Path $stage 'uninstall.ps1') -Value $uninstallScript -Encoding utf8

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip)
Write-Host "Created installer package: $zip" -ForegroundColor Green
