<#
.SYNOPSIS
    Packages the Windows x64 Setup (installer) bundle for AnyVert.
    Does not bundle a duplicate copy of anyvert-cli.exe — if the user opts in,
    Install-AnyVert.ps1 downloads AnyVert-CLI-v<version>-win64.exe from GitHub Releases
    into %LOCALAPPDATA%\Anyvert\bin\anyvert-cli.exe (also manageable inside Settings).
#>
param(
    [string]$Version = '0.6.0'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$uiExe = Join-Path $root 'target\release\anyvert-ui.exe'
if (-not (Test-Path $uiExe)) {
    throw 'Run cargo build --release --workspace first.'
}

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist "AnyVert-v$Version-Setup-win64"
$zip = "$stage.zip"

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
if (Test-Path $zip) { Remove-Item -Force $zip }
New-Item -ItemType Directory -Path (Join-Path $stage 'scripts') -Force | Out-Null

Copy-Item $uiExe -Destination $stage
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
`$cliBinDir = Join-Path `$env:LOCALAPPDATA 'Anyvert\bin'
New-Item -ItemType Directory -Path `$installDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path `$installDir 'scripts') -Force | Out-Null

if (-not `$NonInteractive) {
    if (-not `$PSBoundParameters.ContainsKey('AddContextMenu')) {
        `$ans = Read-Host 'Add "Convert to..." to Windows right-click menu? (Requires Admin/UAC) [y/N]'
        if (`$ans -match '^(y|yes)$') { `$AddContextMenu = `$true }
    }
    if (-not `$PSBoundParameters.ContainsKey('IncludeCli')) {
        `$ans = Read-Host 'Download & install optional CLI tool (AnyVert-CLI-v$Version-win64.exe)? [y/N]'
        if (`$ans -match '^(y|yes)$') { `$IncludeCli = `$true }
    }
    if (`$IncludeCli -and -not `$PSBoundParameters.ContainsKey('AddToPath')) {
        `$ans = Read-Host 'Add AnyVert CLI to your user PATH? [y/N]'
        if (`$ans -match '^(y|yes)$') { `$AddToPath = `$true }
    }
}

Copy-Item (Join-Path `$PSScriptRoot 'anyvert-ui.exe') -Destination `$installDir -Force
Copy-Item (Join-Path `$PSScriptRoot 'scripts\*.ps1') -Destination (Join-Path `$installDir 'scripts') -Force
Copy-Item (Join-Path `$PSScriptRoot 'uninstall.ps1') -Destination `$installDir -Force

if (`$IncludeCli) {
    New-Item -ItemType Directory -Path `$cliBinDir -Force | Out-Null
    `$cliUrl = 'https://github.com/Trinankur002/AnyVert/releases/download/v$Version/AnyVert-CLI-v$Version-win64.exe'
    `$cliDest = Join-Path `$cliBinDir 'anyvert-cli.exe'
    Write-Host "Downloading AnyVert CLI from `$cliUrl ..." -ForegroundColor Cyan
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -UseBasicParsing -Uri `$cliUrl -OutFile `$cliDest
    if (`$AddToPath) {
        `$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
        `$parts = @(); if (`$cur) { `$parts = `$cur -split ';' | Where-Object { `$_ -ne '' } }
        if (-not (`$parts | Where-Object { `$_.TrimEnd('\') -ieq `$cliBinDir.TrimEnd('\') })) {
            `$parts += `$cliBinDir
            [Environment]::SetEnvironmentVariable('Path', (`$parts -join ';'), 'User')
            Write-Host "Added `$cliBinDir to user PATH." -ForegroundColor Cyan
        }
    }
}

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
$cliBinDir = Join-Path $env:LOCALAPPDATA 'Anyvert\bin'
$scriptsDir = Join-Path $installDir 'scripts'
if (Test-Path (Join-Path $scriptsDir 'uninstall-context-menu.ps1')) {
    & (Join-Path $scriptsDir 'uninstall-context-menu.ps1')
}
# Remove install dir & managed CLI dir from user PATH if present
$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($cur) {
    $parts = $cur -split ';' | Where-Object {
        $_ -ne '' -and
        $_.TrimEnd('\') -ine $installDir.TrimEnd('\') -and
        $_.TrimEnd('\') -ine $cliBinDir.TrimEnd('\')
    }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}
if (Test-Path (Join-Path $cliBinDir 'anyvert-cli.exe')) {
    Remove-Item -Force (Join-Path $cliBinDir 'anyvert-cli.exe')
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
Remove-Item -Recurse -Force $stage
Write-Host "Created setup package: $zip" -ForegroundColor Green
