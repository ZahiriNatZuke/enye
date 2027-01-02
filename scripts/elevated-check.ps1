# Checks, on a real desktop, what an Enye that runs as administrator does and does not do. It cannot run in CI: it
# needs a person to accept the elevation prompts of Windows and to type on the real keyboard, because an Enye that
# runs as administrator takes keys from the keyboard only.
#
# Run it yourself from a normal PowerShell window, not an elevated one: this script plays the program without
# administrator rights. It asks for elevation seven times and says what each one is for.
#
# What it changes on the computer, and puts back at the end:
#   - installs Enye in Program Files from the programs in -Folder (and removes it again, unless -KeepInstalled);
#   - closes the Enye that is running and starts it again at the end;
#   - replaces the settings file of Enye with test settings; the real file is restored byte for byte.
#
# usage: pwsh scripts/elevated-check.ps1 -Folder <folder with enye.exe and enye-settings.exe> -Here
param([Parameter(Mandatory)][string]$Folder, [switch]$Here, [switch]$KeepInstalled, [string]$Report = (Join-Path ([System.IO.Path]::GetTempPath()) 'enye-elevated-check.txt'))
$ErrorActionPreference = 'Stop'
if (-not $Here) { throw 'This check closes a running Enye, installs one in Program Files and asks for administrator rights seven times. Pass -Here on a computer where that is fine.' }
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if ($isAdmin) { throw 'Run this from a normal PowerShell window, not from one opened as administrator: it plays the program without those rights.' }

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class EnyeToken {
  [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
  [DllImport("advapi32.dll")] static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);
  [DllImport("advapi32.dll")] static extern bool GetTokenInformation(IntPtr token, int cls, out uint info, uint len, out uint needed);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
  // "normal", "elevated", or "denied" when a program without administrator rights may not even look (so: elevated).
  public static string Elevation(uint pid) {
    IntPtr process = OpenProcess(0x1000, false, pid);
    if (process == IntPtr.Zero) return "denied";
    IntPtr token;
    if (!OpenProcessToken(process, 0x0008, out token)) { CloseHandle(process); return "denied"; }
    uint elevated, needed;
    bool ok = GetTokenInformation(token, 20, out elevated, 4, out needed);
    CloseHandle(token); CloseHandle(process);
    return !ok ? "denied" : elevated != 0 ? "elevated" : "normal";
  }
}
'@

$folder = (Resolve-Path -LiteralPath $Folder).Path
$built = Join-Path $folder 'enye.exe'
$installer = Join-Path $PSScriptRoot 'install.ps1'
$programFiles = [Environment]::GetFolderPath('ProgramFiles')
$installed = Join-Path $programFiles 'Enye\enye.exe'
$installedSettings = Join-Path $programFiles 'Enye\enye-settings.exe'
$settingsDir = Join-Path ([Environment]::GetFolderPath('ApplicationData')) 'Enye'
$settingsFile = Join-Path $settingsDir 'config.json'
$work = Join-Path ([System.IO.Path]::GetTempPath()) "enye-elevated-check-$PID"
# The installer is run with the PowerShell that every Windows has.
$shell = Join-Path ([Environment]::GetFolderPath('System')) 'WindowsPowerShell\v1.0\powershell.exe'
$failures = 0
$prompt = 0
Set-Content -LiteralPath $Report -Value "Enye as administrator, manual check, $(Get-Date -Format 'yyyy-MM-dd HH:mm')"

