#requires -Version 5.1
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [Parameter(Mandatory = $true)][string]$EvidenceDirectory,
    [Parameter(Mandatory = $true)][string]$OutputDirectory,
    [ValidatePattern('^\d+\.\d+\.\d+\.0$')][string]$Version = '1.0.12.0'
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
# IMPORTANT: no Partner Center access here. Verify this version is higher than
# the latest accepted MSIX for this exact identity before using the candidate.
$executablePath = (Resolve-Path -LiteralPath $Executable).Path
$expectedExeVersion = $Version.Substring(0, $Version.Length - 2)
if ((Get-Item -LiteralPath $executablePath).VersionInfo.ProductVersion -ne $expectedExeVersion) {
    throw "The tested release executable does not report version $expectedExeVersion. Update the project's release version before building this MSIX."
}

$evidence = Get-Content -LiteralPath (Join-Path $EvidenceDirectory 'result.json') -Raw | ConvertFrom-Json
$exeHash = (Get-FileHash -LiteralPath $executablePath -Algorithm SHA256).Hash
if ($evidence.status -ne 'native-smoke-and-4-pngs' -or
    $evidence.executableSHA256 -ne $exeHash -or @($evidence.captures).Count -ne 4 -or
    $null -eq $evidence.smoke.'en-US' -or $null -eq $evidence.smoke.'es-ES') {
    throw 'Refusing to build the candidate without both locales, four real screenshots and matching executable evidence.'
}
$expectedPngs = @('en-US-welcome.png', 'en-US-editing.png', 'es-ES-welcome.png', 'es-ES-editing.png')
$pngs = @($evidence.captures.file | Sort-Object -Unique)
if (@(Compare-Object @($expectedPngs | Sort-Object) $pngs).Count -ne 0) { throw 'Unexpected evidence filenames.' }
foreach ($capture in $evidence.captures) {
    $png = Join-Path $EvidenceDirectory $capture.file
    if ($capture.width -lt 1366 -or $capture.height -lt 768 -or
        (Get-FileHash -LiteralPath $png -Algorithm SHA256).Hash -ne $capture.sha256) {
        throw "Evidence screenshot absent, invalid or changed: $($capture.file)"
    }
}

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/makeappx.exe" |
    Sort-Object FullName -Descending | Select-Object -First 1
