# Does the gesture in programs that only tell their caret through UI Automation, and checks that the bar opens next
# to the field where the letter was typed. For a throwaway desktop (CI): it takes the keyboard and starts its own Enye.
#
#   pwsh -NoProfile -File scripts\caret-check.ps1 -Folder target\release -Out <folder for the screenshots>
#
# Exit code: 0 all pass, 1 a check fails. A program that this Windows does not have is skipped, and it says so.
param([Parameter(Mandatory)][string]$Folder, [Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class Desk {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int left, top, right, bottom; }
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string cls, string title);
  [DllImport("user32.dll")] static extern int GetSystemMetrics(int index);
  // Called from here because PowerShell turns a null title into an empty one, which matches nothing.
  public static IntPtr Bar() { return FindWindowW("EnyeBar", null); }
  delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, Each each, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, System.Text.StringBuilder name, int size);
  // The page of a browser inside a window: asked directly, it always answers; through the window, only sometimes.
  public static IntPtr Page(IntPtr window) {
    IntPtr page = IntPtr.Zero;
    EnumChildWindows(window, (h, l) => { var name = new System.Text.StringBuilder(64); GetClassNameW(h, name, 64); if (name.ToString() == "Chrome_RenderWidgetHostHWND") page = h; return page == IntPtr.Zero; }, IntPtr.Zero);
    return page;
  }
  public static int Width() { return GetSystemMetrics(0); }
  public static int Height() { return GetSystemMetrics(1); }
  [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  public static void Key(byte vk, bool down) { keybd_event(vk, 0, down ? 0u : 2u, UIntPtr.Zero); }
  public static void Tap(byte vk) { Key(vk, true); Thread.Sleep(30); Key(vk, false); Thread.Sleep(60); }
  public static void Chord(byte a, byte b) { Key(a, true); Tap(b); Key(a, false); }
  public static uint FrontProcess() { uint pid; GetWindowThreadProcessId(GetForegroundWindow(), out pid); return pid; }
  public static bool Front(IntPtr h) { for (int i = 0; i < 10 && GetForegroundWindow() != h; i++) { Tap(0x12); SetForegroundWindow(h); Thread.Sleep(150); } return GetForegroundWindow() == h; }
}
'@
[void][Desk]::SetProcessDpiAwarenessContext([IntPtr](-4))
New-Item -ItemType Directory -Force $Out | Out-Null
$Folder = (Resolve-Path $Folder).Path
$work = Join-Path ([IO.Path]::GetTempPath()) "enye-caret-$PID"
New-Item -ItemType Directory -Force $work, "$work\files" | Out-Null
$env:ENYE_CONFIG_DIR = $work
# The fixed place is far from every field of the test, so that a bar left there is a failure.
'{"trigger":"space","inputDelayMs":150,"sets":["es"],"gameMode":false,"atCaret":true,"position":"bottom-right","language":"en"}' | Set-Content "$work\config.json"

$UIA = [System.Windows.Automation.AutomationElement]
function Find-Elements($root, [string]$type) {
  $kind = [System.Windows.Automation.ControlType]::$type
  $root.FindAll('Descendants', (New-Object System.Windows.Automation.PropertyCondition($UIA::ControlTypeProperty, $kind)))
}
function Invoke-Element($element) {
  $pattern = $null
  if ($element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) { $pattern.Invoke() } else { $element.SetFocus(); [Desk]::Tap(0x0D) }
}
function Save-Screen([string]$name) {
  $image = New-Object Drawing.Bitmap ([Desk]::Width()), ([Desk]::Height())
  [Drawing.Graphics]::FromImage($image).CopyFromScreen(0, 0, 0, 0, $image.Size)
  $image.Save((Join-Path $Out "$name.png"))
}
$script:failed = $false
# Types "a", holds "n" with Space and looks where the bar is. In front of a panel that Windows draws over every
# window (-Panel) the bar must be outside it; anywhere else, right above or below the field.
function Test-Gesture([string]$name, [int]$process, [switch]$Panel) {
  if ([Desk]::FrontProcess() -ne $process) { Save-Screen "$name-no-front"; "FAIL  ${name}: the program is not in front"; $script:failed = $true; return }
  [Desk]::Tap(0x41); Start-Sleep -Milliseconds 400
  [Desk]::Key(0x4E, $true); Start-Sleep -Milliseconds 90; [Desk]::Key(0x20, $true); Start-Sleep -Milliseconds 2600
  $bar = [Desk]::Bar(); $b = New-Object Desk+RECT; $shown = [Desk]::IsWindowVisible($bar); [void][Desk]::GetWindowRect($bar, [ref]$b)
  $w = New-Object Desk+RECT; [void][Desk]::GetWindowRect([Desk]::GetForegroundWindow(), [ref]$w)
  Save-Screen $name
  $f = $UIA::FocusedElement.Current.BoundingRectangle
  [Desk]::Key(0x20, $false); [Desk]::Key(0x4E, $false); Start-Sleep -Milliseconds 300
  $over = $b.left -lt $f.Right -and $b.right -gt $f.Left -and $b.bottom -gt $f.Top - 40 -and $b.top -lt $f.Bottom + 40
  if ($Panel) {
    $apart = $b.right -le $w.left -or $b.left -ge $w.right -or $b.bottom -le $w.top -or $b.top -ge $w.bottom
    # Right at one of its sides, and not in the fixed place.
    $near = [Math]::Max([Math]::Max($b.left - $w.right, $w.left - $b.right), [Math]::Max($b.top - $w.bottom, $w.top - $b.bottom)) -le 20
    $good = $shown -and $apart -and $near
  } else { $good = $shown -and $over }
  if (-not $good) { $script:failed = $true }
  "$(if ($good) { 'PASS' } else { 'FAIL' })  ${name}: bar shown $shown at $($b.left),$($b.top) to $($b.right),$($b.bottom); field $f; window $($w.left),$($w.top) to $($w.right),$($w.bottom)"
}
# What a program of its own does goes wrong on its own: the others are still tried.
function Test-Program([string]$name, [scriptblock]$steps) {
  try { & $steps } catch { Save-Screen "$name-error"; $script:failed = $true; "FAIL  ${name}: $($_.Exception.Message)" }
}

