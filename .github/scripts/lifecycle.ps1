# Installs, checks, installs again, replaces Windows Task Manager and back, and uninstalls the setup
# that `cargo xtask package` has made. Then it compares Windows with how it was before. It changes
# the PC, so it runs only on the throwaway machines of GitHub, as administrator.
#
# With -Earlier, the setup of an earlier version, it also updates that one: while its window is open,
# and while it is only an icon in the tray.
#
# The per-user copy is installed, checked and removed too, with the command of its entry: once while
# its app is open, which has to end first, and once while nothing runs.
param(
    [Parameter(Mandatory)] [string] $Setup,
    [string] $Earlier,
    [int] $TimeoutSeconds = 180
)
$ErrorActionPreference = 'Stop'
$Setup = (Resolve-Path $Setup).Path
$version = (Get-Item $Setup).VersionInfo.ProductVersion
$failures = [System.Collections.Generic.List[string]]::new()

$machine = Join-Path $env:ProgramFiles 'Tasklumen'
$perUser = Join-Path $env:LOCALAPPDATA 'Programs\Tasklumen'
$keys = @{
    Machine = 'HKLM:\SOFTWARE\Tasklumen'
    MachineEntry = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Tasklumen'
    UserEntry = 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Tasklumen'
    EventSource = 'HKLM:\SYSTEM\CurrentControlSet\Services\EventLog\Application\Tasklumen'
    TaskManager = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe'
}
$programs = 'tasklumen.exe', 'tl.exe', 'tasklumen-launcher.exe', 'tasklumen-elevate.exe',
    'tasklumen-service.exe', 'tasklumen-setup.exe', 'tasklumen-shim.exe'

function Check([bool] $condition, [string] $what) {
    if ($condition) { Write-Host "  ok    $what" } else { Write-Host "  FAIL  $what"; $failures.Add($what) }
}

# Starts a program, waits for it and returns its exit code. A program that hangs is ended.
function Invoke-Program([string] $program, [string[]] $words) {
    Write-Host "> $program $($words -join ' ')"
    $process = Start-Process $program $words -PassThru -NoNewWindow
    $null = $process.Handle
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        $process.Kill()
        return -1
    }
    $process.ExitCode
}

# A command line as the uninstall entry holds it: a quoted program, then words.
function Invoke-Line([string] $line) {
    if ($line -notmatch '^"([^"]+)"\s*(.*)$') { throw "not a command line: $line" }
    Invoke-Program $Matches[1] ($Matches[2] -split ' ' | Where-Object { $_ })
}

function Get-Value([string] $key, [string] $name) {
    (Get-ItemProperty $key -Name $name -ErrorAction SilentlyContinue).$name
}

