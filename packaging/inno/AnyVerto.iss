; AnyVerto Inno Setup 6 Installer Script
; Produces: AnyVerto-Setup-v{AppVersion}-win64.exe
;
; Properties:
; - Default per-user install under %LOCALAPPDATA%\Programs\AnyVerto (zero Admin/UAC required)
; - Backward-compatible upgrade/cleanup from legacy AnyVert (%LOCALAPPDATA%\Programs\AnyVert)
; - Preserves %LOCALAPPDATA%\Anyvert\ user data and shared CLI by default on upgrade & uninstall
; - Optional desktop shortcut, per-user Explorer "Convert to..." verb, CLI download (SHA-256 verified), and PATH
; - Zero PowerShell windows during install or uninstall

#ifndef AppVersion
  #define AppVersion "1.1.2"
#endif
#ifndef RepoRoot
  #define RepoRoot "..\.."
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

#define AppName "AnyVerto"
#define AppPublisher "Trinankur002"
#define AppURL "https://github.com/Trinankur002/AnyVerto"
#define AppExeName "anyverto-ui.exe"
#define CliAssetName "AnyVerto-CLI-v" + AppVersion + "-win64.exe"
#define CliDownloadUrl "https://github.com/Trinankur002/AnyVerto/releases/download/v" + AppVersion + "/" + CliAssetName
#define SumsDownloadUrl "https://github.com/Trinankur002/AnyVerto/releases/download/v" + AppVersion + "/SHA256SUMS.txt"

