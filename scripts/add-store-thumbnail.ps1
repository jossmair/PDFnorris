param([Parameter(Mandatory)][xml]$Manifest)
$ErrorActionPreference = 'Stop'
$app = $Manifest.Package.Applications.Application
$extensions = $app.Extensions
$association = @($extensions.Extension.FileTypeAssociation | Where-Object { $_.SupportedFileTypes.FileType -contains '.pdf' })
if ($association.Count -ne 1 -or $app.EntryPoint -ne 'Windows.FullTrustApplication') {
    throw 'Association PDF FullTrust unique requise.'
}
$desktop = 'http://schemas.microsoft.com/appx/manifest/desktop/windows10/2'
$com = 'http://schemas.microsoft.com/appx/manifest/com/windows10'
$association[0].RemoveAttribute('AllowSilentDefaultTakeOver', $desktop)
$classId = 'E395501A-68B4-4595-8C70-9C7DC3492D71'
$Manifest.Package.SetAttribute('xmlns:desktop2', $desktop)
$Manifest.Package.SetAttribute('xmlns:com', $com)
$namespaces = @($Manifest.Package.IgnorableNamespaces -split '\s+' | Where-Object { $_ })
$Manifest.Package.SetAttribute('IgnorableNamespaces', (($namespaces + 'desktop2' + 'com' | Select-Object -Unique) -join ' '))
$thumbnail = $Manifest.CreateElement('desktop2', 'ThumbnailHandler', $desktop)
$thumbnail.SetAttribute('Clsid', $classId)
[void]$association[0].AppendChild($thumbnail)
$extension = $Manifest.CreateElement('com', 'Extension', $com)
$extension.SetAttribute('Category', 'windows.comServer')
$server = $Manifest.CreateElement('com', 'ComServer', $com)
$surrogate = $Manifest.CreateElement('com', 'SurrogateServer', $com)
$surrogate.SetAttribute('DisplayName', 'PDFnorris Thumbnail Provider')
$class = $Manifest.CreateElement('com', 'Class', $com)
$class.SetAttribute('Id', $classId)
$class.SetAttribute('Path', 'App\PDFnorrisThumbnail.dll')
$class.SetAttribute('ThreadingModel', 'STA')
[void]$surrogate.AppendChild($class)
[void]$server.AppendChild($surrogate)
[void]$extension.AppendChild($server)
[void]$extensions.AppendChild($extension)
