# Checks install.ps1 from start to finish: a first install, an update that keeps the previous program, a
# failure halfway that puts the previous program back, and an uninstall.
# It installs into throwaway folders, but it stops any Enye that is running, so it is meant for a machine that
# is itself thrown away afterwards (the CI runner): it refuses to run anywhere else unless -Here is given.
# usage: pwsh scripts/install-check.ps1 -Source <folder with enye.exe and enye-settings.exe>
param([Parameter(Mandatory)][string]$Source, [switch]$Here)
$ErrorActionPreference = 'Stop'
if (-not $env:CI -and -not $Here) { throw 'This check stops a running Enye. Run it in CI, or pass -Here on a computer where that is fine.' }
$source = (Resolve-Path $Source).Path
$root = Join-Path ([System.IO.Path]::GetTempPath()) "enye-install-check-$PID"
$menu = Join-Path $root 'roaming\Microsoft\Windows\Start Menu\Programs'
New-Item -ItemType Directory -Force (Join-Path $root 'local'), $menu | Out-Null
$target = Join-Path $root 'local\Programs\Enye'
$installer = Join-Path $PSScriptRoot 'install.ps1'
$failures = 0
function Check([string]$name, [bool]$ok, [string]$detail = '') {
    if (-not $ok) { $script:failures++ }
    "{0}  {1}{2}" -f $(if ($ok) { 'PASS' } else { 'FAIL' }), $name, $(if ($detail) { ": $detail" } else { '' })
}
function Install([string[]]$more) {
    # In a child process, so that the folders it is pointed at never leak into this one.
    $said = pwsh -NoProfile -Command {
        param($root, $installer, $source, $more)
        $env:LOCALAPPDATA = Join-Path $root 'local'; $env:APPDATA = Join-Path $root 'roaming'
        try { & $installer -Source $source @more 2>&1 | Out-String } catch { "THREW: $($_.Exception.Message)" }
    } -args $root, $installer, $source, $more
    ($said | Out-String).Trim()
}
try {
    # As a folder unzipped from a download: the programs carry the mark that makes Windows ask before running them.
    $downloaded = Join-Path $root 'downloaded'
    New-Item -ItemType Directory $downloaded | Out-Null
    Copy-Item (Join-Path $source 'enye.exe'), (Join-Path $source 'enye-settings.exe') $downloaded
    Set-Content -Path (Join-Path $downloaded 'enye.exe') -Stream Zone.Identifier -Value "[ZoneTransfer]`nZoneId=3"
    $source = $downloaded

    $said = Install @('-NoStart')
    Check 'a first install copies both programs' ((Test-Path "$target\enye.exe") -and (Test-Path "$target\enye-settings.exe") -and -not (Test-Path "$target.new")) $said
    Check 'the copies do not carry the download mark' (-not (Get-Item "$target\enye.exe" -Stream Zone.Identifier -ErrorAction SilentlyContinue))
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu 'Enye.lnk'))
    Check 'the Start menu entry starts Enye and shows its settings' ($link.TargetPath -eq "$target\enye.exe" -and $link.Arguments -eq '--open') "$($link.TargetPath) $($link.Arguments)"

    Set-Content "$target\from-before.txt" 'the program that was installed'
    $said = Install @('-NoStart')
    Check 'an update keeps the previous program aside' ((Test-Path "$target.previous\from-before.txt") -and (Test-Path "$target\enye.exe") -and -not (Test-Path "$target\from-before.txt")) $said

    # A program that cannot be moved (here, a file held open) must not leave the folder half replaced.
    Set-Content "$target\from-before.txt" 'the program that is in use'
    $held = [System.IO.File]::Open("$target\enye.exe", 'Open', 'Read', 'None')
    try { $said = Install @('-NoStart') } finally { $held.Close() }
    Check 'a failure halfway puts the previous program back and says so' ((Test-Path "$target\from-before.txt") -and (Test-Path "$target\enye.exe") -and $said -match 'previous one was put back') $said

    $said = Install @('-Uninstall')
    Check 'uninstalling removes the program, what it kept aside and the Start menu entry' (-not (Test-Path $target) -and -not (Test-Path "$target.previous") -and -not (Test-Path "$target.new") -and -not (Test-Path (Join-Path $menu 'Enye.lnk'))) $said
}
finally {
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
if ($failures) { "RESULT failed ($failures)"; exit 1 }
'RESULT ok'
