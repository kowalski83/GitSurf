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
function InitializeSetup(): Boolean;
begin
  Result := True;
end;
