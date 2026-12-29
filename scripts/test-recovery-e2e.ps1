# Automated real-process recovery check for rustypad (Windows only).
#
# WHAT IT IS: launches the built rustypad.exe in an isolated temporary config
# directory and drives its real window with Win32 PostMessageW messages
# (WM_CHAR text input, VK_RETURN for the recovery dialog's Restore button).
# It verifies that unsaved text is snapshotted during continuous typing,
# survives a forced termination and failed file launches, is restored with the
# handoff writing the new snapshot before removing the source, survives a
# forced kill right after Restore, and can be restored a second time.
#
# WHAT IT IS NOT: this is not a substitute for manual GUI review
# (the owner's local manual checklist). It requires an interactive Windows desktop session
# and is not part of check.bat or CI.
#
# ISOLATION: every launched rustypad process gets RUSTYPAD_CONFIG_DIR pointing
# to a fresh %TEMP%\rustypad-recovery-e2e-<guid> folder (RUSTYFILES_LOOK is
# removed for the children). The real %APPDATA%/%LOCALAPPDATA% rustypad data
# is never touched. Only synthetic marker text is typed; document text is
# never printed (only lengths and booleans). The script stops only the process
# IDs it started and removes the temporary folder in finally.
#
# PORTABILITY: snapshot change detection hashes files with the .NET SHA-256
# helper from common.ps1 (Get-Sha256Hex), not the Get-FileHash module cmdlet,
# so it also works when started through cmd /c test-recovery-e2e.bat while the
# caller exported a PowerShell 7 PSModulePath (Windows PowerShell 5.1 then
# cannot autoload Get-FileHash).
#
# USAGE (Windows PowerShell 5.1+):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-recovery-e2e.ps1
#   or double-click test-recovery-e2e.bat (RUSTYPAD_NO_PAUSE=1 skips the final pause).
# Default executable: target\release\rustypad.exe. If that default file is
# missing, the script first runs 'cargo build --release --locked'. Use
# -Exe <path> to test another build; an explicitly given path that is missing
# fails without building. Exit code 0 and the last line E2E_RECOVERY_OK only
# when every check passed.

param(
    [string]$Exe = '',
    [int]$TypingMilliseconds = 3200
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

if ($TypingMilliseconds -lt 500) {
    Fail 'The -TypingMilliseconds value must be at least 500.'
}

$script:StopToken = '__RUSTYPAD_E2E_STOP__'
$script:Passed = 0
$script:Failed = 0
# Last snapshot-hashing error message (never document text); surfaced in the
# failing check detail so environment problems are not hidden as "snapshot=none".
$script:LastHashError = ''

function Stop-E2E {
    throw [System.Exception]::new($script:StopToken)
}

function Add-Result {
    param([string]$Name, [bool]$Ok, [string]$Detail)
    if ($Ok) {
        $script:Passed++
        Write-Host ("[PASS] " + $Name + " - " + $Detail) -ForegroundColor Green
    } else {
        $script:Failed++
        Write-Host ("[FAIL] " + $Name + " - " + $Detail) -ForegroundColor Red
    }
}

# ------------------------------------------------- executable selection ---

if (-not $Exe) {
    $exePath = Join-Path $ProjectRoot 'target\release\rustypad.exe'
    if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
        Write-Host 'target\release\rustypad.exe not found; running cargo build --release --locked ...'
        & cargo build --release --locked
        if ($LASTEXITCODE -ne 0) {
            Fail 'cargo build --release --locked failed. Fix the build (or run build.bat/package.bat), then rerun test-recovery-e2e.bat.'
        }
        if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
            Fail "Still no executable at $exePath after the build."
        }
    }
} else {
    $exePath = $Exe
    if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
        Fail "No executable at $exePath. Build it first (build.bat/package.bat) or pass an existing -Exe path."
    }
}
$exePath = (Resolve-Path -LiteralPath $exePath).Path
$exeDir = Split-Path -Parent $exePath
Write-Host ("Executable: " + $exePath)

