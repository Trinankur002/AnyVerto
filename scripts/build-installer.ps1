<#
.SYNOPSIS
    Packages the Windows x64 Setup (installer) bundle for AnyVerto.
    Does not bundle a duplicate copy of anyverto-cli.exe — if the user opts in,
    Install-AnyVerto.ps1 downloads AnyVerto-CLI-v<version>-win64.exe from GitHub Releases
    into %LOCALAPPDATA%\Anyvert\bin\anyverto-cli.exe (also manageable inside Settings).
#>
param(
    [string]$Version
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Version) {
    $cargoToml = Get-Content (Join-Path $root 'Cargo.toml') -Raw
    if ($cargoToml -match '(?ms)\[workspace\.package\].*?version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw 'Could not determine workspace version from Cargo.toml; pass -Version explicitly.'
    }
}
$uiExe = Join-Path $root 'target\release\anyverto-ui.exe'
if (-not (Test-Path $uiExe)) {
    throw 'Run cargo build --release --workspace first.'
}

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist "AnyVerto-v$Version-Setup-win64"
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
        `$ans = Read-Host 'Download & install optional CLI tool (AnyVerto-CLI-v$Version-win64.exe)? [y/N]'
        if (`$ans -match '^(y|yes)$') { `$IncludeCli = `$true }
    }
    if (`$IncludeCli -and -not `$PSBoundParameters.ContainsKey('AddToPath')) {
        `$ans = Read-Host 'Add AnyVerto CLI to your user PATH? [y/N]'
        if (`$ans -match '^(y|yes)$') { `$AddToPath = `$true }
    }
}

