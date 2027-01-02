# Does the gesture in programs that only tell their caret through UI Automation, and checks that the bar opens next
# to the field where the letter was typed. For a throwaway desktop (CI): it takes the keyboard and starts its own Enye.
#
#   pwsh -NoProfile -File scripts\caret-check.ps1 -Folder target\release -Out <folder for the screenshots> [-Telegram <exe>]
#
# Exit code: 0 all pass, 1 a check fails. A program that this Windows does not have is skipped, and it says so.
param([Parameter(Mandatory)][string]$Folder, [Parameter(Mandatory)][string]$Out, [string]$Telegram)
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
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string cls, string title);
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
$any = [System.Windows.Automation.Condition]::TrueCondition
function Find-Elements($root, [string]$type) {
  $kind = [System.Windows.Automation.ControlType]::$type
  $root.FindAll('Descendants', (New-Object System.Windows.Automation.PropertyCondition($UIA::ControlTypeProperty, $kind)))
}
function Invoke-Element($element) {
  $pattern = $null
  if ($element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) { $pattern.Invoke() } else { $element.SetFocus(); [Desk]::Tap(0x0D) }
}
function Save-Screen([string]$name) {
  $screen = New-Object Desk+RECT; [void][Desk]::GetWindowRect([Desk]::FindWindowW('Progman', $null), [ref]$screen)
  $image = New-Object Drawing.Bitmap ($screen.right - $screen.left), ($screen.bottom - $screen.top)
  [Drawing.Graphics]::FromImage($image).CopyFromScreen($screen.left, $screen.top, 0, 0, $image.Size)
  $image.Save((Join-Path $Out "$name.png"))
}
$script:failed = $false
# Types "a", holds "n" with Space and looks where the bar is. In front of a panel that Windows draws over every
# window (-Panel) the bar must be outside it; anywhere else, right above or below the field.
function Test-Gesture([string]$name, [int]$process, [switch]$Panel) {
  if ([Desk]::FrontProcess() -ne $process) { Save-Screen "$name-no-front"; "FAIL  ${name}: the program is not in front"; $script:failed = $true; return }
  [Desk]::Tap(0x41); Start-Sleep -Milliseconds 400
  [Desk]::Key(0x4E, $true); Start-Sleep -Milliseconds 90; [Desk]::Key(0x20, $true); Start-Sleep -Milliseconds 1500
  $bar = [Desk]::FindWindowW('EnyeBar', $null); $b = New-Object Desk+RECT; $shown = [Desk]::IsWindowVisible($bar); [void][Desk]::GetWindowRect($bar, [ref]$b)
  $w = New-Object Desk+RECT; [void][Desk]::GetWindowRect([Desk]::GetForegroundWindow(), [ref]$w)
  Save-Screen $name
  $f = $UIA::FocusedElement.Current.BoundingRectangle
  [Desk]::Key(0x20, $false); [Desk]::Key(0x4E, $false); Start-Sleep -Milliseconds 300
  $over = $b.left -lt $f.Right -and $b.right -gt $f.Left -and $b.bottom -gt $f.Top - 40 -and $b.top -lt $f.Bottom + 40
  if ($Panel) {
    $apart = $b.right -le $w.left -or $b.left -ge $w.right -or $b.bottom -le $w.top -or $b.top -ge $w.bottom
    $near = [Math]::Max([Math]::Max($b.left - $f.Right, $f.Left - $b.right), 0) -lt 120 -and [Math]::Max([Math]::Max($b.top - $f.Bottom, $f.Top - $b.bottom), 0) -lt 120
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
    $settings = Start-Process "$Folder\enye-settings.exe" -PassThru
    Start-Sleep -Seconds 6; $settings.Refresh()
    if ($settings.HasExited -or $settings.MainWindowHandle -eq 0) { 'SKIP  webview: no WebView2 window here'; return }
    [void][Desk]::Front($settings.MainWindowHandle)
    $root = $UIA::FromHandle($settings.MainWindowHandle)
    for ($i = 0; $i -lt 15 -and -not $page; $i++) { $page = Find-Elements $root 'Button' | Where-Object { $_.Current.Name -match '^Games' } | Select-Object -First 1; Start-Sleep -Milliseconds 400 }
    Invoke-Element $page; Start-Sleep -Milliseconds 800
    (Find-Elements $root 'Edit' | Select-Object -First 1).SetFocus(); Start-Sleep -Milliseconds 500
    Test-Gesture 'webview' $settings.Id
    Stop-Process -Id $settings.Id
  }
  if ($Telegram) {
    Test-Program 'telegram' {
      $program = Start-Process $Telegram -ArgumentList '-many', '-workdir', "$work\telegram\" -PassThru
      Start-Sleep -Seconds 8; $program.Refresh()
      [void][Desk]::Front($program.MainWindowHandle)
      # No account: the welcome page, then the log-in by code, then the phone page, whose country list has a search field.
      $root = $UIA::FromHandle($program.MainWindowHandle)
      for ($i = 0; $i -lt 5; $i++) {
        $country = $root.FindAll('Descendants', $any) | Where-Object { $_.Current.ClassName -match 'CountryInput' } | Select-Object -First 1
        if ($country) { break }
        [Desk]::Tap(0x0D); Start-Sleep -Seconds 2
      }
      Invoke-Element $country; Start-Sleep -Seconds 1
      Test-Gesture 'telegram' $program.Id
      Stop-Process -Id $program.Id
    }
  }
  Test-Program 'search' {
    [Desk]::Chord(0x5B, 0x53); Start-Sleep -Seconds 4
    $front = Get-Process -Id ([Desk]::FrontProcess())
    if ($front.ProcessName -notin 'SearchHost', 'SearchApp', 'StartMenuExperienceHost') { Save-Screen 'search-none'; "SKIP  search: this Windows does not open it ($($front.ProcessName) is in front)"; return }
    Test-Gesture 'search' $front.Id -Panel
    [Desk]::Tap(0x1B); [Desk]::Tap(0x1B)
  }
} finally {
  & "$Folder\enye.exe" --quit; Start-Sleep -Milliseconds 500
  if (-not $enye.HasExited) { Stop-Process -Id $enye.Id }
  Remove-Item Env:ENYE_CONFIG_DIR
  Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}
exit [int]$script:failed
