# Copies Enye to %LOCALAPPDATA%\Programs\Enye for the current user (no administrator) and starts it.
# By default it takes dist\Enye (made by package.ps1); -Source points at another folder, for example the
# unzipped release. The previous program folder is kept as Enye.previous.
# -Uninstall stops Enye and removes the program folder and the start-with-Windows entry; -Purge also
# removes the configuration in %APPDATA%\Enye.
param([string]$Source, [switch]$Uninstall, [switch]$Purge, [switch]$NoStart)
$ErrorActionPreference = 'Stop'
$source = if ($Source) { (Resolve-Path $Source).Path } else { Join-Path (Split-Path $PSScriptRoot -Parent) 'dist\Enye' }
$target = Join-Path $env:LOCALAPPDATA 'Programs\Enye'
$agent = Join-Path $target 'enye.exe'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

function Stop-Enye {
    if (Test-Path $agent) { & $agent --quit | Out-Null }
    $deadline = (Get-Date).AddSeconds(5)
    while ((Get-Process enye, enye-settings -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$target\*" }) -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 200
    }
    Get-Process enye, enye-settings -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$target\*" } | Stop-Process -Force
}

if ($Uninstall) {
    Stop-Enye
    Remove-ItemProperty -Path $runKey -Name 'Enye' -ErrorAction SilentlyContinue
    foreach ($folder in $target, "$target.previous") { if (Test-Path $folder) { Remove-Item -Recurse -Force $folder } }
    if ($Purge) { Remove-Item -Recurse -Force (Join-Path $env:APPDATA 'Enye') -ErrorAction SilentlyContinue }
    'Enye removed.'
    return
}

foreach ($name in 'enye.exe', 'enye-settings.exe') {
    if (-not (Test-Path (Join-Path $source $name))) { throw "$name was not found in $source. Run scripts\package.ps1 or pass -Source." }
}
Stop-Enye
if (Test-Path $target) {
    $previous = "$target.previous"
    if (Test-Path $previous) { Remove-Item -Recurse -Force $previous }
    Copy-Item $target $previous -Recurse
}
New-Item -ItemType Directory -Force $target | Out-Null
Copy-Item (Join-Path $source 'enye.exe'), (Join-Path $source 'enye-settings.exe') $target -Force
if (-not $NoStart) { Start-Process -FilePath $agent }
"Enye installed in $target"