[Setup]
AppId={{6D2F3B91-8A47-4E2D-9C64-1F3B8A0E5D72}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} v{#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
DefaultDirName={localappdata}\Programs\AnyVerto
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
AllowNoIcons=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
WizardStyle=modern
SetupIconFile={#RepoRoot}\assets\anyvert.ico
UninstallDisplayIcon={app}\{#AppExeName}
UninstallDisplayName={#AppName}
VersionInfoVersion={#AppVersion}.0
VersionInfoProductName={#AppName}
VersionInfoCompany={#AppName}
VersionInfoDescription={#AppName} Windows Installer
OutputDir={#OutputDir}
OutputBaseFilename=AnyVerto-Setup-v{#AppVersion}-win64
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
ChangesEnvironment=yes
ChangesAssociations=yes
LicenseFile={#RepoRoot}\LICENSE

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "contextmenu"; Description: "Add ""Convert to..."" to Windows Explorer right-click menu (per-user, no Admin required)"; GroupDescription: "Windows Integration:"
Name: "installcli"; Description: "Download and install optional CLI tool ({#CliAssetName}, SHA-256 verified)"; GroupDescription: "Optional Command-Line Tool:"; Flags: unchecked
Name: "addclipath"; Description: "Add AnyVerto CLI to your user PATH"; GroupDescription: "Optional Command-Line Tool:"; Flags: unchecked

[Files]
Source: "{#RepoRoot}\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoRoot}\target\release\anyverto_shell_ext.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoRoot}\packaging\sparse\AppxManifest.xml"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoRoot}\packaging\sparse\Assets\*.png"; DestDir: "{app}\Assets"; Flags: ignoreversion
Source: "{#RepoRoot}\README.md"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#RepoRoot}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#RepoRoot}\scripts\install-context-menu.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "{#RepoRoot}\scripts\uninstall-context-menu.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; Comment: "AnyVerto - Offline-first Windows file utility toolkit"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; Comment: "AnyVerto - Offline-first Windows file utility toolkit"; Tasks: desktopicon

[Registry]
; Per-user Explorer "Convert to..." verb (MultiSelectModel=Player, multi-file IPC coalesced)
Root: HKCU; Subkey: "Software\Classes\*\shell\AnyVertoConvert"; ValueType: string; ValueName: ""; ValueData: "Convert to..."; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\*\shell\AnyVertoConvert"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#AppExeName}"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\*\shell\AnyVertoConvert"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\*\shell\AnyVertoConvert\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" ""%1"""; Tasks: contextmenu

; Installer state marker (used during uninstall to clean up only installer-owned settings)
Root: HKCU; Subkey: "Software\AnyVerto\Installer"; ValueType: string; ValueName: "InstallDir"; ValueData: "{app}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\AnyVerto\Installer"; ValueType: string; ValueName: "Version"; ValueData: "{#AppVersion}"

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
var
  DownloadPage: TDownloadWizardPage;
  CliDownloadReady: Boolean;

function NeedsAddPath(DirPath: String): Boolean;
var
  OrigPath: String;
  TargetNorm: String;
  P: Integer;
  Entry: String;
begin
  Result := True;
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', OrigPath) then
    Exit;
  TargetNorm := Lowercase(RemoveBackslashUnlessRoot(Trim(DirPath)));
  while OrigPath <> '' do
  begin
    P := Pos(';', OrigPath);
    if P > 0 then
    begin
      Entry := Copy(OrigPath, 1, P - 1);
      Delete(OrigPath, 1, P);
    end
    else
    begin
      Entry := OrigPath;
      OrigPath := '';
    end;
    if Lowercase(RemoveBackslashUnlessRoot(Trim(Entry))) = TargetNorm then
    begin
      Result := False;
      Exit;
    end;
  end;
end;

procedure AddUserPathEntry(DirPath: String);
var
  OrigPath: String;
  NewPath: String;
begin
  if not NeedsAddPath(DirPath) then
    Exit;
  if RegQueryStringValue(HKCU, 'Environment', 'Path', OrigPath) then
  begin
    OrigPath := Trim(OrigPath);
    if (OrigPath <> '') and (OrigPath[Length(OrigPath)] <> ';') then
      NewPath := OrigPath + ';' + DirPath
    else
      NewPath := OrigPath + DirPath;
  end
  else
    NewPath := DirPath;
  RegWriteExpandStringValue(HKCU, 'Environment', 'Path', NewPath);
  RegWriteDWordValue(HKCU, 'Software\AnyVerto\Installer', 'AddedCliPath', 1);
end;

procedure RemoveUserPathEntry(DirPath: String);
var
  OrigPath: String;
  ResultPath: String;
  TargetNorm: String;
  P: Integer;
  Entry: String;
  EntryNorm: String;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', OrigPath) then
    Exit;
  TargetNorm := Lowercase(RemoveBackslashUnlessRoot(Trim(DirPath)));
  ResultPath := '';
  while OrigPath <> '' do
  begin
    P := Pos(';', OrigPath);
    if P > 0 then
    begin
      Entry := Copy(OrigPath, 1, P - 1);
      Delete(OrigPath, 1, P);
    end
    else
    begin
      Entry := OrigPath;
      OrigPath := '';
    end;
    EntryNorm := Lowercase(RemoveBackslashUnlessRoot(Trim(Entry)));
    if (EntryNorm <> '') and (EntryNorm <> TargetNorm) then
    begin
      if ResultPath <> '' then
        ResultPath := ResultPath + ';' + Trim(Entry)
      else
        ResultPath := Trim(Entry);
    end;
  end;
  RegWriteExpandStringValue(HKCU, 'Environment', 'Path', ResultPath);
end;

function ExtractExpectedSha256(SumsFile, AssetName: String): String;
var
  Lines: TArrayOfString;
  I, SpacePos: Integer;
  Line, HashPart, FilePart: String;
begin
  Result := '';
  if not LoadStringsFromFile(SumsFile, Lines) then
    Exit;
  for I := 0 to GetArrayLength(Lines) - 1 do
  begin
    Line := Trim(Lines[I]);
    { Strip optional UTF-8 BOM from first line }
    if (I = 0) and (Length(Line) >= 3) and (Ord(Line[1]) = $EF) and (Ord(Line[2]) = $BB) and (Ord(Line[3]) = $BF) then
      Delete(Line, 1, 3);
    if (I = 0) and (Length(Line) >= 1) and (Ord(Line[1]) = $FEFF) then
      Delete(Line, 1, 1);
    SpacePos := Pos(' ', Line);
    if SpacePos = 0 then
      SpacePos := Pos(#9, Line);
    if SpacePos > 0 then
    begin
      HashPart := Lowercase(Trim(Copy(Line, 1, SpacePos - 1)));
      FilePart := Trim(Copy(Line, SpacePos + 1, Length(Line)));
      if (Length(FilePart) > 0) and (FilePart[1] = '*') then
        Delete(FilePart, 1, 1);
      if (Length(HashPart) = 64) and (CompareText(FilePart, AssetName) = 0) then
      begin
        Result := HashPart;
        Exit;
      end;
    end;
  end;
end;

function OnDownloadProgress(const Url, FileName: String; const Progress, ProgressMax: Int64): Boolean;
begin
  Result := True;
end;

procedure InitializeWizard;
begin
  CliDownloadReady := False;
  DownloadPage := CreateDownloadPage(
    'Downloading Optional CLI Tool',
    'Fetching {#CliAssetName} and SHA256SUMS.txt from GitHub Releases...',
    @OnDownloadProgress
  );
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  SumsTmp, CliTmp, ExpectedHash, ActualHash: String;
begin
  Result := True;
  if (CurPageID = wpReady) and WizardIsTaskSelected('installcli') then
  begin
    DownloadPage.Clear;
    DownloadPage.Add('{#SumsDownloadUrl}', 'SHA256SUMS.txt', '');
    DownloadPage.Add('{#CliDownloadUrl}', '{#CliAssetName}', '');
    DownloadPage.Show;
    try
      try
        DownloadPage.Download;
        SumsTmp := ExpandConstant('{tmp}\SHA256SUMS.txt');
        CliTmp := ExpandConstant('{tmp}\{#CliAssetName}');
        ExpectedHash := ExtractExpectedSha256(SumsTmp, '{#CliAssetName}');
        if ExpectedHash = '' then
        begin
          MsgBox('SHA256SUMS.txt did not contain a valid checksum for {#CliAssetName}. The optional CLI will not be installed.', mbError, MB_OK);
          Result := False;
        end
        else
        begin
          ActualHash := Lowercase(GetSHA256OfFile(CliTmp));
          if ActualHash <> ExpectedHash then
          begin
            DeleteFile(CliTmp);
            MsgBox('SHA-256 verification failed for {#CliAssetName}.' + #13#10 +
                   'Expected: ' + ExpectedHash + #13#10 +
                   'Actual:   ' + ActualHash + #13#10 +
                   'The downloaded file was discarded for your safety.', mbError, MB_OK);
            Result := False;
          end
          else
            CliDownloadReady := True;
        end;
      except
        if DownloadPage.AbortedByUser then
          Log('Optional CLI download cancelled by user.')
        else
          MsgBox('Failed to download optional CLI tool:' + #13#10 + GetExceptionMessage + #13#10#13#10 +
                 'You can still install AnyVerto now and download the CLI later from Settings.', mbError, MB_OK);
        Result := False;
      end;
    finally
      DownloadPage.Hide;
    end;
  end;
end;

procedure CleanupLegacyAnyVert;
var
  LegacyDir, LegacyLnk: String;
begin
  { Remove legacy Start Menu shortcut }
  LegacyLnk := ExpandConstant('{userprograms}\AnyVert.lnk');
  if FileExists(LegacyLnk) then
    DeleteFile(LegacyLnk);

  { Remove legacy HKCU Uninstall entry so Add/Remove Programs has no duplicate }
  if RegKeyExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\AnyVert') then
    RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\AnyVert');

  { Remove legacy Explorer verb key to prevent duplicate context menu entries }
  if RegKeyExists(HKCU, 'Software\Classes\*\shell\AnyvertConvert') then
    RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\*\shell\AnyvertConvert');

  { Remove legacy program binaries if upgrading from %LOCALAPPDATA%\Programs\AnyVert }
  LegacyDir := ExpandConstant('{localappdata}\Programs\AnyVert');
  if (CompareText(RemoveBackslashUnlessRoot(LegacyDir), RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) <> 0)
     and DirExists(LegacyDir) then
  begin
    DeleteFile(LegacyDir + '\anyverto-ui.exe');
    DeleteFile(LegacyDir + '\anyvert-ui.exe');
    DeleteFile(LegacyDir + '\uninstall.ps1');
    DeleteFile(LegacyDir + '\Install-AnyVerto.ps1');
    DeleteFile(LegacyDir + '\README.md');
    DeleteFile(LegacyDir + '\LICENSE');
    DelTree(LegacyDir + '\scripts', True, True, True);
    RemoveDir(LegacyDir);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  CliBinDir, CliTmp, CliDest, CliBak: String;
begin
  if CurStep = ssPostInstall then
  begin
    CleanupLegacyAnyVert;

    CliBinDir := ExpandConstant('{localappdata}\Anyvert\bin');

    if WizardIsTaskSelected('installcli') and CliDownloadReady then
    begin
      CliTmp := ExpandConstant('{tmp}\{#CliAssetName}');
      CliDest := CliBinDir + '\anyverto-cli.exe';
      CliBak := CliBinDir + '\anyverto-cli.exe.bak';
      if FileExists(CliTmp) then
      begin
        ForceDirectories(CliBinDir);
        if FileExists(CliDest) then
        begin
          if FileExists(CliBak) then
            DeleteFile(CliBak);
          RenameFile(CliDest, CliBak);
        end;
        if CopyFile(CliTmp, CliDest, False) then
        begin
          if FileExists(CliBak) then
            DeleteFile(CliBak);
          if FileExists(CliBinDir + '\anyvert-cli.exe') then
            DeleteFile(CliBinDir + '\anyvert-cli.exe');
        end
        else
        begin
          if FileExists(CliBak) and not FileExists(CliDest) then
            RenameFile(CliBak, CliDest);
        end;
      end;
    end;

    if WizardIsTaskSelected('addclipath') then
    begin
      if FileExists(CliBinDir + '\anyverto-cli.exe') or FileExists(CliBinDir + '\anyvert-cli.exe') then
        AddUserPathEntry(CliBinDir);
    end;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  CliBinDir, DataDir, SendToLnk, LegacySendToLnk, VerbCmd, AppExeLower: String;
  AddedPath: Cardinal;
  ResultCode: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    { Remove Windows 11 modern sparse package if registered }
    Exec('powershell.exe',
         '-NoProfile -NonInteractive -WindowStyle Hidden -Command "Get-AppxPackage -Name ''AnyVerto.Desktop'' -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue"',
         '', SW_HIDE, ewWaitUntilTerminated, ResultCode);

    { Always remove AnyVerto-owned SendTo shortcuts and Explorer verbs matching this install }
    SendToLnk := ExpandConstant('{userappdata}\Microsoft\Windows\SendTo\AnyVerto.lnk');
    if FileExists(SendToLnk) then
      DeleteFile(SendToLnk);
    LegacySendToLnk := ExpandConstant('{userappdata}\Microsoft\Windows\SendTo\Anyvert.lnk');
    if FileExists(LegacySendToLnk) then
      DeleteFile(LegacySendToLnk);

    AppExeLower := Lowercase(ExpandConstant('{app}\{#AppExeName}'));
    if RegQueryStringValue(HKCU, 'Software\Classes\*\shell\AnyVertoConvert\command', '', VerbCmd) then
    begin
      if Pos(AppExeLower, Lowercase(VerbCmd)) > 0 then
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\*\shell\AnyVertoConvert');
    end;
    if RegKeyExists(HKCU, 'Software\Classes\*\shell\AnyvertConvert') then
      RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\*\shell\AnyvertConvert');

    CliBinDir := ExpandConstant('{localappdata}\Anyvert\bin');
    DataDir := ExpandConstant('{localappdata}\Anyvert');

    { Remove installer-managed PATH entry if we added it }
    AddedPath := 0;
    if RegQueryDWordValue(HKCU, 'Software\AnyVerto\Installer', 'AddedCliPath', AddedPath) and (AddedPath = 1) then
      RemoveUserPathEntry(CliBinDir);

    { Preserve shared CLI and user data by default; only remove with explicit user consent }
    if not UninstallSilent then
    begin
      if FileExists(CliBinDir + '\anyverto-cli.exe') or FileExists(CliBinDir + '\anyvert-cli.exe') then
      begin
        if MsgBox('Also remove the optional AnyVerto CLI tool (anyverto-cli.exe)?' + #13#10 +
                  'Choose No if you use the CLI or a Portable copy of AnyVerto.',
                  mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
        begin
          DeleteFile(CliBinDir + '\anyverto-cli.exe');
          DeleteFile(CliBinDir + '\anyvert-cli.exe');
          RemoveDir(CliBinDir);
          RemoveUserPathEntry(CliBinDir);
        end;
      end;

      if DirExists(DataDir) then
      begin
        if MsgBox('Do you want to remove all saved AnyVerto settings, history, and logs (complete cleanup)?' + #13#10 +
                  'Choose No (recommended) to keep your data for future installations.',
                  mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
        begin
          DeleteFile(DataDir + '\settings.json');
          DeleteFile(DataDir + '\settings.json.corrupt');
          DeleteFile(DataDir + '\history.json');
          DeleteFile(DataDir + '\history.json.corrupt');
          DeleteFile(DataDir + '\session.json');
          DeleteFile(DataDir + '\session.json.corrupt');
          DelTree(DataDir + '\logs', True, True, True);
          RemoveDir(DataDir);
        end;
      end;
    end;
  end;
end;
