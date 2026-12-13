; GitSurf Browser — instalator Inno Setup 6
; Kompilacja: iscc installer.iss   (wymaga Inno Setup 6.x)

#define MyAppName "GitSurf Browser"
#define MyAppVersion "0.4.2"
#define MyAppExeName "gitsurf.exe"

[Setup]
AppId={{7E4A1C92-3B5D-4F8E-9A6C-2D1B8E5F7A3C}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher=GitSurf
DefaultDirName={autopf}\GitSurf
DefaultGroupName=GitSurf
OutputDir=installer
OutputBaseFilename=GitSurf-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=assets\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "target\release\gitsurf.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "assets\icon.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\GitSurf Browser"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Odinstaluj GitSurf"; Filename: "{uninstallexe}"
Name: "{autodesktop}\GitSurf Browser"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent

[Code]
{ Rejestracja GitSurf jako kandydata na domyślną przeglądarkę (HKCU).
  Odpowiednik register_url_protocols() z src/main.rs — tutaj działa,
  bo proces instalatora nie jest spakowany (MSIX wirtualizuje HKCU). }
procedure RegisterBrowser;
var
  Exe, Icon, OpenCmd: String;
begin
  Exe := ExpandConstant('{app}\{#MyAppExeName}');
  Icon := '"' + Exe + '",0';
  OpenCmd := '"' + Exe + '" "%1"';

  RegWriteStringValue(HKCU, 'Software\Classes\GitSurf', '', 'URL:GitSurf Protocol');
  RegWriteStringValue(HKCU, 'Software\Classes\GitSurf', 'URL Protocol', '');
  RegWriteStringValue(HKCU, 'Software\Classes\GitSurf', 'DisplayName', 'GitSurf Browser');
  RegWriteStringValue(HKCU, 'Software\Classes\GitSurf', 'DefaultIcon', Icon);
  RegWriteStringValue(HKCU, 'Software\Classes\GitSurf\shell\open\command', '', OpenCmd);

  RegWriteStringValue(HKCU, 'Software\Classes\GitSurfHTML', '', 'GitSurfHTML Document');
  RegWriteStringValue(HKCU, 'Software\Classes\GitSurfHTML', 'FriendlyTypeName', 'GitSurf HTML Document');
  RegWriteStringValue(HKCU, 'Software\Classes\GitSurfHTML', 'DefaultIcon', Icon);
  RegWriteStringValue(HKCU, 'Software\Classes\GitSurfHTML\shell\open\command', '', OpenCmd);

  { Wzorzec Default Programs (Win10/11) — bez tego Settings nie pokazuje aplikacji. }
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities', 'ApplicationName', 'GitSurf Browser');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities', 'ApplicationDescription', 'Przeglądarka internetowa GitSurf');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\UrlAssociations', 'http', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\UrlAssociations', 'https', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.htm', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.html', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.shtml', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.xhtml', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.pdf', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.txt', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.svg', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.md', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\FileAssociations', '.json', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\GitSurf\Capabilities\Startmenu', 'StartMenuInternet', 'gitsurf.exe');

  { Stary wzorzec (StartMenuInternet) — dla "Otwórz za pomocą". }
  RegWriteStringValue(HKCU, 'Software\Clients\StartMenuInternet\GitSurf', '', 'GitSurf Browser');
  RegWriteStringValue(HKCU, 'Software\Clients\StartMenuInternet\GitSurf\Capabilities', 'ApplicationName', 'GitSurf Browser');
  RegWriteStringValue(HKCU, 'Software\Clients\StartMenuInternet\GitSurf\Capabilities', 'ApplicationDescription', 'Przeglądarka internetowa GitSurf');
  RegWriteStringValue(HKCU, 'Software\Clients\StartMenuInternet\GitSurf\Capabilities\URL Protocols', 'http', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\Clients\StartMenuInternet\GitSurf\Capabilities\URL Protocols', 'https', 'GitSurfHTML');
  RegWriteStringValue(HKCU, 'Software\RegisteredApplications', 'GitSurf', 'Software\GitSurf\Capabilities');
end;

procedure UnregisterBrowser;
begin
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\GitSurf');
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\GitSurfHTML');
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\GitSurf');
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Clients\StartMenuInternet\GitSurf');
  RegDeleteValue(HKCU, 'Software\RegisteredApplications', 'GitSurf');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    RegisterBrowser;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    UnregisterBrowser;
end;

function InitializeSetup(): Boolean;
begin
  Result := True;
end;