if (-not ('RustypadRecoveryE2E.User32' -as [type])) {
    Add-Type -Namespace RustypadRecoveryE2E -Name User32 -MemberDefinition @'
[DllImport("user32.dll", SetLastError=true)]
public static extern bool PostMessageW(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
'@
}

# ------------------------------------------------- isolated child config ---

$tempBase = $env:TEMP
if (-not $tempBase) { $tempBase = [System.IO.Path]::GetTempPath() }
$tempRoot = Join-Path $tempBase ("rustypad-recovery-e2e-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tempRoot -Force | Out-Null
$recoveryDir = Join-Path $tempRoot 'recovery'
$oldConfig = $env:RUSTYPAD_CONFIG_DIR
$oldLook = $env:RUSTYFILES_LOOK
# These environment values are inherited only by the child processes started
# below and are restored in finally; the real user profile is never used.
$env:RUSTYPAD_CONFIG_DIR = $tempRoot
Remove-Item Env:\RUSTYFILES_LOOK -ErrorAction SilentlyContinue

# ------------------------------------------------------------- helpers ---

function Get-JsonProp {
    param($Object, [string]$Name)
    if ($null -eq $Object) { return $null }
    $property = $Object.PSObject.Properties[$Name]
    if ($null -eq $property) { return $null }
    return $property.Value
}

function Get-SnapshotFiles {
    if (-not (Test-Path -LiteralPath $recoveryDir -PathType Container)) { return @() }
    return @(Get-ChildItem -LiteralPath $recoveryDir -Filter 'recovery-*.json' -File -ErrorAction SilentlyContinue | Sort-Object Name)
}

function Get-TempSnapshotFiles {
    if (-not (Test-Path -LiteralPath $recoveryDir -PathType Container)) { return @() }
    return @(Get-ChildItem -LiteralPath $recoveryDir -Filter 'recovery-*.json.tmp' -File -ErrorAction SilentlyContinue | Sort-Object Name)
}

function Read-SnapshotRecord {
    param([string]$Path)
    try {
        $record = Get-Content -Raw -LiteralPath $Path | ConvertFrom-Json
        if ($null -eq $record) { return $null }
        return $record
    } catch {
        return $null
    }
}

# True only for a layout version 1 record of ExpectedPid with non-empty text.
# Never returns or prints the text.
function Test-SnapshotRecord {
    param($Record, [int]$ExpectedPid)
    if ($null -eq $Record) { return $false }
    try {
        $version = Get-JsonProp $Record 'version'
        $recordPid = Get-JsonProp $Record 'pid'
        $recordText = Get-JsonProp $Record 'text'
        if ($null -eq $version -or [int]$version -ne 1) { return $false }
        if ($null -eq $recordPid -or [int]$recordPid -ne $ExpectedPid) { return $false }
        if ($recordText -isnot [string] -or [string]::IsNullOrEmpty($recordText)) { return $false }
        return $true
    } catch {
        return $false
    }
}

function Get-RecoveryState {
    $state = New-Object System.Collections.ArrayList
    foreach ($file in @(Get-SnapshotFiles)) {
        $filePid = -1
        if ($file.Name -match '^recovery-(\d+)-(\d+)\.json$') { $filePid = [int]$Matches[1] }
        [void]$state.Add([pscustomobject]@{
            Path    = $file.FullName
            Name    = $file.Name
            FilePid = $filePid
            Record  = (Read-SnapshotRecord -Path $file.FullName)
        })
    }
    return $state
}

# Document text is only used for equality and length checks; it is never
# printed or written to disk by this script.
function Get-SnapshotText {
    param($Snapshot)
    if ($null -eq $Snapshot) { return '' }
    $text = Get-JsonProp $Snapshot.Record 'text'
    if ($text -is [string]) { return [string]$text }
    return ''
}

function Wait-Until {
    param([scriptblock]$Condition, [int]$TimeoutMs = 5000)
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($stopwatch.ElapsedMilliseconds -lt $TimeoutMs) {
        $value = $null
        try { $value = & $Condition } catch { $value = $null }
        if ($value) { return $value }
        Start-Sleep -Milliseconds 100
    }
    try { return (& $Condition) } catch { return $null }
}

# Waits until the valid snapshot for ExpectedPid has not changed for QuietMs
# (covers the 900 ms trailing debounce), then returns it.
function Wait-SnapshotSettled {
    param([int]$ExpectedPid, [int]$QuietMs = 1250, [int]$TimeoutMs = 8000)
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    $lastHash = $null
    $lastChangeAt = 0
    $current = $null
    $script:LastHashError = ''
    while ($stopwatch.ElapsedMilliseconds -lt $TimeoutMs) {
        $candidate = $null
        foreach ($snapshot in @(Get-RecoveryState)) {
            if ($snapshot.FilePid -ne $ExpectedPid) { continue }
            if (Test-SnapshotRecord -Record $snapshot.Record -ExpectedPid $ExpectedPid) { $candidate = $snapshot; break }
        }
        if ($null -ne $candidate) {
            $hash = $null
            try {
                # .NET SHA-256 helper from common.ps1 (no module cmdlet autoload,
                # unlike Get-FileHash under an inherited PowerShell 7 PSModulePath).
                $hash = Get-Sha256Hex $candidate.Path
                $script:LastHashError = ''
            } catch {
                $hash = $null
                $script:LastHashError = [string]$_.Exception.Message
            }
            if ($null -ne $hash) {
                if ($hash -ne $lastHash) {
                    $lastHash = $hash
                    $lastChangeAt = $stopwatch.ElapsedMilliseconds
                }
                $current = $candidate
                if (($stopwatch.ElapsedMilliseconds - $lastChangeAt) -ge $QuietMs) { return $current }
            }
        }
        Start-Sleep -Milliseconds 120
    }
    return $current
}

function Start-Rustypad {
    param([string]$Path, [string]$WorkingDirectory, [string]$Document)
    $options = @{}
    if ($Document) { $options.ArgumentList = '-- "' + $Document + '"' }
    $process = Start-Process -FilePath $Path -WorkingDirectory $WorkingDirectory -PassThru @options
    try { [void]$process.WaitForInputIdle(10000) } catch { }
    $deadline = (Get-Date).AddSeconds(15)
    while ((Get-Date) -lt $deadline) {
        try { $process.Refresh() } catch { }
        if ($process.HasExited) { throw "rustypad exited before its main window appeared (pid $($process.Id))." }
        if ($process.MainWindowHandle -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 100
    }
    if ($process.HasExited) { throw "rustypad exited before its main window appeared (pid $($process.Id))." }
    if ($process.MainWindowHandle -eq [IntPtr]::Zero) {
        try { Stop-Process -Id $process.Id -Force -ErrorAction Stop } catch { }
        try { [void]$process.WaitForExit(3000) } catch { }
        throw "rustypad main window did not appear within 15 s (pid $($process.Id))."
    }
    # Let the editor (or the recovery dialog) settle and take focus.
    Start-Sleep -Milliseconds 750
    return $process
}

function Send-CharCode {
    param([IntPtr]$Handle, [int]$CharCode)
    return [RustypadRecoveryE2E.User32]::PostMessageW($Handle, 0x0102, [IntPtr]$CharCode, [IntPtr]0)
}

function Send-EnterKey {
    param([IntPtr]$Handle)
    $down = [RustypadRecoveryE2E.User32]::PostMessageW($Handle, 0x0100, [IntPtr]0x0D, [IntPtr]0)
    Start-Sleep -Milliseconds 40
    $up = [RustypadRecoveryE2E.User32]::PostMessageW($Handle, 0x0101, [IntPtr]0x0D, [IntPtr]0)
    return [bool]($down -and $up)
}

# Stops only the process object it is given (a process this script started).
function Stop-Rustypad {
    param($Process)
    if ($null -eq $Process) { return }
    try {
        if (-not $Process.HasExited) {
            Stop-Process -Id $Process.Id -Force -ErrorAction Stop
        }
    } catch { }
    try { [void]$Process.WaitForExit(5000) } catch { }
}

# --------------------------------------------------------------- checks ---

$marker = 'RecoveryE2EMarker0123456789'
$p1 = $null
$p2 = $null
$p3 = $null
$trackedPids = New-Object System.Collections.ArrayList

try {
    # Phase A: continuous typing with no 900 ms pause; the 2 s maximum-interval
    # watchdog must write a snapshot while typing is still going on.
    Write-Host ''
    Write-Host 'Phase A: continuous typing without a 900 ms pause'
    $p1 = Start-Rustypad -Path $exePath -WorkingDirectory $exeDir
    [void]$trackedPids.Add($p1.Id)
    $p1Pid = $p1.Id
    $handle1 = $p1.MainWindowHandle
    $typing = [System.Diagnostics.Stopwatch]::StartNew()
    $index = 0
    $sentChars = 0
    $appearedAtMs = -1
    while ($typing.ElapsedMilliseconds -lt $TypingMilliseconds) {
        $charCode = [int][char]$marker[$index % $marker.Length]
        if (Send-CharCode -Handle $handle1 -CharCode $charCode) { $sentChars++ }
        $index++
        Start-Sleep -Milliseconds 120
        if ($appearedAtMs -lt 0 -and $typing.ElapsedMilliseconds -lt $TypingMilliseconds) {
            $during = @(Get-RecoveryState)
            $foundDuring = $false
            foreach ($snapshot in $during) {
                if ($snapshot.FilePid -ne $p1Pid) { continue }
                if (Test-SnapshotRecord -Record $snapshot.Record -ExpectedPid $p1Pid) { $foundDuring = $true; break }
            }
            if ($foundDuring) { $appearedAtMs = $typing.ElapsedMilliseconds }
        }
    }
    $typingMs = $typing.ElapsedMilliseconds
    Add-Result 'snapshot_appears_during_continuous_typing' ($appearedAtMs -gt 0 -and $sentChars -gt 0) "typingMs=$typingMs appearedAtMs=$appearedAtMs sentChars=$sentChars"

    # Wait for the 900 ms trailing debounce write with the final text.
    $settled = Wait-SnapshotSettled -ExpectedPid $p1Pid -QuietMs 1250 -TimeoutMs 8000
    $sourceText = Get-SnapshotText -Snapshot $settled
    $settledName = 'none'
    if ($null -ne $settled) { $settledName = $settled.Name }
    $belongsOk = ($null -ne $settled -and $settled.FilePid -eq $p1Pid -and (Test-SnapshotRecord -Record $settled.Record -ExpectedPid $p1Pid))
    $belongsDetail = "pid=$p1Pid snapshot=$settledName textLen=$($sourceText.Length)"
    if ($null -eq $settled -and $script:LastHashError) { $belongsDetail += " hashError=$($script:LastHashError)" }
    Add-Result 'snapshot_belongs_to_running_process_with_text' $belongsOk $belongsDetail
    if (-not $belongsOk -or $sourceText.Length -eq 0) { Stop-E2E }

    # Phase B: forced termination (no graceful close); snapshot must remain.
    Write-Host ''
    Write-Host 'Phase B: forced termination keeps the snapshot'
    $sourcePath = $settled.Path
    Stop-Rustypad -Process $p1
    $p1 = $null
    $gone1 = Wait-Until -TimeoutMs 4000 -Condition { $null -eq (Get-Process -Id $p1Pid -ErrorAction SilentlyContinue) }
    Start-Sleep -Milliseconds 200
    $afterKill = @(Get-RecoveryState)
    $afterKillSnap = $null
    if ($afterKill.Count -eq 1) { $afterKillSnap = $afterKill[0] }
    $textAfterKill = Get-SnapshotText -Snapshot $afterKillSnap
    $killOk = ($gone1 -and $afterKill.Count -eq 1 -and $afterKillSnap.Path -eq $sourcePath -and $afterKillSnap.FilePid -eq $p1Pid -and (Test-SnapshotRecord -Record $afterKillSnap.Record -ExpectedPid $p1Pid) -and $textAfterKill -eq $sourceText)
    Add-Result 'forced_termination_keeps_snapshot' $killOk "processGone=$gone1 snapshots=$($afterKill.Count) pid=$p1Pid textIdentical=$($textAfterKill -eq $sourceText)"
    if (-not $killOk) { Stop-E2E }

    # A failed external launch should exit without consuming the pending recovery.
    $missing = Join-Path $tempRoot 'missing file.txt'
    $binary = Join-Path $tempRoot 'binary.txt'
    [IO.File]::WriteAllBytes($binary, [byte[]](65, 0, 66))
    foreach ($action in 'Enter', 'Escape', 'Close') {
        $document = if ($action -eq 'Escape') { $binary } else { $missing }
        $p1 = Start-Rustypad -Path $exePath -WorkingDirectory $exeDir -Document $document
        [void]$trackedPids.Add($p1.Id)
        $alive = -not $p1.HasExited
        $sent = if ($action -eq 'Close') {
            $p1.CloseMainWindow()
        } else {
            $key = if ($action -eq 'Enter') { 13 } else { 27 }
            [RustypadRecoveryE2E.User32]::PostMessageW($p1.MainWindowHandle, 0x0100, [IntPtr]$key, [IntPtr]0)
        }
        $ok = $alive -and $sent -and $p1.WaitForExit(5000) -and $p1.ExitCode -eq 0 -and (Test-Path -LiteralPath $sourcePath)
        Add-Result "startup_error_exits_on_$action" $ok "windowAliveBeforeDismissal=$alive sent=$sent"
        if (-not $ok) { Stop-E2E }
        $p1 = $null
    }

    # Phase C: relaunch; Enter chooses Restore. The handoff must write the new
    # snapshot before removing the offered source, with identical text.
    Write-Host ''
    Write-Host 'Phase C: relaunch, press Enter (Restore); handoff writes new snapshot and removes source'
    $p2 = Start-Rustypad -Path $exePath -WorkingDirectory $exeDir
    [void]$trackedPids.Add($p2.Id)
    $p2Pid = $p2.Id
    $enter2 = Send-EnterKey -Handle $p2.MainWindowHandle
    $handoffOk = Wait-Until -TimeoutMs 6000 -Condition {
        if (Test-Path -LiteralPath $sourcePath) { return $false }
        $state = @(Get-RecoveryState)
        if ($state.Count -ne 1) { return $false }
        if ($state[0].FilePid -ne $p2Pid) { return $false }
        if (-not (Test-SnapshotRecord -Record $state[0].Record -ExpectedPid $p2Pid)) { return $false }
        if ((Get-SnapshotText -Snapshot $state[0]) -ne $sourceText) { return $false }
        if (@(Get-TempSnapshotFiles).Count -ne 0) { return $false }
        return $true
    }
    Start-Sleep -Milliseconds 150
    $state2 = @(Get-RecoveryState)
    $snap2 = $null
    if ($state2.Count -eq 1) { $snap2 = $state2[0] }
    $text2 = Get-SnapshotText -Snapshot $snap2
    $snap2Name = 'none'
    $snap2Pid = 'none'
    $snap2PidOk = $false
    if ($null -ne $snap2) {
        $snap2Name = $snap2.Name
        $snap2Pid = $snap2.FilePid
        $snap2PidOk = ($snap2.FilePid -eq $p2Pid -and (Test-SnapshotRecord -Record $snap2.Record -ExpectedPid $p2Pid))
    }
    $sourceRemoved2 = -not (Test-Path -LiteralPath $sourcePath)
    $tmpAfterRestore = @(Get-TempSnapshotFiles).Count
    $restoreOk = ([bool]$handoffOk -and [bool]$enter2 -and $state2.Count -eq 1 -and $snap2PidOk -and $text2 -eq $sourceText -and $sourceRemoved2 -and $tmpAfterRestore -eq 0)
    Add-Result 'restore_writes_new_snapshot_and_removes_source' $restoreOk "newProcessPid=$p2Pid snapshotPid=$snap2Pid snapshot=$snap2Name textLen=$($text2.Length) textIdentical=$($text2 -eq $sourceText) sourceRemoved=$sourceRemoved2 tmpFiles=$tmpAfterRestore snapshots=$($state2.Count) enterPosted=$([bool]$enter2)"
    $newSnapPath = ''
    if ($null -ne $snap2) { $newSnapPath = $snap2.Path }
    if (-not $restoreOk) { Stop-E2E }

    # Phase D: forced kill immediately after Restore; the new snapshot must
    # still exist and stay readable with the same text.
    Write-Host ''
    Write-Host 'Phase D: forced kill right after Restore'
    Stop-Rustypad -Process $p2
    $p2 = $null
    $gone2 = Wait-Until -TimeoutMs 4000 -Condition { $null -eq (Get-Process -Id $p2Pid -ErrorAction SilentlyContinue) }
    Start-Sleep -Milliseconds 200
    $state3 = @(Get-RecoveryState)
    $snap3 = $null
    if ($state3.Count -eq 1) { $snap3 = $state3[0] }
    $text3 = Get-SnapshotText -Snapshot $snap3
    $tmpAfterKill = @(Get-TempSnapshotFiles).Count
    $surviveOk = ($gone2 -and $state3.Count -eq 1 -and $null -ne $snap3 -and $snap3.Path -eq $newSnapPath -and $snap3.FilePid -eq $p2Pid -and (Test-SnapshotRecord -Record $snap3.Record -ExpectedPid $p2Pid) -and $text3 -eq $sourceText -and $tmpAfterKill -eq 0)
    Add-Result 'snapshot_survives_kill_immediately_after_restore' $surviveOk "processGone=$gone2 snapshots=$($state3.Count) snapshotPid=$p2Pid textLen=$($text3.Length) textIdentical=$($text3 -eq $sourceText) tmpFiles=$tmpAfterKill"
    if (-not $surviveOk) { Stop-E2E }

    # Phase E: relaunch again; Enter restores again and leaves exactly one
    # snapshot belonging to the current process with the same text.
    Write-Host ''
    Write-Host 'Phase E: relaunch again, press Enter; one current snapshot with the same text'
    $p3 = Start-Rustypad -Path $exePath -WorkingDirectory $exeDir
    [void]$trackedPids.Add($p3.Id)
    $p3Pid = $p3.Id
    $enter3 = Send-EnterKey -Handle $p3.MainWindowHandle
    $secondOk = Wait-Until -TimeoutMs 6000 -Condition {
        if (Test-Path -LiteralPath $newSnapPath) { return $false }
        $state = @(Get-RecoveryState)
        if ($state.Count -ne 1) { return $false }
        if ($state[0].FilePid -ne $p3Pid) { return $false }
        if (-not (Test-SnapshotRecord -Record $state[0].Record -ExpectedPid $p3Pid)) { return $false }
        if ((Get-SnapshotText -Snapshot $state[0]) -ne $sourceText) { return $false }
        if (@(Get-TempSnapshotFiles).Count -ne 0) { return $false }
        return $true
    }
    Start-Sleep -Milliseconds 150
    $state4 = @(Get-RecoveryState)
    $snap4 = $null
    if ($state4.Count -eq 1) { $snap4 = $state4[0] }
    $text4 = Get-SnapshotText -Snapshot $snap4
    $snap4Name = 'none'
    $snap4Pid = 'none'
    $snap4PidOk = $false
    if ($null -ne $snap4) {
        $snap4Name = $snap4.Name
        $snap4Pid = $snap4.FilePid
        $snap4PidOk = ($snap4.FilePid -eq $p3Pid -and (Test-SnapshotRecord -Record $snap4.Record -ExpectedPid $p3Pid))
    }
    $previousRemoved3 = -not (Test-Path -LiteralPath $newSnapPath)
    $tmpAfterSecond = @(Get-TempSnapshotFiles).Count
    $secondRestoreOk = ([bool]$secondOk -and [bool]$enter3 -and $state4.Count -eq 1 -and $snap4PidOk -and $text4 -eq $sourceText -and $previousRemoved3 -and $tmpAfterSecond -eq 0)
    Add-Result 'second_restore_works_and_leaves_one_current_snapshot' $secondRestoreOk "newProcessPid=$p3Pid snapshotPid=$snap4Pid snapshot=$snap4Name textLen=$($text4.Length) textIdentical=$($text4 -eq $sourceText) previousRemoved=$previousRemoved3 tmpFiles=$tmpAfterSecond snapshots=$($state4.Count)"

    Stop-Rustypad -Process $p3
    $p3 = $null
} catch {
    if ($_.Exception.Message -ne $script:StopToken) {
        Add-Result 'unexpected_error' $false $_.Exception.Message
    }
} finally {
    foreach ($process in @($p1, $p2, $p3)) { Stop-Rustypad -Process $process }
    # Restore the caller's environment (the isolated values were for children).
    if ($null -eq $oldConfig) {
        Remove-Item Env:\RUSTYPAD_CONFIG_DIR -ErrorAction SilentlyContinue
    } else {
        $env:RUSTYPAD_CONFIG_DIR = $oldConfig
    }
    if ($null -eq $oldLook) {
        Remove-Item Env:\RUSTYFILES_LOOK -ErrorAction SilentlyContinue
    } else {
        $env:RUSTYFILES_LOOK = $oldLook
    }
    Start-Sleep -Milliseconds 300
    for ($attempt = 0; $attempt -lt 8; $attempt++) {
        if (-not (Test-Path -LiteralPath $tempRoot)) { break }
        try {
            Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction Stop
        } catch {
            Start-Sleep -Milliseconds 300
        }
    }
}

# Post-cleanup sanity: only the process IDs started above are checked, and the
# isolated temporary folder must be gone.
$leftPids = New-Object System.Collections.ArrayList
foreach ($trackedPid in @($trackedPids)) {
    if (Get-Process -Id $trackedPid -ErrorAction SilentlyContinue) { [void]$leftPids.Add($trackedPid) }
}
Add-Result 'started_processes_stopped' ($leftPids.Count -eq 0) "started=$(@($trackedPids).Count) stillRunning=$($leftPids.Count)"
$tempGone = -not (Test-Path -LiteralPath $tempRoot)
Add-Result 'isolated_temp_dir_removed' $tempGone "tempDirRemoved=$tempGone"

Write-Host ''
Write-Host ("Checks: {0} passed, {1} failed" -f $script:Passed, $script:Failed)
if ($script:Failed -eq 0) {
    Write-Host 'E2E_RECOVERY_OK' -ForegroundColor Green
    Wait-IfNeeded
    exit 0
}
Wait-IfNeeded
exit 1