Copy-Item (Join-Path `$PSScriptRoot 'anyverto-ui.exe') -Destination `$installDir -Force
Copy-Item (Join-Path `$PSScriptRoot 'scripts\*.ps1') -Destination (Join-Path `$installDir 'scripts') -Force
Copy-Item (Join-Path `$PSScriptRoot 'uninstall.ps1') -Destination `$installDir -Force

if (`$IncludeCli) {
    New-Item -ItemType Directory -Path `$cliBinDir -Force | Out-Null
    `$assetName = 'AnyVerto-CLI-v$Version-win64.exe'
    `$cliUrl = "https://github.com/Trinankur002/AnyVerto/releases/download/v$Version/`$assetName"
    `$sumsUrl = 'https://github.com/Trinankur002/AnyVerto/releases/download/v$Version/SHA256SUMS.txt'
    `$cliPart = Join-Path `$cliBinDir 'anyverto-cli.exe.part'
    `$sumsPart = Join-Path `$cliBinDir 'SHA256SUMS.txt.part'
    `$cliDest = Join-Path `$cliBinDir 'anyverto-cli.exe'
    Write-Host "Downloading checksums and AnyVerto CLI from `$cliUrl ..." -ForegroundColor Cyan
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -UseBasicParsing -Uri `$sumsUrl -OutFile `$sumsPart
    Invoke-WebRequest -UseBasicParsing -Uri `$cliUrl -OutFile `$cliPart
    `$expected = `$null
    foreach (`$line in (Get-Content -LiteralPath `$sumsPart)) {
        `$parts = (`$line.TrimStart([char]0xFEFF) -split '\s+')
        if (`$parts.Count -ge 2 -and `$parts[1].TrimStart('*') -ieq `$assetName) {
            `$expected = `$parts[0].ToLowerInvariant()
            break
        }
    }
    Remove-Item -LiteralPath `$sumsPart -Force -ErrorAction SilentlyContinue
    if (-not `$expected -or `$expected.Length -ne 64) {
        Remove-Item -LiteralPath `$cliPart -Force -ErrorAction SilentlyContinue
        throw "SHA256SUMS.txt did not contain a valid checksum for `$assetName."
    }
    `$actual = (Get-FileHash -LiteralPath `$cliPart -Algorithm SHA256).Hash.ToLowerInvariant()
    if (`$actual -ne `$expected) {
        Remove-Item -LiteralPath `$cliPart -Force -ErrorAction SilentlyContinue
        throw "SHA-256 mismatch for `$assetName (expected `$expected, got `$actual)."
    }
    Move-Item -LiteralPath `$cliPart -Destination `$cliDest -Force
    Write-Host "Verified SHA-256 for `$assetName." -ForegroundColor Green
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

# Start Menu shortcut (remove legacy AnyVert.lnk if upgrading)
`$legacyStartMenu = Join-Path `$env:APPDATA 'Microsoft\Windows\Start Menu\Programs\AnyVert.lnk'
if (Test-Path -LiteralPath `$legacyStartMenu) { Remove-Item -LiteralPath `$legacyStartMenu -Force -ErrorAction SilentlyContinue }
`$startMenu = Join-Path `$env:APPDATA 'Microsoft\Windows\Start Menu\Programs\AnyVerto.lnk'
`$ws = New-Object -ComObject WScript.Shell
`$sc = `$ws.CreateShortcut(`$startMenu)
`$sc.TargetPath = Join-Path `$installDir 'anyverto-ui.exe'
`$sc.WorkingDirectory = `$installDir
`$sc.Description = 'AnyVerto - An all-in-one, offline-first Windows file utility toolkit'
`$sc.Save()

# Add / Remove Programs (HKCU Uninstall entry — keeps legacy key name for seamless upgrades)
`$unKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AnyVert'
New-Item -Path `$unKey -Force | Out-Null
Set-ItemProperty -Path `$unKey -Name 'DisplayName' -Value 'AnyVerto'
Set-ItemProperty -Path `$unKey -Name 'DisplayVersion' -Value '$Version'
Set-ItemProperty -Path `$unKey -Name 'Publisher' -Value 'Trinankur002'
Set-ItemProperty -Path `$unKey -Name 'InstallLocation' -Value `$installDir
Set-ItemProperty -Path `$unKey -Name 'DisplayIcon' -Value (Join-Path `$installDir 'anyverto-ui.exe')
Set-ItemProperty -Path `$unKey -Name 'UninstallString' -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"`$installDir\uninstall.ps1`""
Set-ItemProperty -Path `$unKey -Name 'NoModify' -Value 1 -Type DWord
Set-ItemProperty -Path `$unKey -Name 'NoRepair' -Value 1 -Type DWord

if (`$AddContextMenu) {
    & (Join-Path `$installDir 'scripts\install-context-menu.ps1') -Mode ElevatedRegistry -ExePath (Join-Path `$installDir 'anyverto-ui.exe')
}
Write-Host "Installed AnyVerto v$Version to `$installDir" -ForegroundColor Green
"@

$uninstallScript = @'
param(
    [switch]$RemoveCli,
    [switch]$RemoveUserData
)
$ErrorActionPreference = 'SilentlyContinue'
$installDir = $PSScriptRoot
$cliBinDir = Join-Path $env:LOCALAPPDATA 'Anyvert\bin'
$dataDir = Join-Path $env:LOCALAPPDATA 'Anyvert'
$scriptsDir = Join-Path $installDir 'scripts'
if (Test-Path (Join-Path $scriptsDir 'uninstall-context-menu.ps1')) {
    & (Join-Path $scriptsDir 'uninstall-context-menu.ps1')
}
# Remove install dir from user PATH if present; preserve shared CLI unless explicitly requested.
$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($cur) {
    $parts = $cur -split ';' | Where-Object {
        $_ -ne '' -and
        $_.TrimEnd('\') -ine $installDir.TrimEnd('\') -and
        (-not $RemoveCli -or $_.TrimEnd('\') -ine $cliBinDir.TrimEnd('\'))
    }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}
if ($RemoveCli) {
    foreach ($cliName in @('anyverto-cli.exe', 'anyvert-cli.exe')) {
        $cliFile = Join-Path $cliBinDir $cliName
        if (Test-Path -LiteralPath $cliFile) {
            Remove-Item -LiteralPath $cliFile -Force
        }
    }
}
if ($RemoveUserData -and (Test-Path -LiteralPath $dataDir)) {
    Get-ChildItem -LiteralPath $dataDir -Force | Where-Object { $_.Name -ne 'bin' } | Remove-Item -Recurse -Force
}
$startMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\AnyVerto.lnk'
if (Test-Path -LiteralPath $startMenu) { Remove-Item -LiteralPath $startMenu -Force }
$legacyStartMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\AnyVert.lnk'
if (Test-Path -LiteralPath $legacyStartMenu) { Remove-Item -LiteralPath $legacyStartMenu -Force }
$unKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AnyVert'
if (Test-Path $unKey) { Remove-Item -Recurse -Force $unKey }
$installEsc = $installDir.Replace("'", "''")
Start-Process powershell.exe -WindowStyle Hidden -ArgumentList '-NoProfile', '-Command', "Start-Sleep -Seconds 2; if (Test-Path -LiteralPath '$installEsc') { Remove-Item -LiteralPath '$installEsc' -Recurse -Force -ErrorAction SilentlyContinue }"
'@

Set-Content -Path (Join-Path $stage 'Install-AnyVerto.ps1') -Value $installScript -Encoding utf8
Set-Content -Path (Join-Path $stage 'uninstall.ps1') -Value $uninstallScript -Encoding utf8

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip)
Remove-Item -Recurse -Force $stage
Write-Host "Created setup package: $zip" -ForegroundColor Green
