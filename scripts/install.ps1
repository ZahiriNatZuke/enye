# Copies Enye to %LOCALAPPDATA%\Programs\Enye for the current user (no administrator), adds it to the Start
# menu and starts it. By default it takes dist\Enye (made by package.ps1); -Source points at another folder,
# for example the unzipped release. The previous program is removed once the
# new one runs, and the settings of the user are never touched.
# If anything fails halfway, the previous program is put back and started again: Enye is never left stopped.
# -Uninstall stops Enye and removes the program folder, the Start menu entry, the start-with-Windows entry and
# the cache of the settings window; -Purge also removes the configuration in %APPDATA%\Enye.
#
# -AllUsers installs Enye in Program Files instead, from the release zip, for an Enye that is to be run as
# administrator: that copy must live where only administrators can change it. It needs an elevated PowerShell,
# the zip and its SHA-256 as published with the release:
#   install.ps1 -AllUsers -Zip <Enye-x.y.z-portable-x64.zip> -Sha256 <value> [-LogonTask]
#   install.ps1 -AllUsers -LogonTask     (only the task, for a copy already installed)
#   install.ps1 -AllUsers -Uninstall
# -LogonTask adds a scheduled task that opens that copy as administrator when the account running this signs in.
# The zip has to be already in a folder inside Program Files that only administrators can change (the guide says
# how to download it there): it is read once, checked in memory and only then unpacked. Nothing from the download
# is run, no user profile is touched, no previous version is kept and Enye is not started.
param([string]$Source, [switch]$Uninstall, [switch]$Purge, [switch]$NoStart, [switch]$AllUsers, [string]$Zip, [string]$Sha256, [switch]$LogonTask)
$ErrorActionPreference = 'Stop'