# What Windows knows about us, to compare before and after.
function Get-Traces {
    [ordered]@{
        Folders = @($machine, $perUser | Where-Object { Test-Path $_ })
        Keys = @($keys.Machine, $keys.MachineEntry, $keys.UserEntry, $keys.EventSource |
            Where-Object { Test-Path $_ })
        Service = @(Get-Service TasklumenSvc -ErrorAction SilentlyContinue).Count
        Tasks = @(Get-ScheduledTask -TaskPath '\Tasklumen\' -ErrorAction SilentlyContinue).Count
        Debugger = "$(Get-Value $keys.TaskManager 'Debugger')"
        Shortcuts = @(Get-ChildItem "$env:ProgramData\Microsoft\Windows\Start Menu",
            "$env:APPDATA\Microsoft\Windows\Start Menu" -Recurse -Filter 'Tasklumen*.lnk' `
            -ErrorAction SilentlyContinue).Count
        Running = @(Get-Process | Where-Object { $_.Path -and $_.Path -like '*\Tasklumen\*' }).Count
    } | ConvertTo-Json -Compress
}

# Removes the copy for everybody as Windows does, and checks what is left.
function Uninstall-Machine {
    # As the app writes it when the user turns on the start with Windows.
    $run = 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run'
    if (-not (Test-Path $run)) { New-Item $run | Out-Null }
    Set-ItemProperty $run -Name Tasklumen -Value "`"$machine\tasklumen-launcher.exe`" --tray"
    $line = Get-Value $keys.MachineEntry 'QuietUninstallString'
    Check ($line -and (Invoke-Line $line) -eq 0) 'QuietUninstallString ends with 0'
    Check ($null -eq (Get-Value $run 'Tasklumen')) 'nothing starts with Windows any more'
    # Setup cannot remove its own running file: Windows removes what is left at the next start.
    $atRestart = @((Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager' `
        -Name PendingFileRenameOperations -ErrorAction SilentlyContinue).PendingFileRenameOperations |
        Where-Object { $_ } | ForEach-Object { $_ -replace '^(\*\d+)?\\\?\?\\', '' })
    $left = @(if (Test-Path $machine) { Get-ChildItem $machine -Recurse -Force | ForEach-Object FullName })
    $notPlanned = @($left | Where-Object { $_ -notin $atRestart })
    Write-Host "Left until the next start: $($left.Count), of which not planned: $($notPlanned -join ', ')"
    if ($notPlanned) { Write-Host "Planned: $($atRestart -join ', ')" }
    Check ($notPlanned.Count -eq 0) 'what is left goes at the next start'
    # There is no next start here.
    Remove-Item $machine -Recurse -Force -ErrorAction SilentlyContinue
}

function Show-Diagnostics {
    Write-Host '--- LastResult and Journal'
    Get-ItemProperty 'HKLM:\SOFTWARE\Tasklumen\Setup' -ErrorAction SilentlyContinue | Format-List | Out-Host
    Write-Host '--- Application log'
    # Throws instead of returning nothing once the source is gone.
    try {
        Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'Tasklumen' } -MaxEvents 20 `
            -ErrorAction Stop | Format-List TimeCreated, Id, Message | Out-Host
    } catch { Write-Host "  none: $($_.Exception.Message)" }
    Write-Host '--- Files'
    Get-ChildItem $machine, $perUser -Recurse -ErrorAction SilentlyContinue | Select-Object FullName, Length | Out-Host
}

Write-Host "Setup $Setup, version $version"
$before = Get-Traces
Write-Host "Before: $before"

Write-Host "`n== Install for everybody"
Check ((Invoke-Program $Setup '--silent', '--machine', '--no-update-check') -eq 0) 'setup ends with 0'
$app = Join-Path $machine "app-$version"
foreach ($name in $programs) { Check (Test-Path (Join-Path $app $name)) "app-$version\$name" }
Check (Test-Path (Join-Path $app 'files.lst')) 'files.lst'
Check (Test-Path (Join-Path $machine 'tasklumen-launcher.exe')) 'launcher at its stable path'
# The shim is tl.exe there, so that other programs can name one path for every version.
Check (Test-Path (Join-Path $machine 'tl.exe')) 'shim at its stable path'
Check ((Get-Value $keys.Machine 'CurrentVersion') -eq $version) 'CurrentVersion'
Check ("$(Get-Value $keys.Machine 'InstallDir')".TrimEnd('\') -eq $machine) 'InstallDir'
Check ((Get-Value $keys.MachineEntry 'DisplayName') -eq 'Tasklumen') 'entry: DisplayName without a version'
Check ((Get-Value $keys.MachineEntry 'DisplayVersion') -eq $version) 'entry: DisplayVersion'
Check ((Get-Value $keys.MachineEntry 'Publisher') -eq 'Solvaris') 'entry: Publisher'
Check ([bool](Get-Value $keys.MachineEntry 'QuietUninstallString')) 'entry: QuietUninstallString'
Check (Test-Path $keys.EventSource) 'event source'
$service = Get-CimInstance Win32_Service -Filter "Name='TasklumenSvc'"
Check ([bool]$service) 'service exists'
Check ($service -and $service.PathName -like "*app-$version\tasklumen-service.exe*") 'service runs the new file'
Check ($service -and $service.State -eq 'Stopped') 'service is stopped again'
# Only SYSTEM and administrators may change what runs with their rights.
$acl = Get-Acl $machine -ErrorAction SilentlyContinue
$writers = $acl.Access | Where-Object {
    $_.AccessControlType -eq 'Allow' -and
    ($_.FileSystemRights -band [System.Security.AccessControl.FileSystemRights]'Write, Delete, ChangePermissions, TakeOwnership') -and
    $_.IdentityReference.Value -notin 'NT AUTHORITY\SYSTEM', 'BUILTIN\Administrators'
}
Check ($acl -and -not $writers) 'nobody else may write in the folder'
Check ($acl -and $acl.Owner -in 'NT AUTHORITY\SYSTEM', 'BUILTIN\Administrators', 'NT SERVICE\TrustedInstaller') 'owner of the folder'
foreach ($name in 'tasklumen-setup.exe', 'tasklumen-service.exe', 'tasklumen-elevate.exe') {
    Check ((Invoke-Program (Join-Path $app $name) '--selfcheck') -eq 0) "$name --selfcheck"
}

Write-Host "`n== The same version again"
Check ((Invoke-Program $Setup '--silent', '--machine', '--no-update-check') -eq 0) 'setup ends with 0'
Check ((Get-Value $keys.Machine 'CurrentVersion') -eq $version) 'still the same version'

Write-Host "`n== Replace Windows Task Manager, and back"
$installedSetup = Join-Path $app 'tasklumen-setup.exe'
$debuggerBefore = "$(Get-Value $keys.TaskManager 'Debugger')"
Check ((Invoke-Program $installedSetup 'replace', '--on', '--silent') -eq 0) 'replace --on ends with 0'
Check ("$(Get-Value $keys.TaskManager 'Debugger')" -like '*tasklumen-launcher.exe*') 'Debugger names the launcher'
Check ((Invoke-Program $installedSetup 'replace', '--off', '--silent') -eq 0) 'replace --off ends with 0'
Check ("$(Get-Value $keys.TaskManager 'Debugger')" -eq $debuggerBefore) 'Debugger as before'

Write-Host "`n== Uninstall"
Uninstall-Machine

# The hidden window of the icon in the tray, if this process has one.
function Test-TrayIcon([System.Diagnostics.Process] $process) {
    $owner = 0
    $window = $none = [IntPtr]::Zero
    # PowerShell would make an empty title out of $null.
    $any = [NullString]::Value
    while (($window = [Tray]::FindWindowExW($none, $window, 'Tasklumen.Tray', $any)) -ne $none) {
        $null = [Tray]::GetWindowThreadProcessId($window, [ref] $owner)
        if ($owner -eq $process.Id) { return $true }
    }
    $false
}

function Update-Earlier([switch] $InTray) {
    $place = if ($InTray) { 'it is only in the tray' } else { 'its window is open' }
    Write-Host "`n== Update from $earlierVersion while $place"
    Check ((Invoke-Program $Earlier '--silent', '--machine', '--no-update-check') -eq 0) 'the earlier setup ends with 0'
    Check ((Get-Value $keys.Machine 'CurrentVersion') -eq $earlierVersion) 'the earlier version is installed'
    $words = if ($InTray) { @{ ArgumentList = '--tray' } } else { @{} }
    $old = Start-Process (Join-Path $machine "app-$earlierVersion\tasklumen.exe") @words -PassThru
    $null = $old.Handle
    $until = (Get-Date).AddSeconds(60)
    do {
        Start-Sleep -Milliseconds 200
        $old.Refresh()
        $there = if ($old.HasExited) { $false }
            elseif ($InTray) { (Test-TrayIcon $old) -and $old.MainWindowHandle -eq 0 }
            else { $old.MainWindowHandle -ne 0 }
    } until ($there -or $old.HasExited -or (Get-Date) -ge $until)
    Check $there $place
    Check ((Invoke-Program $Setup '--silent', '--machine', '--no-update-check') -eq 0) 'setup ends with 0'
    Check ((Get-Value $keys.Machine 'CurrentVersion') -eq $version) 'CurrentVersion'
    Check ((Get-Value $keys.MachineEntry 'DisplayVersion') -eq $version) 'entry: DisplayVersion'
    $service = Get-CimInstance Win32_Service -Filter "Name='TasklumenSvc'"
    Check ($service -and $service.PathName -like "*app-$version\tasklumen-service.exe*") 'service runs the new file'
    Check ($old.HasExited) 'the earlier app has ended'
    $new = @(Get-Process tasklumen -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -eq (Join-Path $app 'tasklumen.exe') })
    Check ($new.Count -eq 1) 'the new app is open instead'
    Check (-not (Test-Path (Join-Path $machine "app-$earlierVersion"))) 'the earlier files are gone'
    Uninstall-Machine
}

if ($Earlier) {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Tray {
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string name, string title);
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr window, out int process);
}
"@
    $Earlier = (Resolve-Path $Earlier).Path
    $earlierVersion = (Get-Item $Earlier).VersionInfo.ProductVersion
    # Setup leaves a running app of the same version alone, so this would test nothing.
    if ($earlierVersion -eq $version) { throw "both setups are ${version}: Cargo.toml needs the next version" }
    Update-Earlier
    Update-Earlier -InTray
}

Write-Host "`n== Install for this user only"
Check ((Invoke-Program $Setup '--silent', '--user', '--no-update-check') -eq 0) 'setup ends with 0'
Check (Test-Path (Join-Path $perUser 'tasklumen.exe')) 'tasklumen.exe in the folder of the user'
Check ((Get-Value $keys.UserEntry 'DisplayVersion') -eq $version) 'entry: DisplayVersion'
Check ("$(Get-Value $keys.UserEntry 'QuietUninstallString')" -like '*tasklumen.exe*--uninstall*') 'entry: the app removes itself'
Check (-not (Test-Path $keys.Machine)) 'nothing for everybody'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Tasklumen.lnk'
Check (Test-Path $shortcut) 'an entry in the Start menu of the user'

Write-Host "`n== Remove the copy of this user while its app is open"
$null = Start-Process (Join-Path $perUser 'tasklumen.exe') -PassThru
Start-Sleep -Seconds 5
# Not the process from above: as administrator, the app starts itself again as the user and ends.
$app = Get-Process tasklumen -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq (Join-Path $perUser 'tasklumen.exe') } | Select-Object -First 1
Check $app 'the app of the copy runs'
if ($app) { $null = $app.Handle }
$code = Invoke-Line (Get-Value $keys.UserEntry 'QuietUninstallString')
Check ($code -eq 0) "the app removes its copy and ends with 0 (it ended with $code)"
Check ($app -and $app.WaitForExit(15000)) 'the open app has ended'
# The running program is deleted by cmd.exe after its process has ended.
$deadline = (Get-Date).AddSeconds(60)
while ((Test-Path $perUser) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
Check (-not (Test-Path $perUser)) 'the folder of the copy is gone'
Check (-not (Test-Path $keys.UserEntry)) 'its entry in Settings > Apps is gone'
Check (-not (Test-Path $shortcut)) 'its entry in the Start menu is gone'

Write-Host "`n== Install for this user again, and remove it while nothing runs"
Check ((Invoke-Program $Setup '--silent', '--user', '--no-update-check') -eq 0) 'setup ends with 0'
Check ((Invoke-Line (Get-Value $keys.UserEntry 'QuietUninstallString')) -eq 0) 'the app removes its copy'
$deadline = (Get-Date).AddSeconds(60)
while ((Test-Path $perUser) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
Check (-not (Test-Path $perUser)) 'the folder of the copy is gone'
# Nobody was asked, so the settings and the history of the user stay, as after the copy for everybody.

$after = Get-Traces
Write-Host "`nAfter:  $after"
Check ($after -eq $before) 'Windows is as it was before'

if ($failures.Count) {
    Show-Diagnostics
    Write-Host "`n$($failures.Count) checks failed:"
    $failures | ForEach-Object { Write-Host "  $_" }
    exit 1
}
Write-Host "`nAll checks passed."
