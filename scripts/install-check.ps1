# Checks install.ps1 from start to finish: a first install, an update that leaves nothing of the previous program, a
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
function Install([string]$switch) {
    # In a child process, so that the folders it is pointed at never leak into this one. The switch travels by
    # name: an array of "-Name" strings would be taken as plain values, not as switches.
    $said = pwsh -NoProfile -Command {
        param($root, $installer, $source, $switch)
        $env:LOCALAPPDATA = Join-Path $root 'local'; $env:APPDATA = Join-Path $root 'roaming'
        $named = @{ $switch = $true }
        try { & $installer -Source $source @named 2>&1 | Out-String } catch { "THREW: $($_.Exception.Message)" }
    } -args $root, $installer, $source, $switch
    ($said | Out-String).Trim()
}
try {
    # As a folder unzipped from a download: the programs carry the mark that makes Windows ask before running them.
    $downloaded = Join-Path $root 'downloaded'
    New-Item -ItemType Directory $downloaded | Out-Null
    Copy-Item (Join-Path $source 'enye.exe'), (Join-Path $source 'enye-settings.exe') $downloaded
    Set-Content -Path (Join-Path $downloaded 'enye.exe') -Stream Zone.Identifier -Value "[ZoneTransfer]`nZoneId=3"
    $source = $downloaded

    $said = Install 'NoStart'
    Check 'a first install copies both programs' ((Test-Path "$target\enye.exe") -and (Test-Path "$target\enye-settings.exe") -and -not (Test-Path "$target.new")) $said
    Check 'the copies do not carry the download mark' (-not (Get-Item "$target\enye.exe" -Stream Zone.Identifier -ErrorAction SilentlyContinue))
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu 'Enye.lnk'))
    Check 'the Start menu entry starts Enye and shows its settings' ($link.TargetPath -eq "$target\enye.exe" -and $link.Arguments -eq '--open') "$($link.TargetPath) $($link.Arguments)"

    $list = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Enye'
    $entry = Get-ItemProperty $list -ErrorAction SilentlyContinue
    Check 'Windows lists it with its publisher and version' ($entry.Publisher -eq 'Enye' -and $entry.DisplayVersion -eq (Get-Item "$target\enye.exe").VersionInfo.ProductVersion) "$($entry.Publisher) $($entry.DisplayVersion)"

    Set-Content "$target\from-before.txt" 'the program that was installed'
    $said = Install 'NoStart'
    Check 'an update leaves nothing of the previous program' (-not (Test-Path "$target.previous") -and -not (Test-Path "$target.new") -and (Test-Path "$target\enye.exe") -and -not (Test-Path "$target\from-before.txt")) $said

    # A program that cannot be moved must not leave the folder half replaced. Here a file of it is held open the
    # way a program that is still running holds it: it can be read and run, and its folder cannot be renamed.
    Set-Content "$target\from-before.txt" 'the program that is in use'
    $held = [System.IO.File]::Open("$target\enye.exe", 'Open', 'Read', 'Read')
    try { $said = Install 'NoStart' } finally { $held.Close() }
    Check 'a failure halfway puts the previous program back and says so' ((Test-Path "$target\from-before.txt") -and (Test-Path "$target\enye.exe") -and $said -match 'previous one was put back') $said
    Check 'and no Enye was left running by a check that asked for none' (-not (Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$root\*" }))

    # A portable copy unzipped in that same place: its settings are inside the folder.
    New-Item -ItemType Directory "$target\data" | Out-Null
    Set-Content "$target\portable" ''; Set-Content "$target\data\config.json" 'mine'
    $said = (Install 'NoStart') + (Install 'Uninstall')
    Check 'a portable copy and its settings are left alone' ((Get-Content "$target\data\config.json" -ErrorAction SilentlyContinue) -eq 'mine' -and $said -match 'Nothing was changed') $said
    Remove-Item "$target\portable", "$target\data" -Recurse -Force

    $said = Install 'Uninstall'
    Check 'and the entry of the list of installed programs' (-not (Test-Path $list))
    Check 'uninstalling removes the program, what it kept aside and the Start menu entry' (-not (Test-Path $target) -and -not (Test-Path "$target.previous") -and -not (Test-Path "$target.new") -and -not (Test-Path (Join-Path $menu 'Enye.lnk'))) $said

    # The copy that is to be run as administrator: from the release zip into Program Files. It writes in the real
    # Program Files, so it runs only on the CI machine, which is an administrator and is thrown away afterwards.
    & (Join-Path $downloaded 'enye.exe') --check-folder | Out-Null
    Check 'a copy outside Program Files says it is not protected' ($LASTEXITCODE -eq 1) "exit code $LASTEXITCODE"
    $admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if (-not $env:CI -or -not $admin) {
        'SKIP  the install for all users: it is checked only in CI, as administrator'
    }
    else {
        $programFiles = [Environment]::GetFolderPath('ProgramFiles')
        $all = Join-Path $programFiles 'Enye'
        $allLink = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Enye.lnk'
        function InstallAll([hashtable]$named) {
            $said = pwsh -NoProfile -Command {
                param($installer, $named)
                try { & $installer -AllUsers @named 2>&1 | Out-String } catch { "THREW: $($_.Exception.Message)" }
            } -args $installer, $named
            ($said | Out-String).Trim()
        }
        function Leftovers { @(Get-ChildItem -LiteralPath $programFiles -Directory | Where-Object { $_.Name -like 'Enye.installing-*' -or $_.Name -like 'Enye.replaced-*' }).Count }
        # The release zip: a folder with the two programs and the marker of the portable copy.
        $packed = Join-Path $root 'packed\Enye'
        New-Item -ItemType Directory -Force $packed | Out-Null
        Copy-Item (Join-Path $downloaded 'enye.exe'), (Join-Path $downloaded 'enye-settings.exe') $packed
        Set-Content (Join-Path $packed 'portable') ''
        $zip = Join-Path $root 'Enye-check-portable-x64.zip'
        Compress-Archive -Path $packed -DestinationPath $zip
        $sum = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash

        $said = InstallAll @{ Zip = $zip; Sha256 = $sum }
        Check 'for all users: a zip in a folder other programs can change is refused before it is opened' (-not (Test-Path $all) -and $said -match 'has to be in a folder inside Program Files' -and (Leftovers) -eq 0) $said

        # As the guide says: the zip goes to a folder inside Program Files, owned by the administrators group.
        $download = Join-Path $programFiles 'Enye-check-download'
        New-Item -ItemType Directory -Force $download | Out-Null
        Copy-Item -LiteralPath $zip -Destination $download
        & icacls.exe $download /setowner '*S-1-5-32-544' /T /C /Q | Out-Null
        $zip = Join-Path $download (Split-Path $zip -Leaf)

        $said = InstallAll @{ Zip = $zip; Sha256 = ('0' * 64) }
        Check 'for all users: a zip that is not the one of the given SHA-256 is not installed' (-not (Test-Path $all) -and $said -match 'Nothing was installed' -and (Leftovers) -eq 0) $said

        $said = InstallAll @{ Zip = $zip; Sha256 = $sum }
        $files = @(Get-ChildItem -LiteralPath $all -ErrorAction SilentlyContinue | ForEach-Object Name) -join ','
        Check 'for all users: the two programs land in Program Files, and nothing else' ($files -eq 'enye-settings.exe,enye.exe' -and (Leftovers) -eq 0) "$files | $said"
        & "$all\enye.exe" --check-folder | Out-Null
        Check 'for all users: the installed copy says only administrators can change it' ($LASTEXITCODE -eq 0) "exit code $LASTEXITCODE"
        $owner = (Get-Acl -LiteralPath "$all\enye.exe").GetOwner([Security.Principal.SecurityIdentifier]).Value
        Check 'for all users: the copy belongs to the administrators group' ($owner -eq 'S-1-5-32-544') $owner
        $link = (New-Object -ComObject WScript.Shell).CreateShortcut($allLink)
        Check 'for all users: the Start menu entry is the one of every user' ((Test-Path $allLink) -and $link.TargetPath -eq "$all\enye.exe" -and $link.Arguments -eq '--open') "$($link.TargetPath) $($link.Arguments)"
        Check 'for all users: Enye was not started' (-not (Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$all\*" }))

        $said = InstallAll @{ LogonTask = $true }
        $task = Get-ScheduledTask -TaskName 'Enye (administrator)' -ErrorAction SilentlyContinue
        Check 'for all users: the sign-in task opens the installed copy with the highest rights' ($task -and $task.Actions[0].Execute -eq "$all\enye.exe" -and "$($task.Principal.RunLevel)" -eq 'Highest') "$($task.Actions[0].Execute) $($task.Principal.RunLevel) | $said"

        # With a copy installed, a wrong value must leave that copy exactly as it was.
        Set-Content "$all\from-before.txt" 'the program that was installed'
        $said = InstallAll @{ Zip = $zip; Sha256 = ('0' * 64) }
        Check 'for all users: a wrong SHA-256 leaves the installed copy untouched' ((Test-Path "$all\from-before.txt") -and (Test-Path "$all\enye.exe") -and (Test-Path "$all\enye-settings.exe") -and $said -match 'Nothing was installed' -and (Leftovers) -eq 0) $said

        # An update while that copy runs: it is asked to leave, by itself, and no previous version is kept.
        Start-Process "$all\enye.exe"; Start-Sleep -Milliseconds 1500
        $ran = [bool](Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$all\*" })
        $said = InstallAll @{ Zip = $zip; Sha256 = ('0' * 64) }
        Check 'for all users: a wrong SHA-256 does not even close the copy that runs' ($ran -and [bool](Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$all\*" }) -and (Test-Path "$all\from-before.txt") -and (Leftovers) -eq 0) $said
        $said = InstallAll @{ Zip = $zip; Sha256 = $sum }
        Check 'for all users: an update closes the installed copy and keeps nothing of the previous one' ($ran -and -not (Test-Path "$all\from-before.txt") -and (Test-Path "$all\enye.exe") -and (Leftovers) -eq 0 -and -not (Get-Process enye -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$all\*" })) "ran before $ran | $said"

        Set-Content "$all\from-before.txt" 'the program that is in use'
        $held = [System.IO.File]::Open("$all\enye.exe", 'Open', 'Read', 'Read')
        try { $said = InstallAll @{ Zip = $zip; Sha256 = $sum } } finally { $held.Close() }
        Check 'for all users: a failure halfway leaves the previous program in place' ((Test-Path "$all\from-before.txt") -and (Test-Path "$all\enye.exe") -and $said -match 'THREW' -and (Leftovers) -eq 0) $said

        Remove-Item -LiteralPath $download -Recurse -Force
        $said = InstallAll @{ Uninstall = $true }
        Check 'for all users: uninstalling removes the program, its Start menu entry and the sign-in task' (-not (Test-Path $all) -and -not (Test-Path $allLink) -and -not (Get-ScheduledTask -TaskName 'Enye (administrator)' -ErrorAction SilentlyContinue)) $said
    }
}
finally {
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
if ($failures) { "RESULT failed ($failures)"; exit 1 }
'RESULT ok'
