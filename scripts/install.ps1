# Copies Enye to %LOCALAPPDATA%\Programs\Enye for the current user (no administrator), adds it to the Start
# menu and starts it. By default it takes dist\Enye (made by package.ps1); -Source points at another folder,
# for example the unzipped release. The previous program folder is kept as Enye.previous.
# If anything fails halfway, the previous program is put back and started again: Enye is never left stopped.
# -Uninstall stops Enye and removes the program folder, the Start menu entry, the start-with-Windows entry and
# the cache of the settings window; -Purge also removes the configuration in %APPDATA%\Enye.
param([string]$Source, [switch]$Uninstall, [switch]$Purge, [switch]$NoStart)
$ErrorActionPreference = 'Stop'
$source = if ($Source) { (Resolve-Path $Source).Path } else { Join-Path (Split-Path $PSScriptRoot -Parent) 'dist\Enye' }
$target = Join-Path $env:LOCALAPPDATA 'Programs\Enye'
$agent = Join-Path $target 'enye.exe'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$approvedKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
$shortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Enye.lnk'
$programs = 'enye.exe', 'enye-settings.exe'

function Get-Installed { Get-Process enye, enye-settings -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$target\*" } }

function Stop-Enye {
    # Any copy can ask the running one to leave, also a portable copy started from another folder.
    $asker = @($agent, (Join-Path $source 'enye.exe')) | Where-Object { Test-Path $_ } | Select-Object -First 1
    # If that copy cannot be run right now (something holds the file), the wait below still ends what is running.
    if ($asker) { try { & $asker --quit | Out-Null } catch { } }
    $deadline = (Get-Date).AddSeconds(5)
    while ((Get-Installed) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }
    Get-Installed | Stop-Process -Force
}

if ($Uninstall) {
    Stop-Enye
    Remove-ItemProperty -Path $runKey -Name 'Enye' -ErrorAction SilentlyContinue
    Remove-ItemProperty -Path $approvedKey -Name 'Enye' -ErrorAction SilentlyContinue
    Remove-Item $shortcut -Force -ErrorAction SilentlyContinue
    foreach ($folder in $target, "$target.previous", "$target.new", (Join-Path $env:LOCALAPPDATA 'dev.enye.settings')) {
        if (Test-Path $folder) { Remove-Item -Recurse -Force $folder }
    }
    if ($Purge) { Remove-Item -Recurse -Force (Join-Path $env:APPDATA 'Enye') -ErrorAction SilentlyContinue }
    'Enye removed.'
    return
}

foreach ($name in $programs) {
    if (-not (Test-Path (Join-Path $source $name))) { throw "$name was not found in $source. Run scripts\package.ps1 or pass -Source." }
}

# Everything that can fail for lack of room or of permission happens first, in a folder aside, with the
# Enye in use still running.
$staged = "$target.new"
$previous = "$target.previous"
if (Test-Path $staged) { Remove-Item -Recurse -Force $staged }
New-Item -ItemType Directory -Force $staged | Out-Null
foreach ($name in $programs) { Copy-Item (Join-Path $source $name) $staged -Force }
# A folder unzipped from a download carries the "came from the internet" mark, which makes Windows ask
# before running a program. The installed copies do not carry it. This script checks nothing about the
# programs: verify the download first, as the guide says.
Get-ChildItem $staged -File | Unblock-File

$wasRunning = [bool](Get-Installed | Where-Object { $_.ProcessName -eq 'enye' })
$hadPrevious = Test-Path $target
Stop-Enye
try {
    if ($hadPrevious) {
        if (Test-Path $previous) { Remove-Item -Recurse -Force $previous }
        Move-Item $target $previous
    }
    Move-Item $staged $target
}
catch {
    # Put back what there was, and leave it running if it was.
    if ($hadPrevious -and -not (Test-Path $target) -and (Test-Path $previous)) { Move-Item $previous $target }
    if ($wasRunning -and (Test-Path $agent)) { Start-Process -FilePath $agent }
    throw "Enye could not be installed and the previous one was put back: $($_.Exception.Message)"
}

# Start menu: opening Enye from there starts it if needed and shows its settings, which is also the way back
# to them when the icon next to the clock is hidden.
try {
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    $link.TargetPath = $agent
    $link.Arguments = '--open'
    $link.WorkingDirectory = $target
    $link.Description = 'Enye'
    $link.Save()
}
catch { Write-Warning "The Start menu entry could not be created: $($_.Exception.Message)" }

if (-not $NoStart) {
    Start-Process -FilePath $agent
    Start-Sleep -Milliseconds 800
    $running = Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path }
    $elsewhere = $running | Where-Object { $_.Path -ne $agent }
    if ($elsewhere) { Write-Warning "Another copy of Enye is still running from $($elsewhere[0].Path). Close it and start $agent." }
    elseif (-not $running) { Write-Warning "Enye was copied but did not start. Run $agent." }
}
"Enye installed in $target"
