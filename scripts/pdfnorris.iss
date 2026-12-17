; Offline, per-user Windows installer.
#ifndef AppVersion
  #error AppVersion must be supplied by package-setup.ps1
#endif
#ifndef AppExecutable
  #define AppExecutable "..\runtime\pdfnorris.exe"
#endif
#define ThumbnailClsid "{E395501A-68B4-4595-8C70-9C7DC3492D71}"
#ifndef ThumbnailDll
  #error ThumbnailDll must be supplied by package-setup.ps1
#endif
[Setup]
ChangesAssociations=yes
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

Source: "{#ThumbnailDll}"; DestDir: {app}; DestName: PDFnorrisThumbnail.dll; Flags: ignoreversion restartreplace; Check: IsX64

[Registry]
Root: HKCU64; Subkey: "Software\Classes\CLSID\{{#ThumbnailClsid}\InprocServer32"; ValueType: string; ValueData: "{app}\PDFnorrisThumbnail.dll"; Flags: uninsdeletekey; Check: InstallThumbnails
Root: HKCU64; Subkey: "Software\Classes\CLSID\{{#ThumbnailClsid}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Apartment"; Check: InstallThumbnails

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

const
  ThumbnailKey = 'Software\Classes\.pdf\shellex\{E357FCCD-A995-4576-B01F-234630154E96}';
  BackupKey = 'Software\Ergonatus\PDFnorris\Thumbnail';
  ThumbnailClsid = '{#ThumbnailClsid}';

function InstallThumbnails: Boolean;
begin
  Result := IsX64 and not IsSmokeTest;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Previous: String;
begin
  if (CurStep <> ssPostInstall) or not InstallThumbnails then exit;
  if RegQueryStringValue(HKCU64, ThumbnailKey, '', Previous) then begin
    if CompareText(Previous, ThumbnailClsid) = 0 then exit;
    if not RegWriteStringValue(HKCU64, BackupKey, 'Previous', Previous) then exit;
  end else
    RegDeleteValue(HKCU64, BackupKey, 'Previous');
  if not RegWriteStringValue(HKCU64, ThumbnailKey, '', ThumbnailClsid) then
    Log('Could not register PDFnorris thumbnail provider');
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Current, Previous: String;
begin
  if (CurUninstallStep <> usUninstall) or not IsX64 then exit;
  if RegQueryStringValue(HKCU64, ThumbnailKey, '', Current) and
     (CompareText(Current, ThumbnailClsid) = 0) then begin
    if RegQueryStringValue(HKCU64, BackupKey, 'Previous', Previous) then
      RegWriteStringValue(HKCU64, ThumbnailKey, '', Previous)
    else
      RegDeleteValue(HKCU64, ThumbnailKey, '');
  end;
  RegDeleteValue(HKCU64, BackupKey, 'Previous');
  RegDeleteKeyIfEmpty(HKCU64, BackupKey);
end;