if ($AllUsers) {
    # Before any command runs, and with nothing but .NET: commands come from PowerShell's own folder and from
    # Windows, never from the Documents of a user, where any program can leave a module with the name of one.
    $env:PSModulePath = $PSHOME + '\Modules;' + [Environment]::GetFolderPath('System') + '\WindowsPowerShell\v1.0\Modules'
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    if (-not ([Security.Principal.WindowsPrincipal]$identity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Installing for all users writes in Program Files: run this from an elevated PowerShell ("Run as administrator").'
    }
    # Folders as Windows gives them, not as environment variables say.
    $programFiles = [Environment]::GetFolderPath('ProgramFiles')
    $target = $programFiles + '\Enye'
    $agent = $target + '\enye.exe'
    $shortcut = [Environment]::GetFolderPath('CommonPrograms') + '\Enye.lnk'
    $icacls = [Environment]::GetFolderPath('System') + '\icacls.exe'
    $maxZipBytes = 200MB

    # Why somebody who is not an administrator could change this file or folder, or a folder above it up to
    # Program Files; nothing when nobody can. Administrators, SYSTEM and the Windows installer are the ones trusted.
    function Get-Unprotected([string]$path) {
        $trusted = 'S-1-5-32-544', 'S-1-5-18', 'S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464'
        # Writing, deleting, changing the permissions or the owner, and the generic forms of those.
        $changes = 0x2 -bor 0x4 -bor 0x10 -bor 0x40 -bor 0x100 -bor 0x10000 -bor 0x40000 -bor 0x80000 -bor 0x10000000 -bor 0x40000000
        $sid = [System.Security.Principal.SecurityIdentifier]
        $full = [System.IO.Path]::GetFullPath($path)
        if (-not $full.StartsWith($programFiles + '\', [System.StringComparison]::OrdinalIgnoreCase)) { return "$full is not inside $programFiles" }
        # From Program Files down: nothing below a folder is looked at before that folder is known to be safe.
        $steps = @()
        for ($item = $full; $item.Length -ge $programFiles.Length; $item = [System.IO.Path]::GetDirectoryName($item)) { $steps = , $item + $steps }
        foreach ($item in $steps) {
            $info = Get-Item -LiteralPath $item -Force
            if ($info.Attributes -band [System.IO.FileAttributes]::ReparsePoint) { return "$item is a link to somewhere else" }
            $acl = Get-Acl -LiteralPath $item
            if ($acl.GetOwner($sid).Value -notin $trusted) { return "the owner of $item is not the administrators group" }
            foreach ($rule in $acl.GetAccessRules($true, $true, $sid)) {
                if ($rule.AccessControlType -ne 'Allow' -or $rule.IdentityReference.Value -in $trusted) { continue }
                if ($rule.PropagationFlags -band [System.Security.AccessControl.PropagationFlags]::InheritOnly) { continue }
                if (([int]$rule.FileSystemRights) -band $changes) { return "$($rule.IdentityReference.Value) may change $item" }
            }
        }
    }
    $taskName = 'Enye (administrator)'
    # Opens the installed copy as administrator when this account signs in, with no prompt. The account is the
    # one Windows says is running this, not an environment variable.
    function Add-LogonTask {
        $why = Get-Unprotected $agent
        if ($why) { throw "The task would open a copy that somebody who is not an administrator can change ($why). Nothing was added." }
        $me = [Security.Principal.WindowsIdentity]::GetCurrent().Name
        Register-ScheduledTask -TaskName $taskName -Force `
            -Action (New-ScheduledTaskAction -Execute $agent) `
            -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $me) `
            -Principal (New-ScheduledTaskPrincipal -UserId $me -LogonType Interactive -RunLevel Highest) `
            -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)) | Out-Null
        "Enye will open as administrator when $me signs in (scheduled task ""$taskName"")."
    }
    function Get-Installed { Get-Process enye, enye-settings -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith("$target\", [System.StringComparison]::OrdinalIgnoreCase) } }
    # Only the copy already in Program Files is asked to leave, and only if nobody else could have changed it:
    # nothing from a download is ever run.
    function Close-Installed {
        if ((Test-Path -LiteralPath $agent) -and -not (Get-Unprotected $agent)) { try { & $agent --quit | Out-Null } catch { } }
        $deadline = (Get-Date).AddSeconds(5)
        while ((Get-Installed) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }
        -not (Get-Installed)
    }
    function Remove-Quietly([string]$path, [string]$what) {
        if (-not (Test-Path -LiteralPath $path)) { return }
        try { Remove-Item -LiteralPath $path -Recurse -Force } catch { }
        if (Test-Path -LiteralPath $path) { Write-Warning "$what could not be removed: delete $path by hand, as administrator." }
    }

    if ($Uninstall) {
        if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) { Unregister-ScheduledTask -TaskName $taskName -Confirm:$false }
        if (Test-Path -LiteralPath $target) {
            # A folder somebody else could change may hold a link that leads the removal elsewhere.
            $why = Get-Unprotected $target
            if ($why) { throw "The folder $target can be changed by somebody who is not an administrator ($why): look at what is in it and remove it by hand. The scheduled task, if there was one, was removed." }
            if (-not (Close-Installed)) { Get-Installed | Stop-Process -Force }
            Remove-Item -LiteralPath $target -Recurse -Force
        }
        Remove-Item -LiteralPath $shortcut -Force -ErrorAction SilentlyContinue
        "Enye removed from $target. The settings of each user stay in their profile."
        return
    }

    if ($LogonTask -and -not $Zip) {
        if (-not (Test-Path -LiteralPath $agent)) { throw "Enye is not installed in ${target}: install it first, with -Zip and -Sha256." }
        Add-LogonTask
        return
    }

    if (-not $Zip -or $Sha256 -notmatch '^[0-9a-fA-F]{64}$') {
        throw 'Give the release zip and its SHA-256, as published with the release: -Zip <file> -Sha256 <64 hexadecimal digits>.'
    }
    # The zip has to be where no other program can swap it or point its name somewhere else: this process would
    # open whatever is there with administrator rights.
    if (-not [System.IO.Path]::IsPathRooted($Zip)) { throw 'Give the full path of the zip, from the drive letter. Nothing was installed.' }
    $why = Get-Unprotected $Zip
    if ($why) {
        throw "The zip has to be in a folder inside Program Files that only administrators can change ($why). Download it there from the elevated PowerShell, as the guide says. Nothing was installed."
    }
    $zipPath = [System.IO.Path]::GetFullPath($Zip)
    if ((Get-Item -LiteralPath $zipPath -Force).Length -gt $maxZipBytes) { throw 'That file is too large to be a release of Enye. Nothing was installed.' }
    # Read once and checked in memory: what is unpacked is what was checked, and nothing is written before that.
    $bytes = [System.IO.File]::ReadAllBytes($zipPath)
    $hasher = [System.Security.Cryptography.SHA256]::Create()
    $found = [System.BitConverter]::ToString($hasher.ComputeHash($bytes)) -replace '-', ''
    $hasher.Dispose()
    if ($found -ne $Sha256) { throw "The zip is not the one that value belongs to: its SHA-256 is $found. Nothing was installed." }
    $existing = if (Test-Path -LiteralPath $target) { Get-Unprotected $target } else { $null }
    if ($existing) { throw "The Enye that is in $target can be changed by somebody who is not an administrator ($existing). Remove that folder by hand, as administrator, and run this again. Nothing was installed." }

    $staging = $programFiles + '\Enye.installing-' + [guid]::NewGuid().ToString('N')
    New-Item -ItemType Directory -Path $staging | Out-Null
    # What was moved aside, and whether the new copy took its place: a failure undoes exactly what was done.
    $replaced = $null
    $placed = $false
    try {
        $staged = $staging + '\release.zip'
        [System.IO.File]::WriteAllBytes($staged, $bytes)
        Expand-Archive -LiteralPath $staged -DestinationPath ($staging + '\unpacked')
        $new = $staging + '\new'
        New-Item -ItemType Directory -Path $new | Out-Null
        foreach ($name in 'enye.exe', 'enye-settings.exe') {
            $file = Get-ChildItem -LiteralPath ($staging + '\unpacked') -Recurse -File -Filter $name | Select-Object -First 1
            if (-not $file) { throw "$name is not in the zip. Nothing was installed." }
            # Only the two programs: without the marker of the portable copy, so the settings stay in each user's profile.
            Copy-Item -LiteralPath $file.FullName -Destination $new
        }
        if (-not (Close-Installed)) { throw "Enye is running from $target and did not close. Exit it from its icon and run this again. Nothing was installed." }
        if (Test-Path -LiteralPath $target) {
            $aside = $programFiles + '\Enye.replaced-' + [guid]::NewGuid().ToString('N')
            # A rename, which happens whole or not at all. Move-Item would copy and delete when it cannot rename,
            # and leave the folder half moved.
            [System.IO.Directory]::Move($target, $aside)
            $replaced = $aside
        }
        [System.IO.Directory]::Move($new, $target)
        $placed = $true
        # Owned by the administrators group, whoever the administrator running this is.
        & $icacls $target /setowner '*S-1-5-32-544' /T /C /Q | Out-Null
        & $agent --check-folder | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "The installed copy is not protected: somebody who is not an administrator can change $target or a folder above it. Nothing was installed." }
    }
    catch {
        # Back to what there was: the new copy goes, if it got there, and the previous one returns to its place.
        if ($placed) {
            try { Remove-Item -LiteralPath $target -Recurse -Force } catch { }
            if (Test-Path -LiteralPath $target) { Write-Warning "The copy that failed its check could not be removed: delete $target by hand, as administrator, and do not run it." }
        }
        if ($replaced -and -not (Test-Path -LiteralPath $target)) { try { [System.IO.Directory]::Move($replaced, $target) } catch { } }
        if ($replaced -and (Test-Path -LiteralPath $replaced)) { Write-Warning "The previous Enye could not be put back: it is in $replaced." }
        throw
    }
    finally {
        Remove-Quietly $staging 'What was unpacked for the installation'
    }
    # No previous version is kept: an older copy left in Program Files could be the one run as administrator.
    if ($replaced) { Remove-Quietly $replaced 'The previous version of Enye' }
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
    if ($LogonTask) { Add-LogonTask }
    return
}
$source = if ($Source) { (Resolve-Path -LiteralPath $Source).Path } else { Join-Path (Split-Path $PSScriptRoot -Parent) 'dist\Enye' }
$target = Join-Path $env:LOCALAPPDATA 'Programs\Enye'
$agent = Join-Path $target 'enye.exe'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$listKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Enye'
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

