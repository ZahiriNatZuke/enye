# Copies Enye to %LOCALAPPDATA%\Programs\Enye for the current user (no administrator), adds it to the Start
# menu and starts it. By default it takes dist\Enye (made by package.ps1); -Source points at another folder,
# for example the unzipped release. The previous program folder is kept as Enye.previous.
# If anything fails halfway, the previous program is put back and started again: Enye is never left stopped.
# -Uninstall stops Enye and removes the program folder, the Start menu entry, the start-with-Windows entry and
# the cache of the settings window; -Purge also removes the configuration in %APPDATA%\Enye.
#
# -AllUsers installs Enye in Program Files instead, from the release zip, for an Enye that is to be run as
# administrator: that copy must live where only administrators can change it. It needs an elevated PowerShell,
# the zip and its SHA-256 as published with the release:
#   install.ps1 -AllUsers -Zip <Enye-x.y.z-portable-x64.zip> -Sha256 <value>
#   install.ps1 -AllUsers -Uninstall
# It copies the zip into Program Files first and checks it there, where no other program can change it any more;
# it runs nothing from the download, touches no user profile, keeps no previous version and does not start Enye.
param([string]$Source, [switch]$Uninstall, [switch]$Purge, [switch]$NoStart, [switch]$AllUsers, [string]$Zip, [string]$Sha256)
$ErrorActionPreference = 'Stop'

