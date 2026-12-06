#requires -Version 5.1
[CmdletBinding()]
param(
    [string]$Executable = '',
    [Parameter(Mandatory = $true)][string]$OutputDirectory,
    [switch]$Preflight,
    [switch]$AllowSmokeOnly
)

# Run in a fresh Windows desktop/VM, not someone's everyday session.
# Captures are cropped to the synthetic test app window; no desktop dump or UI tree is saved.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows is required.' }
if ([System.Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA') {
    throw 'Start Windows PowerShell with -STA.'
}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class StoreLocalWin {
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern IntPtr GetThreadDesktop(uint threadId);
    [DllImport("user32.dll", SetLastError=true)] public static extern IntPtr OpenInputDesktop(uint f, bool inherit, uint access);
    [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern bool GetUserObjectInformation(IntPtr handle,int index,StringBuilder buffer,int len,out int needed);
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd,out Rect rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd,ref Point point);
    [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr hwnd,uint flags);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr extra);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr hwnd,StringBuilder name,int max);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd,out uint pid);

    public static string DesktopName(IntPtr desktop) {
        if(desktop == IntPtr.Zero) return "";
        StringBuilder text = new StringBuilder(128);
        int needed;
        return GetUserObjectInformation(desktop,2,text,256,out needed) ? text.ToString() : "";
    }
    public static string WindowClass(IntPtr hwnd) {
        StringBuilder text = new StringBuilder(256);
        return GetClassName(hwnd,text,256) > 0 ? text.ToString() : "";
    }
    public static uint WindowPid(IntPtr hwnd) {
        uint pid;
        GetWindowThreadProcessId(hwnd,out pid);
        return pid;
    }
    public static bool WindowAt(IntPtr hwnd,int x,int y) {
        Point p = new Point { X=x, Y=y };
        return GetAncestor(WindowFromPoint(p),2) == hwnd;
    }
}
'@
[void][StoreLocalWin]::SetProcessDpiAwarenessContext([IntPtr](-4))
[void][StoreLocalWin]::SetThreadDpiAwarenessContext([IntPtr](-4))
Add-Type -AssemblyName System.Drawing, System.Windows.Forms, UIAutomationTypes, UIAutomationClient

$OutputDirectory = [IO.Path]::GetFullPath($OutputDirectory)
[void][IO.Directory]::CreateDirectory($OutputDirectory)
$reportPath = Join-Path $OutputDirectory 'result.json'
$report = [ordered]@{
    status = 'running'
    mode = if ($Preflight) { 'preflight' } else { 'native-windows-ui-smoke' }
    commit = $env:GITHUB_SHA
    executableSHA256 = $null
    sessionId = [Diagnostics.Process]::GetCurrentProcess().SessionId
    inputDesktopUsable = $false
    primaryPixels = @()
    captures = @()
    smoke = [ordered]@{}
    reason = $null
}