if (-not $sdk) { throw 'Cannot find MakeAppx in the installed Windows SDK.' }
$makePri = Join-Path $sdk.DirectoryName 'makepri.exe'
if (-not (Test-Path -LiteralPath $makePri)) { throw 'Cannot find MakePri in the installed Windows SDK.' }
Add-Type -AssemblyName System.Drawing, System.IO.Compression.FileSystem
$root = Split-Path -Parent $PSScriptRoot
$license = Join-Path $root 'licenses/LICENCES.txt'
$stage = Join-Path ([IO.Path]::GetTempPath()) ('pdfnorris-store-pack-' + [Guid]::NewGuid().ToString('N'))
$stagedResult = Join-Path ([IO.Path]::GetTempPath()) ('pdfnorris-store-' + [Guid]::NewGuid().ToString('N') + '.msix')
$utf8 = New-Object System.Text.UTF8Encoding($false)
$publisher = 'CN=2728E0D5-AEAA-431C-B6C2-77D70B4C34FB'
$identity = 'JossTice.PDFnorris'
try {
    [void][IO.Directory]::CreateDirectory((Join-Path $stage 'App'))
    [void][IO.Directory]::CreateDirectory((Join-Path $stage 'StoreAssets'))
    Copy-Item -LiteralPath $executablePath -Destination (Join-Path $stage 'App/PDFnorris.exe')
    Copy-Item -LiteralPath $license -Destination (Join-Path $stage 'App/LICENCES.txt')
    $image = [System.Drawing.Image]::FromFile((Join-Path $root 'assets/pdfnorris.png'))
    try {
        $logos = [ordered]@{'Logo44'=44; 'Logo50'=50; 'Logo150'=150;
            'Logo44.scale-200'=88; 'Logo44.scale-400'=176;
            'Logo150.scale-200'=300; 'Logo150.scale-400'=600}
        foreach ($size in 16, 20, 24, 30, 32, 36, 40, 44, 48, 60, 64, 72, 80, 96, 256) {
            $logos["Logo44.targetsize-${size}_altform-unplated"] = $size
        }
        foreach ($name in $logos.Keys) {
            $size = $logos[$name]
            $thumbnail = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
            $graphics = [System.Drawing.Graphics]::FromImage($thumbnail)
            try {
                $graphics.Clear([System.Drawing.Color]::Transparent)
                $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $scale = [Math]::Min($size / $image.Width, $size / $image.Height)
                $width = [int]($scale * $image.Width)
                $height = [int]($scale * $image.Height)
                $graphics.DrawImage($image, [int](($size - $width) / 2), [int](($size - $height) / 2), $width, $height)
                $thumbnail.Save((Join-Path $stage "StoreAssets/$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
            } finally { $graphics.Dispose(); $thumbnail.Dispose() }
        }
    } finally { $image.Dispose() }
    $manifest = @"
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
         xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
         xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
         IgnorableNamespaces="uap rescap">
  <Identity Name="$identity" Publisher="$publisher" Version="$Version" ProcessorArchitecture="x64"/>
  <Properties><DisplayName>PDFnorris</DisplayName><PublisherDisplayName>JossTice</PublisherDisplayName><Description>Annotate, edit and organize PDFs on Windows.</Description><Logo>StoreAssets\Logo50.png</Logo></Properties>
  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
  <Resources><Resource Language="fr-FR"/><Resource Language="en-US"/><Resource Language="es-ES"/></Resources>
  <Applications>
    <Application Id="App" Executable="App\PDFnorris.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="PDFnorris" Description="Annotate, edit and organize PDFs on Windows." BackgroundColor="transparent" Square150x150Logo="StoreAssets\Logo150.png" Square44x44Logo="StoreAssets\Logo44.png"/>
    </Application>
  </Applications>
  <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
"@
    [IO.File]::WriteAllText((Join-Path $stage 'AppxManifest.xml'), $manifest, $utf8)
    $priConfig = Join-Path $stage 'priconfig.xml'
    & $makePri createconfig /cf $priConfig /dq fr-FR
    if ($LASTEXITCODE) { throw "MakePri createconfig failed ($LASTEXITCODE)." }
    # This is a standalone MSIX, so keep all display scales in its main resource index.
    [xml]$priSettings = Get-Content -LiteralPath $priConfig -Raw
    $packaging = $priSettings.SelectSingleNode('/resources/packaging')
    if ($packaging) { [void]$packaging.ParentNode.RemoveChild($packaging) }
    $priSettings.Save($priConfig)
    & $makePri new /pr $stage /cf $priConfig /of (Join-Path $stage 'resources.pri')
    if ($LASTEXITCODE) { throw "MakePri indexing failed ($LASTEXITCODE)." }
    [IO.File]::Delete($priConfig)
    & $sdk.FullName pack /d $stage /p $stagedResult /h SHA256 /no
    if ($LASTEXITCODE) { throw "MakeAppx failed ($LASTEXITCODE)." }

    $zip = [IO.Compression.ZipFile]::OpenRead($stagedResult)
    try {
        $entry = $zip.GetEntry('AppxManifest.xml')
        $reader = [IO.StreamReader]::new($entry.Open())
        try { [xml]$actual = $reader.ReadToEnd() } finally { $reader.Dispose() }
        if ($actual.Package.Identity.Name -cne $identity -or $actual.Package.Identity.Publisher -cne $publisher -or
            $actual.Package.Identity.Version -cne $Version -or $actual.Package.Identity.ProcessorArchitecture -cne 'x64' -or
            $actual.Package.Properties.PublisherDisplayName -cne 'JossTice' -or
            (@($actual.Package.Resources.Resource.Language) -join ',') -cne 'fr-FR,en-US,es-ES') {
            throw 'Unexpected store identity or languages in the actual MSIX manifest.'
        }
        $appEntry = $zip.Entries | Where-Object { $_.FullName.Replace('\','/') -ceq 'App/PDFnorris.exe' }
        foreach ($asset in @('resources.pri') + @($logos.Keys | ForEach-Object { "StoreAssets/$_.png" })) {
            if (-not ($zip.Entries | Where-Object { $_.FullName.Replace('\','/') -ceq $asset })) {
                throw "Missing indexed visual asset: $asset"
            }
        }
        $licenseEntry = $zip.Entries | Where-Object { $_.FullName.Replace('\','/') -ceq 'App/LICENCES.txt' }
        if (-not $appEntry -or -not $licenseEntry) { throw 'Missing release executable or license inventory in the MSIX.' }
        $stream = $appEntry.Open()
        $sha256 = [Security.Cryptography.SHA256]::Create()
        try {
            $packagedHash = [BitConverter]::ToString($sha256.ComputeHash($stream)).Replace('-','')
            if ($packagedHash -ne $exeHash) { throw 'MSIX does not contain the executable used for the evidence run.' }
        } finally { $stream.Dispose(); $sha256.Dispose() }
    } finally { $zip.Dispose() }
    [void][IO.Directory]::CreateDirectory($OutputDirectory)
    $name = "PDFnorris-$Version-store-candidate.msix"
    $output = Join-Path $OutputDirectory $name
    Move-Item -LiteralPath $stagedResult -Destination $output
    "$((Get-FileHash -LiteralPath $output -Algorithm SHA256).Hash.ToLowerInvariant())  $name" |
        Set-Content -LiteralPath (Join-Path $OutputDirectory 'SHA256SUMS.txt') -Encoding ascii
    [IO.File]::WriteAllText((Join-Path $OutputDirectory 'README.txt'),
        "Unsigned candidate only. Nothing was submitted to Microsoft. Confirm the latest accepted version and review runtime, localized listings and PNG evidence before submission. Tested executable SHA-256: $exeHash.", $utf8)
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    if (Test-Path -LiteralPath $stagedResult) { Remove-Item -LiteralPath $stagedResult -Force }
}