if ($AllUsers) {
    # Modules come from PowerShell's own folder and from Windows, never from a user's Documents.
    $env:PSModulePath = (Join-Path $PSHOME 'Modules') + ';' + (Join-Path ([Environment]::GetFolderPath('System')) 'WindowsPowerShell\v1.0\Modules')
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    if (-not ([Security.Principal.WindowsPrincipal]$identity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Installing for all users writes in Program Files: run this from an elevated PowerShell ("Run as administrator").'
    }
    # Folders as Windows gives them, not as environment variables say.
    $programFiles = [Environment]::GetFolderPath('ProgramFiles')
    $target = Join-Path $programFiles 'Enye'
    $agent = Join-Path $target 'enye.exe'
    $shortcut = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Enye.lnk'
    $icacls = Join-Path ([Environment]::GetFolderPath('System')) 'icacls.exe'
    function Get-Installed { Get-Process enye, enye-settings -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith("$target\", [System.StringComparison]::OrdinalIgnoreCase) } }
    # Only the copy already in Program Files is asked to leave: nothing from a download is ever run.
    function Close-Installed {
        if (Test-Path -LiteralPath $agent) { try { & $agent --quit | Out-Null } catch { } }
        $deadline = (Get-Date).AddSeconds(5)
        while ((Get-Installed) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }
        -not (Get-Installed)
    }

    if ($Uninstall) {
        if (-not (Close-Installed)) { Get-Installed | Stop-Process -Force }
        if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
        Remove-Item -LiteralPath $shortcut -Force -ErrorAction SilentlyContinue
        "Enye removed from $target. The settings of each user stay in their profile."
        return
    }

    if (-not $Zip -or $Sha256 -notmatch '^[0-9a-fA-F]{64}$') {
        throw 'Give the release zip and its SHA-256, as published with the release: -Zip <file> -Sha256 <64 hexadecimal digits>.'
    }
    # Staged inside Program Files: from the copy on, only an administrator can change what is checked and installed.
    $staging = Join-Path $programFiles ('Enye.installing-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $staging | Out-Null
    $replaced = $null
    try {
        $staged = Join-Path $staging 'release.zip'
        Copy-Item -LiteralPath $Zip -Destination $staged
        $found = (Get-FileHash -LiteralPath $staged -Algorithm SHA256).Hash
        if ($found -ne $Sha256) { throw "The zip is not the one that value belongs to: its SHA-256 is $found. Nothing was installed." }
        Expand-Archive -LiteralPath $staged -DestinationPath (Join-Path $staging 'unpacked')
        $new = Join-Path $staging 'new'
        New-Item -ItemType Directory -Path $new | Out-Null
        foreach ($name in 'enye.exe', 'enye-settings.exe') {
            $file = Get-ChildItem -LiteralPath (Join-Path $staging 'unpacked') -Recurse -File -Filter $name | Select-Object -First 1
            if (-not $file) { throw "$name is not in the zip. Nothing was installed." }
            # Only the two programs: without the marker of the portable copy, so the settings stay in each user's profile.
            Copy-Item -LiteralPath $file.FullName -Destination $new
        }
        if (-not (Close-Installed)) { throw "Enye is running from $target and did not close. Exit it from its icon and run this again. Nothing was installed." }
        if (Test-Path -LiteralPath $target) {
            $replaced = Join-Path $programFiles ('Enye.replaced-' + [guid]::NewGuid().ToString('N'))
            Move-Item -LiteralPath $target -Destination $replaced
        }
        Move-Item -LiteralPath $new -Destination $target
        # Owned by the administrators group, whoever the administrator running this is.
        & $icacls $target /setowner '*S-1-5-32-544' /T /C /Q | Out-Null
        & $agent --check-folder | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "The installed copy is not protected: somebody who is not an administrator can change $target or a folder above it. Nothing was installed." }
    }
    catch {
        # Back to what there was: the new copy goes, the previous one returns to its place.
        if ($replaced -and (Test-Path -LiteralPath $replaced)) {
            if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
            Move-Item -LiteralPath $replaced -Destination $target
        }
        elseif (-not $replaced -and (Test-Path -LiteralPath $target) -and -not (Test-Path -LiteralPath (Join-Path $staging 'new'))) {
            Remove-Item -LiteralPath $target -Recurse -Force
        }
        Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue
        throw
    }
    # No previous version is kept: an older copy left in Program Files could be the one run as administrator.
    if ($replaced) { Remove-Item -LiteralPath $replaced -Recurse -Force -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue
    try {
        $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
        $link.TargetPath = $agent
        $link.Arguments = '--open'
        $link.WorkingDirectory = $target
        $link.Description = 'Enye'
        $link.Save()
    }
    catch { Write-Warning "The Start menu entry could not be created: $($_.Exception.Message)" }
    "Enye installed in $target. It was not started: open it from the Start menu, or with ""Run as administrator"" to use it inside administrator windows."
    return
}
$source = if ($Source) { (Resolve-Path -LiteralPath $Source).Path } else { Join-Path (Split-Path $PSScriptRoot -Parent) 'dist\Enye' }
$target = Join-Path $env:LOCALAPPDATA 'Programs\Enye'
$agent = Join-Path $target 'enye.exe'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$approvedKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
$shortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Enye.lnk'
$programs = 'enye.exe', 'enye-settings.exe'

function Get-Installed { Get-Process enye, enye-settings -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith("$target\", [System.StringComparison]::OrdinalIgnoreCase) } }

function Stop-Enye {
    # Any copy can ask the running one to leave, also a portable copy started from another folder.
    $asker = @($agent, (Join-Path $source 'enye.exe')) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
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
    Remove-Item -LiteralPath $shortcut -Force -ErrorAction SilentlyContinue
    foreach ($folder in $target, "$target.previous", "$target.new", (Join-Path $env:LOCALAPPDATA 'dev.enye.settings')) {
        if (Test-Path -LiteralPath $folder) { Remove-Item -LiteralPath $folder -Recurse -Force }
    }
    if ($Purge) { Remove-Item -LiteralPath (Join-Path $env:APPDATA 'Enye') -Recurse -Force -ErrorAction SilentlyContinue }
    'Enye removed.'
    return
}

foreach ($name in $programs) {
    if (-not (Test-Path -LiteralPath (Join-Path $source $name))) { throw "$name was not found in $source. Run scripts\package.ps1 or pass -Source." }
}

# Everything that can fail for lack of room or of permission happens first, in a folder aside, with the
# Enye in use still running.
$staged = "$target.new"
$previous = "$target.previous"
if (Test-Path -LiteralPath $staged) { Remove-Item -LiteralPath $staged -Recurse -Force }
New-Item -ItemType Directory -Force $staged | Out-Null
foreach ($name in $programs) { Copy-Item -LiteralPath (Join-Path $source $name) -Destination $staged -Force }
# A folder unzipped from a download carries the "came from the internet" mark, which makes Windows ask
# before running a program. The installed copies do not carry it. This script checks nothing about the
# programs: verify the download first, as the guide says.
Get-ChildItem -LiteralPath $staged -File | ForEach-Object { Unblock-File -LiteralPath $_.FullName }

$wasRunning = [bool](Get-Installed | Where-Object { $_.ProcessName -eq 'enye' })
$hadPrevious = Test-Path -LiteralPath $target
Stop-Enye
try {
    if ($hadPrevious) {
        if (Test-Path -LiteralPath $previous) { Remove-Item -LiteralPath $previous -Recurse -Force }
        Move-Item -LiteralPath $target -Destination $previous
    }
    Move-Item -LiteralPath $staged -Destination $target
}
catch {
    # Put back what there was, and leave it running if it was.
    if ($hadPrevious -and -not (Test-Path -LiteralPath $target) -and (Test-Path -LiteralPath $previous)) { Move-Item -LiteralPath $previous -Destination $target }
    if ($wasRunning -and (Test-Path -LiteralPath $agent)) { Start-Process -FilePath $agent }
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
