# Checks what the settings window does as a window, which the page checks cannot see: starting Enye again opens
# it, minimising sends it to the tray only when there is something to open it again from, and there is one window.
# It runs both programs on a throwaway settings folder, but it needs no other Enye running, so it closes the one
# that is: it is meant for the CI runner and refuses to run anywhere else unless -Here is given.
# usage: pwsh scripts/window-check.ps1 -Folder <folder with enye.exe and enye-settings.exe>
param([Parameter(Mandatory)][string]$Folder, [switch]$Here)
$ErrorActionPreference = 'Stop'
if (-not $env:CI -and -not $Here) { throw 'This check closes a running Enye. Run it in CI, or pass -Here on a computer where that is fine.' }
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class EnyeWindow {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string cls, string title);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
}
'@
$dir = (Resolve-Path $Folder).Path
$agentExe = Join-Path $dir 'enye.exe'
$settingsExe = Join-Path $dir 'enye-settings.exe'
$config = Join-Path ([System.IO.Path]::GetTempPath()) "enye-window-check-$PID"
New-Item -ItemType Directory -Force $config | Out-Null
$failures = 0
function Check([string]$name, [bool]$ok, [string]$detail = '') {
    if (-not $ok) { $script:failures++ }
    "{0}  {1}{2}" -f $(if ($ok) { 'PASS' } else { 'FAIL' }), $name, $(if ($detail) { ": $detail" } else { '' })
}
function Get-Settings { Get-Process enye-settings -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $settingsExe } }
function Wait-Window([int]$ms) {
    $end = (Get-Date).AddMilliseconds($ms)
    while ((Get-Date) -lt $end) {
        $h = [EnyeWindow]::FindWindowW('Tauri Window', 'Enye')
        if ($h -ne [IntPtr]::Zero) { return $h }
        Start-Sleep -Milliseconds 150
    }
    [IntPtr]::Zero
}
function Wait-Gone([int]$ms) {
    $end = (Get-Date).AddMilliseconds($ms)
    while ((Get-Date) -lt $end) { if (-not (Get-Settings)) { return $true }; Start-Sleep -Milliseconds 150 }
    $false
}
function Set-Config([string]$json) { Set-Content (Join-Path $config 'config.json') $json -Encoding utf8 }
$minimize = 6

& $agentExe --quit | Out-Null
Start-Sleep -Milliseconds 800
$env:ENYE_CONFIG_DIR = $config
$agent = $null
try {
    Set-Config '{"trayIcon":true}'
    $agent = Start-Process $agentExe -PassThru
    Start-Sleep -Milliseconds 1200
    & $agentExe --state | Out-Null
    Check 'Enye starts' ($LASTEXITCODE -eq 0) "exit code of --state: $LASTEXITCODE"

    & $agentExe
    $window = Wait-Window 15000
    Check 'starting Enye again opens the settings window' ($window -ne [IntPtr]::Zero)
    Start-Sleep -Seconds 3
    [void][EnyeWindow]::ShowWindow($window, $minimize)
    Check 'minimised with Enye running and its icon there, the window closes' (Wait-Gone 6000)

    Set-Config '{"trayIcon":false}'
    & $agentExe --reload | Out-Null
    Start-Sleep -Milliseconds 800
    & $agentExe --open
    $window = Wait-Window 15000
    Start-Sleep -Seconds 3
    [void][EnyeWindow]::ShowWindow($window, $minimize)
    Start-Sleep -Seconds 3
    Check 'minimised without the icon, the window stays minimised' ([bool](Get-Settings) -and [EnyeWindow]::IsIconic($window))

    $second = Start-Process $settingsExe -PassThru
    $second | Wait-Process -Timeout 8 -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 800
    Check 'a second settings window ends and brings the first one back' ($second.HasExited -and @(Get-Settings).Count -eq 1 -and -not [EnyeWindow]::IsIconic($window))

    & $agentExe --quit | Out-Null
    $agent | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
    Set-Config '{"trayIcon":true}'
    [void][EnyeWindow]::ShowWindow($window, $minimize)
    Start-Sleep -Seconds 3
    Check 'minimised with no Enye running, the window stays' ([bool](Get-Settings))
}
finally {
    Get-Settings | ForEach-Object { [void]$_.CloseMainWindow() }
    Start-Sleep -Milliseconds 800
    Get-Settings | Stop-Process -Force -ErrorAction SilentlyContinue
    & $agentExe --quit | Out-Null
    if ($agent) { $agent | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue }
    Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $agentExe } | Stop-Process -Force -ErrorAction SilentlyContinue
    Remove-Item Env:ENYE_CONFIG_DIR -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $config -ErrorAction SilentlyContinue
}
if ($failures) { "RESULT failed ($failures)"; exit 1 }
'RESULT ok'
