# Build a candidate matching the existing Store identity (never submits it).
[CmdletBinding()]
param([string]$Executable, [string]$ThumbnailDll)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root 'dist'
if (-not $Executable) { $Executable = Join-Path $root 'runtime/pdfnorris.exe' }
if (-not $ThumbnailDll) { $ThumbnailDll = Join-Path $root 'target/shell/PDFnorrisThumbnail.dll' }
$exe = (Resolve-Path -LiteralPath $Executable).Path
$dll = (Resolve-Path -LiteralPath $ThumbnailDll).Path
if ((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne '1.0.28') { throw 'Unexpected executable version' }
& python (Join-Path $PSScriptRoot 'verify_executable_icon.py') $exe
if ($LASTEXITCODE) { throw 'The packaged executable icon is not the committed ICO.' }
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/makeappx.exe" | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $sdk) { throw 'MakeAppx not found' }
$makePri = Join-Path $sdk.DirectoryName 'makepri.exe'
if (-not (Test-Path -LiteralPath $makePri)) { throw 'MakePri not found' }
$stage = Join-Path ([System.IO.Path]::GetTempPath()) ('pdfnorris-v128-store-' + [guid]::NewGuid().ToString('N'))
$payload = Join-Path $stage 'payload'
$check = Join-Path $stage 'validated'
New-Item -ItemType Directory -Force -Path (Join-Path $payload 'App'),(Join-Path $payload 'StoreAssets'),$dist | Out-Null
Copy-Item -LiteralPath $exe -Destination (Join-Path $payload 'App/PDFnorris.exe')
Copy-Item -LiteralPath $dll -Destination (Join-Path $payload 'App/PDFnorrisThumbnail.dll')
Copy-Item -LiteralPath (Join-Path $root 'licenses/LICENCES.txt') -Destination (Join-Path $payload 'App/LICENCES.txt')
Add-Type -AssemblyName System.Drawing
$source = [System.Drawing.Image]::FromFile((Join-Path $root 'assets/pdfnorris.png'))
try {
    if ($source.Width -ne $source.Height) { throw 'Expected square brand asset' }
    $logos = [ordered]@{'Logo44'=44; 'Logo50'=50; 'Logo150'=150; 'Logo44.scale-200'=88; 'Logo44.scale-400'=176; 'Logo150.scale-200'=300; 'Logo150.scale-400'=600}
    foreach ($size in 16,20,24,30,32,36,40,44,48,60,64,72,80,96,256) {
        $logos["Logo44.targetsize-${size}_altform-unplated"] = $size
    }
    foreach ($name in $logos.Keys) {
        $size = $logos[$name]
        $thumbnail = [System.Drawing.Bitmap]::new($size,$size,[System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $graphics = [System.Drawing.Graphics]::FromImage($thumbnail)
        try {
            $graphics.Clear([System.Drawing.Color]::Transparent)
            $graphics.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceCopy
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.DrawImage($source,0,0,$size,$size)
            $thumbnail.Save((Join-Path $payload "StoreAssets/$name.png"),[System.Drawing.Imaging.ImageFormat]::Png)
        } finally { $graphics.Dispose(); $thumbnail.Dispose() }
    }
} finally { $source.Dispose() }
# Same manifest from the validated Store V1.27 package. Only version changes.
$manifest = @'
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10" xmlns:desktop2="http://schemas.microsoft.com/appx/manifest/desktop/windows10/2" xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities" xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10" xmlns:uap3="http://schemas.microsoft.com/appx/manifest/uap/windows10/3" IgnorableNamespaces="uap uap3 desktop2 rescap com" xmlns:mp="http://schemas.microsoft.com/appx/2014/phone/manifest" xmlns:com="http://schemas.microsoft.com/appx/manifest/com/windows10">
  <Identity Name="JossTice.PDFnorris" Publisher="CN=2728E0D5-AEAA-431C-B6C2-77D70B4C34FB" Version="1.0.28.0" ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>PDFnorris</DisplayName>
    <PublisherDisplayName>JossTice</PublisherDisplayName>
    <Description>Modifier et organiser des PDF.</Description>
    <Logo>StoreAssets\Logo50.png</Logo>
  </Properties>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0" />
  </Dependencies>
  <Resources>
    <Resource Language="fr-FR" />
    <Resource Language="en-US" />
    <Resource Language="es-ES" />
    <Resource Language="it-IT" />
    <Resource Language="de-DE" />
  </Resources>
  <Applications>
    <Application Id="App" Executable="App\PDFnorris.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="PDFnorris" Description="Modifier et organiser des PDF." BackgroundColor="transparent" Square150x150Logo="StoreAssets\Logo150.png" Square44x44Logo="StoreAssets\Logo44.png" />
      <Extensions>
        <uap:Extension Category="windows.fileTypeAssociation">
          <uap3:FileTypeAssociation Name="pdf" Parameters="&quot;%1&quot;" MultiSelectModel="Single">
            <uap:SupportedFileTypes>
              <uap:FileType>.pdf</uap:FileType>
            </uap:SupportedFileTypes>
            <desktop2:ThumbnailHandler Clsid="E395501A-68B4-4595-8C70-9C7DC3492D71" />
          </uap3:FileTypeAssociation>
        </uap:Extension>
        <com:Extension Category="windows.comServer">
          <com:ComServer>
            <com:SurrogateServer DisplayName="PDFnorris Thumbnail Provider">
              <com:Class Id="E395501A-68B4-4595-8C70-9C7DC3492D71" Path="App\PDFnorrisThumbnail.dll" ThreadingModel="STA" />
            </com:SurrogateServer>
          </com:ComServer>
        </com:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Capabilities>
    <rescap:Capability Name="runFullTrust" />
  </Capabilities>
  <mp:PhoneIdentity PhoneProductId="a9c07eaa-dec1-4987-afeb-e0e8b430a2ca" PhonePublisherId="5f5f58f9-cc5c-427e-a6eb-e7e7db0b940f" />
</Package>
'@
[IO.File]::WriteAllText((Join-Path $payload 'AppxManifest.xml'),$manifest,[Text.UTF8Encoding]::new($false))
$priConfig = Join-Path $stage 'priconfig.xml'
& $makePri createconfig /cf $priConfig /dq fr-FR
if ($LASTEXITCODE) { throw 'MakePri createconfig failed' }
[xml]$settings = Get-Content -LiteralPath $priConfig -Raw
$packaging = $settings.SelectSingleNode('/resources/packaging')
if ($packaging) { [void]$packaging.ParentNode.RemoveChild($packaging) }
$settings.Save($priConfig)
& $makePri new /pr $payload /cf $priConfig /of (Join-Path $payload 'resources.pri')
if ($LASTEXITCODE) { throw 'MakePri indexing failed' }
$name = 'PDFnorris-1.0.28.0-store-candidate.msix'
$out = Join-Path $dist $name
if (Test-Path -LiteralPath $out) { throw 'Refusing to overwrite an existing Store candidate' }
& $sdk.FullName pack /d $payload /p $out /h SHA256
if ($LASTEXITCODE) { throw 'MakeAppx rejected candidate' }
& $sdk.FullName unpack /p $out /d $check /o
if ($LASTEXITCODE) { throw 'MakeAppx unpack validation failed' }
[xml]$m = Get-Content -LiteralPath (Join-Path $check 'AppxManifest.xml') -Raw
if ($m.Package.Identity.Name -ne 'JossTice.PDFnorris' -or $m.Package.Identity.Version -ne '1.0.28.0' -or $m.Package.Identity.ProcessorArchitecture -ne 'x64' -or $m.Package.Identity.Publisher -ne 'CN=2728E0D5-AEAA-431C-B6C2-77D70B4C34FB') { throw 'Unexpected package identity' }
$raw = Get-Content -LiteralPath (Join-Path $check 'AppxManifest.xml') -Raw
if ($raw -notmatch 'FileTypeAssociation' -or $raw -notmatch '\.pdf' -or $raw -notmatch 'E395501A-68B4-4595-8C70-9C7DC3492D71') { throw 'Missing existing PDF integration' }
$expected = @('App/PDFnorris.exe','App/LICENCES.txt','App/PDFnorrisThumbnail.dll','resources.pri') + @($logos.Keys | ForEach-Object {"StoreAssets/$_.png"})
foreach ($f in $expected) {
    $reference = (Get-FileHash -LiteralPath (Join-Path $payload $f)).Hash
    if ((Get-FileHash -LiteralPath (Join-Path $check $f)).Hash -ne $reference) { throw "Packaged file differs: $f" }
}
"$((Get-FileHash -LiteralPath $out).Hash.ToLowerInvariant())  $name" | Set-Content -LiteralPath (Join-Path $dist 'STORE-SHA256SUMS.txt') -Encoding ascii
Write-Host "Candidate validated: $out"