function Save-Report {
    $report | ConvertTo-Json -Depth 7 | Set-Content -LiteralPath $reportPath -Encoding UTF8
}
function Wait-For([string]$What, [scriptblock]$Probe, [int]$Seconds = 25) {
    $deadline = [DateTime]::UtcNow.AddSeconds($Seconds)
    do {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 200
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timeout: $What"
}
function Get-AppHandle([Diagnostics.Process]$Process) {
    $Process.Refresh()
    if ($Process.HasExited) { throw "PDFnorris exited unexpectedly ($($Process.ExitCode))." }
    $hwnd = $Process.MainWindowHandle
    if ($hwnd -ne [IntPtr]::Zero -and [StoreLocalWin]::IsWindowVisible($hwnd)) { return $hwnd }
}
function Set-Foreground([IntPtr]$Hwnd, [int]$ProcessId) {
    if ([StoreLocalWin]::GetForegroundWindow() -ne $Hwnd) {
        [void][StoreLocalWin]::SetForegroundWindow($Hwnd)
        if ([StoreLocalWin]::GetForegroundWindow() -ne $Hwnd) {
            $shell = New-Object -ComObject WScript.Shell
            try { [void]$shell.AppActivate($ProcessId) }
            finally { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($shell) }
        }
    }
    [void](Wait-For 'PDFnorris foreground window' { [StoreLocalWin]::GetForegroundWindow() -eq $Hwnd } 8)
}
function Find-Named([IntPtr]$Hwnd, [string]$Name, [switch]$Button) {
    try {
        $node = [System.Windows.Automation.AutomationElement]::FromHandle($Hwnd)
        $nameCondition = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
        if ($Button) {
            $typeCondition = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
            $nameCondition = New-Object System.Windows.Automation.AndCondition($nameCondition, $typeCondition)
        }
        foreach ($candidate in $node.FindAll([System.Windows.Automation.TreeScope]::Descendants, $nameCondition)) {
            if (-not $candidate.Current.IsOffscreen) { return $candidate }
        }
    }
    catch [System.Windows.Automation.ElementNotAvailableException] { return }
}
function Invoke-AppButton([IntPtr]$Hwnd, [string]$Name) {
    $item = Wait-For "visible Edit tab '$Name'" { Find-Named $Hwnd $Name -Button }
    $pattern = $null
    if ($item.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) {
        $pattern.Invoke()
    } else {
        $bounds = $item.Current.BoundingRectangle
        $x = [int]($bounds.Left + $bounds.Width / 2)
        $y = [int]($bounds.Top + $bounds.Height / 2)
        if ($bounds.IsEmpty -or -not [StoreLocalWin]::WindowAt($Hwnd, $x, $y)) { throw "Edit tab cannot be clicked safely: $Name." }
        [void][StoreLocalWin]::SetCursorPos($x, $y)
        [StoreLocalWin]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
        [StoreLocalWin]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    }
}
function Find-NativeDialog([int]$ProcessId, [IntPtr]$AppWindow) {
    $hwnd = [StoreLocalWin]::GetForegroundWindow()
    if ($hwnd -ne [IntPtr]::Zero -and $hwnd -ne $AppWindow -and
        [StoreLocalWin]::WindowPid($hwnd) -eq $ProcessId -and
        [StoreLocalWin]::WindowClass($hwnd) -eq '#32770') {
        return $hwnd
    }
}
function Find-AutomationId($Root, [string]$Id, $ControlType) {
    $idCondition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    $typeCondition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)
    $condition = New-Object System.Windows.Automation.AndCondition($idCondition, $typeCondition)
    return $Root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
}
function Get-FileTypeLabels($Root) {
    $combo = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::ComboBox)
    foreach ($node in $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $combo)) {
        if ($node.Current.IsOffscreen) { continue }
        $node.Current.Name
        $value = $null
        if ($node.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$value)) {
            $value.Current.Value
        }
        $selection = $null
        if ($node.TryGetCurrentPattern([System.Windows.Automation.SelectionPattern]::Pattern, [ref]$selection)) {
            foreach ($child in $selection.Current.GetSelection()) { $child.Current.Name }
        }
        # The standard IFileDialog can expose its selected item as display text
        # rather than SelectionPattern; only inspect this dialog's combobox content.
        foreach ($child in $node.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)) {
            $child.Current.Name
        }
    }
}
function Complete-FileDialog([IntPtr]$DialogWindow, [string]$Title, [string]$Filter, [string]$FileName) {
    $dialog = [System.Windows.Automation.AutomationElement]::FromHandle($DialogWindow)
    [void](Wait-For "localized native dialog title '$Title'" { $dialog.Current.Name -ceq $Title } 12)
    [void](Wait-For "native PDF filter '$Filter'" {
        @((Get-FileTypeLabels $dialog) | Where-Object { $_ -like "*$Filter*" }).Count -gt 0
    } 12)
    $entry = Wait-For 'native File name input' {
        foreach ($id in '1001','1148') {
            $candidate = Find-AutomationId $dialog $id ([System.Windows.Automation.ControlType]::Edit)
            if ($null -ne $candidate -and -not $candidate.Current.IsOffscreen) { return $candidate }
        }
        $parent = Find-AutomationId $dialog '1148' ([System.Windows.Automation.ControlType]::ComboBox)
        if ($null -ne $parent) {
            $edit = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Edit)
            return $parent.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $edit)
        }
    } 12
    $value = $null
    if (-not $entry.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$value)) {
        throw 'No writable UI Automation value for the native File name input.'
    }
    $value.SetValue($FileName)
    $ok = Wait-For 'native Open/Save button' {
        Find-AutomationId $dialog '1' ([System.Windows.Automation.ControlType]::Button)
    } 8
    $invoke = $null
    if (-not $ok.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$invoke)) {
        throw 'Native Open/Save button cannot be invoked.'
    }
    $invoke.Invoke()
}
function Save-AppPng([IntPtr]$Window, [string]$Path) {
    if ([StoreLocalWin]::GetForegroundWindow() -ne $Window -or [StoreLocalWin]::IsIconic($Window)) {
        throw 'Cannot capture: app is not the visible foreground window.'
    }
    $rect = New-Object StoreLocalWin+Rect
    $origin = New-Object StoreLocalWin+Point
    if (-not [StoreLocalWin]::GetClientRect($Window, [ref]$rect) -or
        -not [StoreLocalWin]::ClientToScreen($Window, [ref]$origin)) { throw 'Could not locate app pixels.' }
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    if ($width -lt 1366 -or $height -lt 768) { throw "App client area is only ${width}x${height}; no image was upscaled." }
    $screen = [System.Windows.Forms.Screen]::FromHandle($Window).Bounds
    $client = [System.Drawing.Rectangle]::new($origin.X, $origin.Y, $width, $height)
    if (-not $screen.Contains($client)) { throw 'App client rectangle is not wholly on one visible display.' }
    for ($y = 4; $y -lt $height; $y += [Math]::Max(1, [int](($height - 9) / 4))) {
        for ($x = 4; $x -lt $width; $x += [Math]::Max(1, [int](($width - 9) / 4))) {
            if (-not [StoreLocalWin]::WindowAt($Window, ($origin.X + $x), ($origin.Y + $y))) {
                throw 'App appears occluded. No desktop image was saved.'
            }
        }
    }
    $image = [System.Drawing.Bitmap]::new($width, $height, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    try {
        $graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, $client.Size, [System.Drawing.CopyPixelOperation]::SourceCopy)
        if ([StoreLocalWin]::GetForegroundWindow() -ne $Window) { throw 'App lost foreground during capture; dropped image.' }
        $colors = [Collections.Generic.HashSet[int]]::new()
        for ($y = 5; $y -lt $height; $y += 13) {
            for ($x = 5; $x -lt $width; $x += 13) {
                [void]$colors.Add($image.GetPixel($x, $y).ToArgb())
            }
        }
        if ($colors.Count -lt 20) { throw "Framebuffer appears blank or unrendered ($($colors.Count) sampled colors); no PNG was accepted." }
        $image.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
        return [ordered]@{ file = [IO.Path]::GetFileName($Path); width = $width; height = $height
            paletteSample = $colors.Count; sha256 = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }
    }
    finally { $graphics.Dispose(); $image.Dispose() }
}