$enye = Start-Process "$Folder\enye.exe" -PassThru
Start-Sleep -Seconds 1
try {
  Test-Program 'explorer' {
    Start-Process explorer.exe "$work\files"; Start-Sleep -Seconds 4
    $window = (New-Object -ComObject Shell.Application).Windows() | Where-Object { $_.LocationURL -match 'enye-caret' } | Select-Object -First 1
    $handle = [IntPtr]$window.HWND
    [void][Desk]::Front($handle); $owner = [Desk]::FrontProcess()
    [Desk]::Chord(0x11, 0x4C); Start-Sleep -Milliseconds 700
    Test-Gesture 'explorer-address' $owner
    [Desk]::Tap(0x1B); [Desk]::Tap(0x1B)
    [Desk]::Chord(0x11, 0x46); Start-Sleep -Milliseconds 900
    Test-Gesture 'explorer-search' $owner
    $window.Quit()
  }
  Test-Program 'webview' {
    $script:settings = Start-Process "$Folder\enye-settings.exe" -PassThru
    Start-Sleep -Seconds 6; $settings.Refresh()
    if ($settings.HasExited -or $settings.MainWindowHandle -eq 0) { 'SKIP  webview: no WebView2 window here'; return }
    [void][Desk]::Front($settings.MainWindowHandle)
    for ($i = 0; $i -lt 40 -and -not $page; $i++) {
      Start-Sleep -Milliseconds 400
      $browser = [Desk]::Page($settings.MainWindowHandle)
      if ($browser -eq [IntPtr]::Zero) { continue }
      $root = $UIA::FromHandle($browser)
      $page = Find-Elements $root 'Button' | Where-Object { $_.Current.Name -match '^Characters' } | Select-Object -First 1
    }
    if (-not $page) { throw "the page does not show its buttons (browser window $browser)" }
    Invoke-Element $page; Start-Sleep -Milliseconds 800
    (Find-Elements $root 'Edit' | Where-Object { $_.Current.IsEnabled } | Select-Object -Last 1).SetFocus(); Start-Sleep -Milliseconds 500
    Test-Gesture 'webview' $settings.Id
    Stop-Process -Id $settings.Id
  }
  Test-Program 'search' {
    [Desk]::Chord(0x5B, 0x53); Start-Sleep -Seconds 4
    $front = Get-Process -Id ([Desk]::FrontProcess())
    if ($front.ProcessName -notin 'SearchHost', 'SearchApp', 'StartMenuExperienceHost') { Save-Screen 'search-none'; "SKIP  search: this Windows does not open it ($($front.ProcessName) is in front)"; return }
    Test-Gesture 'search' $front.Id -Panel
    [Desk]::Tap(0x1B); [Desk]::Tap(0x1B)
  }
} finally {
  if ($settings -and -not $settings.HasExited) { Stop-Process -Id $settings.Id }
  & "$Folder\enye.exe" --quit; Start-Sleep -Milliseconds 500
  if (-not $enye.HasExited) { Stop-Process -Id $enye.Id }
  Remove-Item Env:ENYE_CONFIG_DIR
  Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}
exit [int]$script:failed
