; Offline, per-user Windows installer. Only the EXE and the consolidated legal file.
#ifndef AppVersion
  #error AppVersion must be supplied by package-setup.ps1
#endif
#ifndef AppExecutable
  #define AppExecutable "..\runtime\pdfnorris.exe"
#endif
[Setup]
AppId={{C37B4976-A267-4A3F-A19B-7BD916526746}
AppName=PDFnorris
AppVerName=PDFnorris {#AppVersion}
AppVersion={#AppVersion}
AppPublisher=Ergonatus
AppCopyright=Ergonatus
DefaultDirName={localappdata}\Programs\Ergonatus\PDFnorris
DefaultGroupName=Ergonatus
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.10240
OutputDir=..\dist
OutputBaseFilename=PDFnorris-{#AppVersion}-Setup
SetupIconFile=..\assets\pdfnorris.ico
UninstallDisplayIcon={app}\PDFnorris.exe
UninstallDisplayName=PDFnorris
CreateUninstallRegKey=not IsSmokeTest
WizardStyle=modern
DisableProgramGroupPage=yes
DisableWelcomePage=no
Compression=lzma2/max
SolidCompression=yes
CloseApplications=no
RestartApplications=no
SetupLogging=yes
VersionInfoVersion={#AppVersion}
VersionInfoDescription=Installation de PDFnorris

[Languages]
Name: french; MessagesFile: compiler:Languages\French.isl
Name: english; MessagesFile: compiler:Default.isl
Name: spanish; MessagesFile: compiler:Languages\Spanish.isl
Name: italian; MessagesFile: compiler:Languages\Italian.isl
Name: german; MessagesFile: compiler:Languages\German.isl

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked; Check: not IsSmokeTest

[Files]
Source: "{#AppExecutable}"; DestDir: {app}; DestName: PDFnorris.exe; Flags: ignoreversion
Source: ..\licenses\LICENCES.txt; DestDir: {app}; Flags: ignoreversion

[Icons]
Name: {userprograms}\Ergonatus\PDFnorris; Filename: {app}\PDFnorris.exe; IconFilename: {app}\PDFnorris.exe; IconIndex: 0; WorkingDir: {app}; Check: not IsSmokeTest
Name: {userdesktop}\PDFnorris; Filename: {app}\PDFnorris.exe; IconFilename: {app}\PDFnorris.exe; IconIndex: 0; WorkingDir: {app}; Tasks: desktopicon; Check: not IsSmokeTest

[Run]
Filename: {app}\PDFnorris.exe; Description: "{cm:LaunchProgram,PDFnorris}"; Flags: nowait postinstall skipifsilent

[Code]
function IsSmokeTest: Boolean;
begin
  Result := ExpandConstant('{param:TESTINSTALL|0}') = '1';
end;
