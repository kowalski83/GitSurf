; GitSurf Browser — instalator Inno Setup 6
; Kompilacja: iscc installer.iss   (wymaga Inno Setup 6.x)

#define MyAppName "GitSurf Browser"
#define MyAppVersion "0.3.0"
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

[Languages]
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "target\release\gitsurf.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\GitSurf Browser"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Odinstaluj GitSurf"; Filename: "{uninstallexe}"
Name: "{autodesktop}\GitSurf Browser"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent

[Code]
// Sprawdzenie WebView2 Runtime — komunikat, nie blokuje instalacji.
function InitializeSetup(): Boolean;
var
  RegKey: String;
begin
  Result := True;
  RegKey := 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  if not RegQueryStringValue(HKLM, RegKey, 'pv', '') and
     not RegQueryStringValue(HKCU, RegKey, 'pv', '') then
  begin
    if MsgBox('Nie wykryto Microsoft Edge WebView2 Runtime.' + #13#10 +
              'GitSurf wymaga go do wyświetlania stron.' + #13#10 + #13#10 +
              'Pobrać teraz? (https://developer.microsoft.com/microsoft-edge/webview2)',
              mbConfirmation, MB_YESNO) = IDYES then
      ShellExec('open', 'https://go.microsoft.com/fwlink/p/?LinkId=2124703', '', '', SW_SHOW, ewNoWait, 0);
  end;
end;
