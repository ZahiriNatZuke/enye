# Does the Enye gesture (hold a letter, press Space, release) in a real program this script opens itself, and
# reports whether the bar appeared and what text ended up in the field. It needs a running Enye with the Space
# trigger and Windows PowerShell in a single-threaded apartment. It never types unless its own target has the focus.
#
#   powershell -NoProfile -STA -File scripts\gesture-test.ps1 -Target notepad
#   powershell -NoProfile -STA -File scripts\gesture-test.ps1 -Target web      (an editable field of a web page)
#   powershell -NoProfile -STA -File scripts\gesture-test.ps1 -Target web -Before '#full'   (a field at its length limit)
#   powershell -NoProfile -STA -File scripts\gesture-test.ps1 -Target omnibox  (the address bar of the browser)
#   powershell -NoProfile -STA -File scripts\gesture-test.ps1 -Target console -Terminal conhost|wt -Shell psreadline|read-host|cmd
#   powershell -NoProfile -STA -File scripts\gesture-test.ps1 -Target run | explorer | explorer-search | start
#   powershell -NoProfile -STA -File scripts\gesture-test.ps1 -Close           (closes the browsers it opened)
#
# The address bar only completes addresses it has seen typed. To try that case, serve this folder on the loopback
# address (python -m http.server 8765 --bind 127.0.0.1 --directory scripts) and add
# -Visit 'nota.localhost:8765/gesture-test.html': the script visits it twice and then does the gesture on "n".
# -Plain types the letter alone, to see what the field suggests. -Browser picks another Chromium browser.
# Browsers run on a throwaway profile under %TEMP%\enye-gesture. The Run box is closed with Esc: nothing is run.
param([ValidateSet('web', 'omnibox', 'start', 'notepad', 'console', 'run', 'explorer', 'explorer-search')][string]$Target = 'web', [string]$Browser = 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe', [string]$Before = '', [int]$Hold = 700, [string]$Visit = '', [switch]$Manual, [switch]$Plain, [ValidateSet('conhost', 'wt')][string]$Terminal = 'conhost', [ValidateSet('read-host', 'psreadline', 'cmd')][string]$Shell = 'psreadline', [string]$Letter = 'N', [switch]$Close)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @'
using System; using System.Diagnostics; using System.Runtime.InteropServices; using System.Threading;
public static class Gesture {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint msg, IntPtr w, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, System.Text.StringBuilder s, int n);
  public static string ForegroundClass() { var s = new System.Text.StringBuilder(128); GetClassNameW(GetForegroundWindow(), s, 128); return s.ToString(); }
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string cls, string title);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] inputs, int size);
  [StructLayout(LayoutKind.Sequential)] struct KEYBDINPUT { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit, Size = 40)] struct INPUT { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KEYBDINPUT ki; }
  public static void Key(ushort vk, bool down) { var i = new INPUT[1]; i[0].type = 1; i[0].ki.vk = vk; i[0].ki.flags = down ? 0u : 2u; SendInput(1, i, 40); }
  public static void Unicode(string text) { foreach (char c in text) { var i = new INPUT[2]; i[0].type = 1; i[0].ki.scan = c; i[0].ki.flags = 4; i[1].type = 1; i[1].ki.scan = c; i[1].ki.flags = 6; SendInput(2, i, 40); Thread.Sleep(25); } }
  public static void Tap(ushort vk) { Key(vk, true); Thread.Sleep(30); Key(vk, false); Thread.Sleep(60); }
  public static void Chord(ushort mod, ushort vk) { Key(mod, true); Key(vk, true); Thread.Sleep(30); Key(vk, false); Key(mod, false); Thread.Sleep(150); }
  public static bool Focus(IntPtr h) { Key(0xE8, false); SetForegroundWindow(h); Thread.Sleep(700); return GetForegroundWindow() == h; }
  public static uint ForegroundPid() { uint pid; GetWindowThreadProcessId(GetForegroundWindow(), out pid); return pid; }
  [StructLayout(LayoutKind.Sequential)] struct RECT { public int left, top, right, bottom; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  // Where the bar was the last time it was seen, and the window it was over: to check the bar next to the caret.
  public static string Place = "";
  static bool Bar() {
    IntPtr b = FindWindowW("EnyeBar", null);
    if (b == IntPtr.Zero || !IsWindowVisible(b)) return false;
    RECT r, w; GetWindowRect(b, out r); GetWindowRect(GetForegroundWindow(), out w);
    Place = "; bar at " + r.left + "," + r.top + " to " + r.right + "," + r.bottom + "; window at " + w.left + "," + w.top + " to " + w.right + "," + w.bottom;
    return true;
  }
  // Returns the time in ms at which the bar was first seen, or -1.
  public static int Do(ushort letter, int hold) {
    var clock = Stopwatch.StartNew(); int seen = -1;
    Key(letter, true); Thread.Sleep(90); Key(0x20, true);
    while (clock.ElapsedMilliseconds < hold) { if (Bar() && seen < 0) seen = (int)clock.ElapsedMilliseconds; Thread.Sleep(10); }
    Key(0x20, false); Key(letter, false); Thread.Sleep(400);
    return seen;
  }
}
'@
function Read-Focused {
  try {
    $e = [System.Windows.Automation.AutomationElement]::FocusedElement
    $pattern = $null
    if ($e.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern)) { return "value='$($pattern.Current.Value)' ($($e.Current.ControlType.ProgrammaticName), $($e.Current.ClassName))" }
    if ($e.TryGetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern, [ref]$pattern)) { return "text='$($pattern.DocumentRange.GetText(200))' ($($e.Current.ControlType.ProgrammaticName))" }
    return "no readable text ($($e.Current.ControlType.ProgrammaticName), $($e.Current.ClassName))"
  } catch { return "focused element not readable: $($_.Exception.Message)" }
}
function Type-Text([string]$Text) { foreach ($c in $Text.ToCharArray()) { [Gesture]::Tap([uint16][char]::ToUpper($c)) } }
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$work = Join-Path $env:TEMP 'enye-gesture'
New-Item -ItemType Directory -Force $work | Out-Null
if ($Close) {
  $mine = Get-CimInstance Win32_Process | Where-Object { $_.Name -in 'chrome.exe', 'msedge.exe' -and $_.CommandLine -match 'enye-gesture\\profile-' }
  $mine | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  "closed $(($mine | Measure-Object).Count) browser processes of this script"
  return
}
$letter = [uint16][char]$Letter.ToUpper()[0]
function Do-It { if ($Plain) { [Gesture]::Tap($letter); Start-Sleep -Milliseconds 600; return -3 } else { return [Gesture]::Do($letter, $Hold) } }
"== target=$Target before='$Before'"
if ($Target -eq 'start') {
  $desktop = [Gesture]::GetForegroundWindow()
  [Gesture]::Tap(0x5B); Start-Sleep -Milliseconds 1200
  $name = (Get-Process -Id ([Gesture]::ForegroundPid())).ProcessName
  "foreground after the Windows key: $name"
  if ($name -notin 'SearchHost', 'StartMenuExperienceHost') { 'not the Start menu; nothing typed'; return }
  if ($Before) { Type-Text $Before; Start-Sleep -Milliseconds 700; "foreground after typing: $((Get-Process -Id ([Gesture]::ForegroundPid())).ProcessName)" }
  $seen = [Gesture]::Do($letter, $Hold)
  "bar first seen at: $seen ms$([Gesture]::Place); foreground now: $((Get-Process -Id ([Gesture]::ForegroundPid())).ProcessName)"
  Read-Focused
  $name = (Get-Process -Id ([Gesture]::ForegroundPid())).ProcessName
  if ($name -in 'SearchHost', 'StartMenuExperienceHost') { [Gesture]::Tap(0x1B); Start-Sleep -Milliseconds 300; if ((Get-Process -Id ([Gesture]::ForegroundPid())).ProcessName -in 'SearchHost', 'StartMenuExperienceHost') { [Gesture]::Tap(0x1B) } }
  return
}
if ($Target -eq 'run') {
  # The Run box completes from its own history. Nothing is ever run: the box is closed with Esc.
  [Gesture]::Chord(0x5B, [uint16][char]'R'); Start-Sleep -Milliseconds 900
  $name = (Get-Process -Id ([Gesture]::ForegroundPid())).ProcessName
  if ($name -ne 'explorer' -or [Gesture]::ForegroundClass() -ne '#32770') { "not the Run box ($name, $([Gesture]::ForegroundClass())); nothing typed"; return }
  $box = [Gesture]::GetForegroundWindow()
  [Gesture]::Chord(0x11, [uint16][char]'A'); [Gesture]::Tap(0x2E); Start-Sleep -Milliseconds 200
  $seen = Do-It
  "bar first seen at: $seen ms$([Gesture]::Place)"; Read-Focused
  if ([Gesture]::GetForegroundWindow() -eq $box) { [Gesture]::Tap(0x1B) }
  return
}
if ($Target -in 'explorer', 'explorer-search') {
  $before = (New-Object -ComObject Shell.Application).Windows() | ForEach-Object { $_.HWND }
  Start-Process explorer.exe -ArgumentList "`"$work`""; Start-Sleep -Seconds 3
  $opened = (New-Object -ComObject Shell.Application).Windows() | Where-Object { $_.HWND -notin $before } | Select-Object -First 1
  if (-not $opened) { 'no Explorer window found'; return }
  $handle = [IntPtr]$opened.HWND
  if (-not [Gesture]::Focus($handle)) { 'could not take the focus; nothing typed'; [void][Gesture]::PostMessageW($handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); return }
  # Ctrl+L is the address bar, Ctrl+E the search box.
  if ($Target -eq 'explorer') { [Gesture]::Chord(0x11, [uint16][char]'L') }
  else {
    # The shortcut to the search box is not reliable from a script: the box is found and focused by its role.
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    $edits = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Edit)))
    "edit boxes in the window: $(($edits | ForEach-Object { $_.Current.AutomationId + '/' + $_.Current.ClassName + '/' + $_.Current.Name }) -join ' | ')"
    $search = $edits | Where-Object { $_.Current.AutomationId -match 'Search' -or $_.Current.ClassName -match 'Search' -or $_.Current.Name -match 'Buscar|Search' } | Select-Object -First 1
    if (-not $search) { 'no search box found'; [void][Gesture]::PostMessageW($handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); return }
    $search.SetFocus()
  }
  Start-Sleep -Milliseconds 700
  "focused before typing: $(Read-Focused)"
  $seen = Do-It
  "bar first seen at: $seen ms$([Gesture]::Place)"; Read-Focused
  if ([Gesture]::GetForegroundWindow() -eq $handle) { [Gesture]::Tap(0x1B); Start-Sleep -Milliseconds 200 }
  # A window that is showing search results does not always leave when asked with a message: ask the shell too.
  try { $opened.Quit() } catch { [void][Gesture]::PostMessageW($handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
  return
}
if ($Target -eq 'console') {
  $out = Join-Path $work 'console-out.txt'; Remove-Item $out -ErrorAction SilentlyContinue
  $title = 'enye-gesture-term'
  $inner = switch ($Shell) {
    'read-host' { "powershell.exe -NoProfile -Command `"`$Host.UI.RawUI.WindowTitle='$title'; `$l = Read-Host; Set-Content -Encoding UTF8 console-out.txt `$l`"" }
    'psreadline' { "powershell.exe -NoProfile -NoExit -Command `"`$Host.UI.RawUI.WindowTitle='$title'`"" }
    'cmd' { "cmd.exe /k title $title" }
  }
  $p = if ($Terminal -eq 'wt') { Start-Process wt.exe -ArgumentList "-w new -d `"$work`" $inner" -PassThru } else { Start-Process conhost.exe -ArgumentList $inner -WorkingDirectory $work -PassThru }
  Start-Sleep -Seconds 5
  $window = Get-Process | Where-Object { $_.MainWindowTitle -like "*$title*" } | Select-Object -First 1
  if (-not $window) { 'no console window found'; return }
  $handle = $window.MainWindowHandle
  if (-not [Gesture]::Focus($handle)) { 'could not take the focus; nothing typed'; Stop-Process -Id $window.Id -Force; return }
  if ($Shell -eq 'psreadline') { [Gesture]::Unicode("'ab") } elseif ($Shell -eq 'cmd') { [Gesture]::Unicode('echo ab') } else { [Gesture]::Unicode('ab') }
  Start-Sleep -Milliseconds 300
  $seen = Do-It
  if ([Gesture]::GetForegroundWindow() -ne $handle) { 'lost the focus'; Stop-Process -Id $window.Id -Force -ErrorAction SilentlyContinue; return }
  if ($Shell -eq 'psreadline') { [Gesture]::Unicode("c' | Set-Content -Encoding UTF8 console-out.txt") } elseif ($Shell -eq 'cmd') { [Gesture]::Unicode('c> console-out.txt') } else { [Gesture]::Unicode('c') }
  [Gesture]::Tap(0x0D); Start-Sleep -Milliseconds 1500
  "bar first seen at: $seen ms$([Gesture]::Place)"
  if (Test-Path $out) { $bytes = [IO.File]::ReadAllBytes($out); "line read by the shell ($Terminal, $Shell): '$(([Text.Encoding]::UTF8.GetString($bytes)).Trim([char]0xFEFF, "`r", "`n", ' '))' bytes=$(($bytes | ForEach-Object { $_.ToString('X2') }) -join ' ')" } else { 'the shell wrote nothing' }
  Get-Process | Where-Object { $_.MainWindowTitle -like "*$title*" } | Stop-Process -Force -ErrorAction SilentlyContinue
  return
}
if ($Target -eq 'notepad') { $p = Start-Process notepad.exe -PassThru; Start-Sleep -Seconds 3; $window = Get-Process -Id $p.Id }
else {
  $profile = Join-Path $work ('profile-' + (Split-Path $Browser -Leaf))
  $page = 'file:///' + ((Join-Path $here 'gesture-test.html') -replace '\\', '/'); if ($Before -eq "#full") { $page += "#full"; $Before = "" }
  $p = Start-Process -FilePath $Browser -ArgumentList "--user-data-dir=`"$profile`" --no-first-run --no-default-browser-check --new-window `"$page`"" -PassThru
  Start-Sleep -Seconds 6
  $window = Get-Process | Where-Object { $_.MainWindowTitle -like 'enye-gesture:*' -and $_.StartTime -ge $p.StartTime.AddSeconds(-2) } | Select-Object -First 1
}
if (-not $window -or $window.MainWindowHandle -eq 0) { 'no window found'; return }
$handle = $window.MainWindowHandle
if (-not [Gesture]::Focus($handle)) { 'could not take the focus; nothing typed'; return }
if ($Target -eq 'omnibox' -and $Visit) {
  # Two typed visits, so the address bar offers to complete this address inline from its first letter.
  foreach ($round in 1, 2) {
    [Gesture]::Chord(0x11, [uint16][char]'L'); Start-Sleep -Milliseconds 300
    if ([Gesture]::GetForegroundWindow() -ne $handle) { 'lost the focus; nothing typed'; return }
    [Gesture]::Unicode($Visit); Start-Sleep -Milliseconds 300; [Gesture]::Tap(0x0D); Start-Sleep -Milliseconds 2500
  }
  $window.Refresh(); "after the visits the window title is: $($window.MainWindowTitle)"
}
if ($Target -eq 'omnibox') { [Gesture]::Chord(0x11, [uint16][char]'L'); Start-Sleep -Milliseconds 300 }
if ([Gesture]::GetForegroundWindow() -ne $handle) { 'lost the focus; nothing typed'; return }
if ($Before) { Type-Text $Before; Start-Sleep -Milliseconds 500 }
if ($Manual) {
  # The candidate replacement, sent by hand: the letter again, two backspaces, the accent.
  [Gesture]::Tap($letter); Start-Sleep -Milliseconds 500
  [Gesture]::Unicode('n'); [Gesture]::Tap(0x08); [Gesture]::Tap(0x08); [Gesture]::Unicode([string][char]0xF1); Start-Sleep -Milliseconds 400
  $seen = -2
} else { $seen = Do-It }
"bar first seen at: $seen ms$([Gesture]::Place)"
if ($Target -eq 'web') { $window.Refresh(); "page text: $($window.MainWindowTitle)" } else { Read-Focused }
"window pid $($window.Id)"