function Say([string]$text) { $text | Out-Host; Add-Content -LiteralPath $Report -Value $text }
function Check([string]$name, [bool]$ok, [string]$detail = '') {
    if (-not $ok) { $script:failures++ }
    Say ("{0}  {1}{2}" -f $(if ($ok) { 'PASS' } else { 'FAIL' }), $name, $(if ($detail) { ": $detail" } else { '' }))
}
function Step([string]$text) { Say ''; Say "== $text" }
# Starts a program as administrator: Windows shows its elevation prompt, which only a person can accept.
function Elevated([string]$file, [string[]]$arguments, [string]$why, [switch]$Wait) {
    $script:prompt++
    Say ">> Elevation prompt $($script:prompt) of 7: $why. Accept it."
    $named = @{ FilePath = $file; Verb = 'RunAs'; PassThru = $true }
    if ($arguments) { $named.ArgumentList = $arguments }
    try { $process = Start-Process @named } catch { Say "   not started: $($_.Exception.Message)"; return $null }
    if ($Wait -and -not $process.WaitForExit(180000)) { Say '   it did not end within three minutes' }
    $process
}
# What the running Enye says about itself, asked by this process, which has no administrator rights.
function State { $said = (& $built --state | Out-String); @{ Code = $LASTEXITCODE; Text = $said; First = ($said -split "`r?`n")[0] } }
function Wait-State([scriptblock]$until, [int]$seconds) {
    $deadline = (Get-Date).AddSeconds($seconds)
    do { $state = State; if (& $until $state) { return $state }; Start-Sleep -Milliseconds 500 } while ((Get-Date) -lt $deadline)
    $state
}
function Line($state, [string]$about) { ($state.Text -split "`r?`n" | Where-Object { $_ -match $about } | Select-Object -First 1) }
function Agents { @(Get-Process enye -ErrorAction SilentlyContinue) }
function Write-Settings([string]$json) { [System.IO.File]::WriteAllText($settingsFile, $json) }
function Reload { & $built --reload | Out-Null; Start-Sleep -Milliseconds 3000 }
function Folder-Print {
    (Get-ChildItem -LiteralPath $settingsDir -File | Where-Object Name -ne 'config.json' | Sort-Object Name |
        ForEach-Object { "$($_.Name)=$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.Substring(0, 12))" }) -join ' '
}
function Settings-Windows { @(Get-Process enye-settings -ErrorAction SilentlyContinue) }
function Wait-Settings-Window([int]$seconds) {
    $deadline = (Get-Date).AddSeconds($seconds)
    do { Start-Sleep -Milliseconds 500; $found = Settings-Windows } while (-not $found -and (Get-Date) -lt $deadline)
    $found
}
# A text box of this script, with the instruction written in the window itself. The person types the gesture in it
# and the script reads what arrived. A wrong result clears the box and asks again, up to three times.
function Typed([string]$ask, [scriptblock]$good, [int]$seconds = 60) {
    $form = New-Object System.Windows.Forms.Form -Property @{ Text = 'Enye check'; Width = 760; Height = 230; TopMost = $true; StartPosition = 'CenterScreen' }
    $label = New-Object System.Windows.Forms.Label -Property @{ Left = 12; Top = 10; Width = 720; Height = 90; Text = $ask; Font = (New-Object System.Drawing.Font('Segoe UI', 13)) }
    $box = New-Object System.Windows.Forms.TextBox -Property @{ Left = 12; Top = 110; Width = 720; Font = (New-Object System.Drawing.Font('Segoe UI', 18)) }
    $form.Controls.Add($label); $form.Controls.Add($box); $form.Show(); $form.Activate(); $box.Focus() | Out-Null
    Say ">> $ask  (in the window that opened; up to three tries)"
    $last = ''
    foreach ($try in 1..3) {
        $deadline = (Get-Date).AddSeconds($seconds); $last = ''; $since = Get-Date
        while ((Get-Date) -lt $deadline) {
            [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 50
            if ($box.Text -ne $last) { $last = $box.Text; $since = Get-Date }
            # Done when something was typed and nothing changed for two seconds.
            if ($last -and ((Get-Date) - $since).TotalSeconds -gt 2) { break }
        }
        if ((& $good $last) -or $try -eq 3) { break }
        Say "   try ${try}: the box received '$last'"
        $label.Text = "That was not it (the box got '$last'). Once more, slowly: $ask"
        $box.Text = ''; $box.Focus() | Out-Null
    }
    $form.Close(); $form.Dispose()
    $last
}

# "My characters" of the N key: a planted text, which an Enye as administrator must never type, and one letter.
$testSettings = '{"trigger":"space","inputDelayMs":150,"sets":["es"],"sortByUsage":true,"gameMode":false,"atCaret":true,"trayIcon":true,"custom":{"n":["PLANTED","\u1e45"]}}'
$wasRunning = Agents | ForEach-Object { $_.Path } | Where-Object { $_ } | Select-Object -First 1
$realSettings = if (Test-Path -LiteralPath $settingsFile) { [System.IO.File]::ReadAllBytes($settingsFile) } else { $null }
$filesBefore = if (Test-Path -LiteralPath $settingsDir) { @(Get-ChildItem -LiteralPath $settingsDir -File | ForEach-Object Name) } else { @() }
New-Item -ItemType Directory -Force $work, $settingsDir | Out-Null

try {
    if (Agents) { & $built --quit | Out-Null; Start-Sleep -Milliseconds 1500 }
    if (Agents) { throw 'An Enye is still running and did not close. Exit it from its icon and run this again.' }

    Step 'Opened as administrator from a folder anybody can change, Enye refuses'
    $process = Elevated $built @() 'Enye from the build folder. It must show a message saying it does not run from there: read it and press OK' -Wait
    Check 'it ends with exit code 1 and nothing stays running' ($process -and $process.HasExited -and $process.ExitCode -eq 1 -and -not (Agents)) "exit code $(if ($process) { $process.ExitCode })"

    Step 'Installed for all users, in Program Files'
    $packed = Join-Path $work 'packed\Enye'
    New-Item -ItemType Directory -Force $packed | Out-Null
    Copy-Item -LiteralPath $built, (Join-Path $folder 'enye-settings.exe') -Destination $packed
    $zip = Join-Path $work 'Enye-check-portable-x64.zip'
    Compress-Archive -Path $packed -DestinationPath $zip
    $sum = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash
    # As the guide says: the zip and the installer go first to a folder inside Program Files, from the elevated
    # PowerShell, and are used from there.
    $steps = @"
`$ErrorActionPreference = 'Stop'
`$stage = [Environment]::GetFolderPath('ProgramFiles') + '\Enye-download'
New-Item -ItemType Directory -Path `$stage | Out-Null
try {
    Copy-Item -LiteralPath '$zip' -Destination (`$stage + '\Enye.zip')
    Copy-Item -LiteralPath '$installer' -Destination (`$stage + '\install.ps1')
    & icacls.exe `$stage /setowner '*S-1-5-32-544' /T /C /Q | Out-Null
    & (`$stage + '\install.ps1') -AllUsers -Zip (`$stage + '\Enye.zip') -Sha256 $sum
}
finally { Remove-Item -LiteralPath `$stage -Recurse -Force }
"@
    $encoded = [Convert]::ToBase64String([System.Text.Encoding]::Unicode.GetBytes($steps))
    $process = Elevated $shell @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-EncodedCommand', $encoded) 'the installer, which copies Enye to Program Files' -Wait
    Check 'the installer ends well and the two programs are there' ($process -and $process.ExitCode -eq 0 -and (Test-Path -LiteralPath $installed) -and (Test-Path -LiteralPath $installedSettings)) "exit code $(if ($process) { $process.ExitCode })"
    if (-not (Test-Path -LiteralPath $installed)) { throw 'Enye was not installed in Program Files: the rest of the check cannot run.' }
    & $installed --check-folder | Out-Null
    Check 'the installed copy says only administrators can change it' ($LASTEXITCODE -eq 0) "exit code $LASTEXITCODE"
    Check 'the installer did not start Enye' (-not (Agents))

    Step 'Running as administrator'
    Write-Settings $testSettings
    $print = Folder-Print
    [void](Elevated $installed @() 'Enye itself, from Program Files')
    $state = Wait-State { param($s) $s.Code -eq 0 } 90
    Check 'it runs and says it runs as administrator' ($state.First -eq 'running' -and $state.Text -match 'as administrator\s+yes' -and $state.Text -match 'listening\s+yes') "$($state.First) / $(Line $state 'as administrator') / $(Line $state 'listening')"
    $agent = Agents | Select-Object -First 1
    $rights = if ($agent) { [EnyeToken]::Elevation([uint32]$agent.Id) } else { 'no process' }
    Check 'its process really has administrator rights' ($rights -in 'elevated', 'denied') $rights
    Check 'its icon is in the notification area' ($state.Text -match 'tray icon\s+yes') (Line $state 'tray icon')

    Step 'Keys sent by a program do nothing'
    $probe = (& $built --probe space n 700 | Out-String).Trim()
    Check 'a gesture injected by a program without rights opens no bar and types only what it sent' ($probe -match 'text="n "' -and $probe -match 'bar=false') $probe

    Step 'Keys of the keyboard work, with every way of opening the bar'
    # A person repeats the gesture, moves the choice or lets the letter repeat: what must hold is that an accented
    # character of the N key arrived (the one added by hand or the one of the Spanish set) and that nothing but
    # those and the letter itself did. The text planted in the settings has other letters.
    $accents = [string][char]0x1E45 + [string][char]0xF1
    $good = { param($text) $text -match "[$accents]" -and $text -notmatch "[^n $accents]" }
    $ways = @(
        @{ Trigger = 'space'; Ask = 'Hold the N key down, press Space, then release both.'; Elevated = $true },
        @{ Trigger = 'arrows'; Ask = 'Hold the N key down, press the RIGHT ARROW, then release both.' },
        @{ Trigger = 'hold'; Ask = 'Hold the N key down and wait until the bar appears (about one second). Press the RIGHT ARROW once. Release N.'; Elevated = $true },
        @{ Trigger = 'both'; Ask = 'Hold the N key down, press Space, then release both.' }
    )
    foreach ($way in $ways) {
        Write-Settings ($testSettings -replace '"trigger":"space"', ('"trigger":"' + $way.Trigger + '","holdDelayMs":500'))
        Reload
        $typed = Typed $way.Ask $good
        Check "activation '$($way.Trigger)': the gesture typed by a person inserts an accented character, and never a text planted in the settings" (& $good $typed) "the box received '$typed'"
        if ($way.Elevated) {
            Say ">> Now the same where only an Enye with administrator rights reaches: open the Task Manager (Ctrl+Shift+Esc), click its search box and do this: $($way.Ask)"
            $answer = Read-Host '   Did the bar open and the character get typed there? (y/n)'
            Check "activation '$($way.Trigger)': the gesture works inside a window that runs as administrator" ($answer -match '^[ysYS]') "answered '$answer'"
        }
    }
    Write-Settings $testSettings
    Reload

    Step 'Nothing is written'
    Start-Sleep -Seconds 4
    Check 'no file of the settings folder appeared or changed after picking characters' ((Folder-Print) -eq $print) "before [$print] after [$(Folder-Print)]"
    Write-Settings '{ not json'
    Reload
    Check 'a damaged settings file is left as it is, not renamed' ((Get-Content -LiteralPath $settingsFile -Raw) -eq '{ not json' -and (Folder-Print) -eq $print) "folder [$(Folder-Print)]"

    Step 'The settings are read with the rights of the desktop, and asked for by a normal program'
    Write-Settings ($testSettings -replace '"trayIcon":true', '"trayIcon":false')
    # Only administrators may read the file now: this process cannot, and the desktop cannot either.
    & icacls.exe $settingsFile /inheritance:r /grant:r '*S-1-5-32-544:(F)' | Out-Null
    $unreadable = $false; try { [void][System.IO.File]::ReadAllBytes($settingsFile) } catch { $unreadable = $true }
    Reload
    $state = State
    Check 'a file only administrators can read is not read: the settings in memory stay' ($unreadable -and $state.Text -match 'tray icon\s+yes') "unreadable without rights $unreadable; $(Line $state 'tray icon')"
    & icacls.exe $settingsFile /reset | Out-Null
    Reload
    $state = State
    Check 'readable again, a reload asked by a normal program is applied' ($state.Text -match 'tray icon\s+no') (Line $state 'tray icon')
    Write-Settings $testSettings
    Reload

    Step 'Pause, resume and the settings window, asked by a normal program'
    & $built --pause | Out-Null; Start-Sleep -Milliseconds 700
    $paused = (State).First
    & $built --resume | Out-Null; Start-Sleep -Milliseconds 700
    $resumed = (State).First
    Check 'pausing and resuming reach the copy that runs as administrator' ($paused -eq 'paused' -and $resumed -eq 'running') "$paused, then $resumed"
    & $built --open | Out-Null
    $windows = Wait-Settings-Window 20
    $rights = @($windows | ForEach-Object { [EnyeToken]::Elevation([uint32]$_.Id) }) -join ', '
    Check 'the settings window it opens has no administrator rights' ($rights -eq 'normal') $(if ($rights) { $rights } else { 'no window' })
    Settings-Windows | ForEach-Object { Stop-Process -Id $_.Id -Force }
    Start-Sleep -Milliseconds 800

    Step 'The settings window opened as administrator steps down by itself'
    [void](Elevated $installedSettings @() 'the settings window, opened as administrator on purpose' -Wait)
    $windows = Wait-Settings-Window 20
    $rights = @($windows | ForEach-Object { [EnyeToken]::Elevation([uint32]$_.Id) }) -join ', '
    Check 'the window that stays has no administrator rights' ($rights -eq 'normal') $(if ($rights) { $rights } else { 'no window' })
    Settings-Windows | ForEach-Object { Stop-Process -Id $_.Id -Force }

    Step 'Closed by a normal program; the self-test refuses as administrator'
    & $built --quit | Out-Null; Start-Sleep -Milliseconds 2000
    Check 'closing reaches the copy that runs as administrator' (-not (Agents))
    $process = Elevated $installed @('--selftest', 'restricted') 'the self-test of Enye, which must refuse at once' -Wait
    Check 'the self-test does not run as administrator' ($process -and $process.ExitCode -eq 2) "exit code $(if ($process) { $process.ExitCode })"

    Step 'Opened as administrator while a copy without those rights runs'
    Start-Process -FilePath $installed
    $state = Wait-State { param($s) $s.Code -eq 0 } 20
    Check 'a copy without administrator rights runs and says so' ($state.Text -match 'as administrator\s+no') (Line $state 'as administrator')
    [void](Elevated $installed @() 'Enye again. It must say that a copy without administrator rights is running and ask whether to close it: answer Yes')
    $state = Wait-State { param($s) $s.Text -match 'as administrator\s+yes' } 90
    Check 'after answering Yes, the copy that runs is the one with administrator rights' ($state.Text -match 'as administrator\s+yes') (Line $state 'as administrator')
}
catch {
    $failures++
    Say "FAIL  the check stopped: $($_.Exception.Message)"
}
finally {
    Say ''
    Say '== Putting things back'
    try { & icacls.exe $settingsFile /reset 2>$null | Out-Null } catch { }
    if (Agents) { & $built --quit | Out-Null; Start-Sleep -Milliseconds 2000 }
    Settings-Windows | Where-Object { $_.Path -and $_.Path.StartsWith("$programFiles\", [System.StringComparison]::OrdinalIgnoreCase) } | ForEach-Object { Stop-Process -Id $_.Id -Force }
    if ($null -ne $realSettings) { [System.IO.File]::WriteAllBytes($settingsFile, $realSettings) } else { Remove-Item -LiteralPath $settingsFile -Force -ErrorAction SilentlyContinue }
    Get-ChildItem -LiteralPath $settingsDir -File -ErrorAction SilentlyContinue | Where-Object { $_.Name -notin $filesBefore } | ForEach-Object { Say "   removing a file that was not there before: $($_.Name)"; Remove-Item -LiteralPath $_.FullName -Force }
    Say '   the settings file of Enye is as it was'
    if ((Test-Path -LiteralPath $installed) -and -not $KeepInstalled) {
        [void](Elevated $shell @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$installer`"", '-AllUsers', '-Uninstall') 'removing the Enye that was installed in Program Files' -Wait)
        Check 'Enye is gone from Program Files' (-not (Test-Path -LiteralPath $installed))
    }
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    if ($wasRunning -and (Test-Path -LiteralPath $wasRunning) -and -not (Agents)) { Start-Process -FilePath $wasRunning; Say "   started again: $wasRunning" }
}
Say ''
Say $(if ($failures) { "RESULT failed ($failures)" } else { 'RESULT ok' })
"The report is in $Report" | Out-Host
if ($failures) { exit 1 }