$working = $null
$stagedCaptures = @()
$originalLocalAppData = $env:LOCALAPPDATA
try {
    $interactive = [StoreLocalWin]::OpenInputDesktop(0, $false, 1)
    if ($interactive -ne [IntPtr]::Zero) {
        try {
            $activeName = [StoreLocalWin]::DesktopName($interactive)
            $threadName = [StoreLocalWin]::DesktopName([StoreLocalWin]::GetThreadDesktop([StoreLocalWin]::GetCurrentThreadId()))
            $report.inputDesktopUsable = $activeName -eq 'Default' -and $activeName -eq $threadName -and $report.sessionId -ne 0
        }
        finally { [void][StoreLocalWin]::CloseDesktop($interactive) }
    }
    $report.primaryPixels = @([StoreLocalWin]::GetSystemMetrics(0), [StoreLocalWin]::GetSystemMetrics(1))
    if (-not $report.inputDesktopUsable) {
        throw 'No unlocked interactive Windows input desktop in this job. Use a clean interactive Windows desktop runner or clean VM, not a service/session 0.'
    }
    $canCapture = $report.primaryPixels[0] -ge 1366 -and $report.primaryPixels[1] -ge 768
    if ($Preflight) {
        $report.status = 'interactive-desktop-detected'
        if (-not $canCapture) { $report.reason = 'Primary desktop is below the screenshot minimum; native-dialog smoke can still be attempted.' }
        return
    }

    $Executable = (Resolve-Path -LiteralPath $Executable).Path
    $report.executableSHA256 = (Get-FileHash -LiteralPath $Executable -Algorithm SHA256).Hash
    $working = Join-Path ([IO.Path]::GetTempPath()) ('pdfnorris-store-' + [Guid]::NewGuid().ToString('N'))
    [void][IO.Directory]::CreateDirectory($working)
    & python (Join-Path $PSScriptRoot 'store-localization-fixture.py') $working
    if ($LASTEXITCODE -ne 0) { throw 'Could not generate the synthetic PDF fixtures.' }
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    $locales = @(
        @{ Tag = 'en-US'; Preference = 'English'; Welcome = 'Open a PDF document'; Edit = 'Edit'; Proof = 'Edit text';
           OpenTitle = 'Open a PDF document'; SaveTitle = 'Save as'; OpenFilter = 'PDF documents'; SaveFilter = 'PDF document'; Fixture = 'Sample fractions.pdf' },
        @{ Tag = 'es-ES'; Preference = 'Spanish'; Welcome = 'Abrir un documento PDF'; Edit = 'Editar'; Proof = 'Editar texto';
           OpenTitle = 'Abrir un documento PDF'; SaveTitle = 'Guardar como'; OpenFilter = 'Documentos PDF'; SaveFilter = 'Documento PDF'; Fixture = 'Fracciones de ejemplo.pdf' }
    )
    foreach ($locale in $locales) {
        $profile = Join-Path $working $locale.Tag
        $pref = Join-Path $profile 'Ergonatus/PDFnorris/language.json'
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $pref))
        [IO.File]::WriteAllText($pref, ('"' + $locale.Preference + '"'), $utf8NoBom)
        $env:LOCALAPPDATA = $profile
        $fixture = Join-Path $working $locale.Fixture
        $fixtureHash = (Get-FileHash -LiteralPath $fixture -Algorithm SHA256).Hash
        $saveCopy = Join-Path $working ("$($locale.Tag)-save-copy.pdf")
        $process = Start-Process -FilePath $Executable -WorkingDirectory $working -PassThru
        try {
            try {
                $window = Wait-For 'PDFnorris main window' { Get-AppHandle $process } 35
            } catch {
                throw "No PDFnorris Windows window. Check WGL/OpenGL support and the interactive desktop: $_"
            }
            Set-Foreground $window $process.Id
            [void](Wait-For "welcome UIA label '$($locale.Welcome)'" { Find-Named $window $locale.Welcome })
            if ($canCapture) {
                Start-Sleep -Milliseconds 800
                $stagedCaptures += (Save-AppPng $window (Join-Path $working "$($locale.Tag)-welcome.png"))
            }

            Set-Foreground $window $process.Id
            [System.Windows.Forms.SendKeys]::SendWait('^o')
            $open = Wait-For 'native Windows Open dialog (Ctrl+O)' { Find-NativeDialog $process.Id $window }
            Complete-FileDialog $open $locale.OpenTitle $locale.OpenFilter $fixture
            [void](Wait-For 'Open dialog closed' { -not [StoreLocalWin]::IsWindowVisible($open) })
            [void](Wait-For "synthetic PDF tab '$($locale.Fixture)'" { Find-Named $window $locale.Fixture -Button } 35)
            Set-Foreground $window $process.Id
            Invoke-AppButton $window $locale.Edit
            [void](Wait-For "editing UIA label '$($locale.Proof)'" { Find-Named $window $locale.Proof })
            if ($canCapture) {
                Start-Sleep -Milliseconds 1200
                $stagedCaptures += (Save-AppPng $window (Join-Path $working "$($locale.Tag)-editing.png"))
            }

            Set-Foreground $window $process.Id
            [System.Windows.Forms.SendKeys]::SendWait('^+s')
            $save = Wait-For 'native Windows Save As dialog (Ctrl+Shift+S)' { Find-NativeDialog $process.Id $window }
            Complete-FileDialog $save $locale.SaveTitle $locale.SaveFilter $saveCopy
            [void](Wait-For 'Save As dialog closed' { -not [StoreLocalWin]::IsWindowVisible($save) })
            [void](Wait-For 'saved synthetic PDF copy' { Test-Path -LiteralPath $saveCopy -PathType Leaf } 40)
            $saved = [IO.File]::ReadAllBytes($saveCopy)
            if ($saved.Length -lt 8 -or [Text.Encoding]::ASCII.GetString($saved, 0, 5) -ne '%PDF-') {
                throw 'Native Save As did not produce a PDF.'
            }
            if ((Get-FileHash -LiteralPath $fixture -Algorithm SHA256).Hash -ne $fixtureHash) {
                throw 'Save As unexpectedly modified the original synthetic fixture.'
            }
            $report.smoke[$locale.Tag] = [ordered]@{ welcome = $locale.Welcome; edit = $locale.Proof
                nativeOpen = $locale.OpenTitle; nativeOpenFilter = $locale.OpenFilter
                nativeSaveAs = $locale.SaveTitle; nativeSaveFilter = $locale.SaveFilter; copyBytes = $saved.Length }
        }
        finally {
            $process.Refresh()
            if (-not $process.HasExited) {
                [void]$process.CloseMainWindow()
                if (-not $process.WaitForExit(3000)) { Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue }
            }
            $process.Dispose()
            $env:LOCALAPPDATA = $originalLocalAppData
        }
    }

    if ($canCapture) {
        if ($stagedCaptures.Count -ne 4 -or @($stagedCaptures.sha256 | Sort-Object -Unique).Count -ne 4) {
            throw 'The four genuine captures were not all distinct; refusing to publish PNG evidence.'
        }
        foreach ($capture in $stagedCaptures) {
            Copy-Item -LiteralPath (Join-Path $working $capture.file) -Destination (Join-Path $OutputDirectory $capture.file)
        }
        $report.captures = $stagedCaptures
        $report.status = 'native-smoke-and-4-pngs'
    } else {
        $report.status = 'native-smoke-only'
        $report.reason = "Native dialogs passed. Primary desktop is $($report.primaryPixels -join 'x'); screenshots require a visible window of at least 1366x768, ideally a 1920x1080 desktop."
        if (-not $AllowSmokeOnly) { throw $report.reason }
    }
}
catch {
    if ($report.status -ne 'native-smoke-only') { $report.status = 'not-verified' }
    $report.reason = $_.Exception.Message
    throw
}
finally {
    if ($working -and (Test-Path -LiteralPath $working)) {
        Remove-Item -LiteralPath $working -Recurse -Force -ErrorAction SilentlyContinue
    }
    $env:LOCALAPPDATA = $originalLocalAppData
    Save-Report
}