# A portable copy keeps the settings of the user inside its own folder, and this script replaces or removes that folder.
if ((Test-Path -LiteralPath (Join-Path $target 'portable')) -and -not $Purge) {
    throw "$target holds a portable Enye, with its settings inside. Move that folder elsewhere and run this again. Nothing was changed."
}

if ($Uninstall) {
    Stop-Enye
    Remove-ItemProperty -Path $runKey -Name 'Enye' -ErrorAction SilentlyContinue
    Remove-ItemProperty -Path $approvedKey -Name 'Enye' -ErrorAction SilentlyContinue
    Remove-Item -Path $listKey -Force -ErrorAction SilentlyContinue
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
# This script goes along, for the "Uninstall" of the list of installed programs.
Copy-Item -LiteralPath $PSCommandPath -Destination (Join-Path $staged 'install.ps1') -Force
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

# The list of installed programs of Windows: who publishes it, which version it is and how to remove it.
try {
    New-Item -Path $listKey -Force | Out-Null
    $powershell = Join-Path ([Environment]::GetFolderPath('System')) 'WindowsPowerShell\v1.0\powershell.exe'
    $entry = @{
        DisplayName = 'Enye'; Publisher = 'Enye'; DisplayIcon = $agent; InstallLocation = $target
        DisplayVersion = (Get-Item -LiteralPath $agent).VersionInfo.ProductVersion
        URLInfoAbout = 'https://github.com/ZahiriNatZuke/enye'
        UninstallString = "`"$powershell`" -NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $target 'install.ps1')`" -Uninstall"
    }
    foreach ($name in $entry.Keys) { Set-ItemProperty -Path $listKey -Name $name -Value $entry[$name] }
    foreach ($name in 'NoModify', 'NoRepair') { Set-ItemProperty -Path $listKey -Name $name -Value 1 -Type DWord }
}
catch { Write-Warning "Enye could not be added to the list of installed programs: $($_.Exception.Message)" }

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

# The previous program is only worth keeping while the new one has not been seen running.
$works = $true
if (-not $NoStart) {
    Start-Process -FilePath $agent
    Start-Sleep -Milliseconds 800
    $running = Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path }
    $elsewhere = $running | Where-Object { $_.Path -ne $agent }
    if ($elsewhere) { Write-Warning "Another copy of Enye is still running from $($elsewhere[0].Path). Close it and start $agent." }
    elseif (-not $running) { Write-Warning "Enye was copied but did not start. Run $agent." }
    $works = $running -and -not $elsewhere
}
if (Test-Path -LiteralPath $previous) {
    if ($works) {
        try { Remove-Item -LiteralPath $previous -Recurse -Force }
        catch { Write-Warning "The previous version could not be removed: it is in $previous and can be deleted. $($_.Exception.Message)" }
    }
    else { Write-Warning "The previous version is kept in $previous until the next update." }
}
"Enye installed in $target"
