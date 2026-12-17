param([Parameter(Mandatory)][string]$Output)
$ErrorActionPreference = 'Stop'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$vs) { throw 'MSVC x64 et le SDK Windows 10/11 sont nécessaires.' }
$environment = Join-Path $vs 'VC/Auxiliary/Build/vcvars64.bat'
$sdkRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10'
$sdk = Get-ChildItem "$sdkRoot/Include" -Directory | Sort-Object { [version]$_.Name } -Descending | Where-Object {
    (Test-Path "$($_.FullName)/cppwinrt/winrt/Windows.Data.Pdf.h") -and (Test-Path "$sdkRoot/Lib/$($_.Name)/um/x64/windowsapp.lib")
} | Select-Object -First 1
if (!$sdk) { throw 'SDK Windows avec C++/WinRT introuvable.' }
$includes = (@('um','shared','ucrt','winrt','cppwinrt') | ForEach-Object { '/I"{0}/{1}"' -f $sdk.FullName, $_ }) -join ' '
$libraries = '/LIBPATH:"{0}/Lib/{1}/um/x64" /LIBPATH:"{0}/Lib/{1}/ucrt/x64"' -f $sdkRoot, $sdk.Name
$source = (Resolve-Path "$PSScriptRoot/../shell/pdf_thumbnail.cpp").Path
$definition = (Resolve-Path "$PSScriptRoot/../shell/pdf_thumbnail.def").Path
$folder = Split-Path $Output
New-Item -ItemType Directory -Force $folder | Out-Null
Push-Location $folder
try {
    $command = 'call "{0}" && cl.exe /nologo /std:c++20 /EHsc /O2 /MT /LD /W4 /WX /wd4324 /DNOMINMAX {3} "{1}" /link {4} /OUT:"{2}" /DEF:"{5}" windowsapp.lib gdi32.lib' -f $environment, $source, $Output, $includes, $libraries, $definition
    & $env:ComSpec /d /c $command
    if ($LASTEXITCODE) { throw 'Compilation du fournisseur de miniatures impossible.' }
} finally {
    Pop-Location
}
