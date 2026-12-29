# Automated real-process multi-tab E2E check for rustypad (Windows only).
#
# WHAT IT IS: launches the built rustypad.exe in fresh isolated temporary
# config directories and drives the real window with Win32 messages and
# synthesized input to verify the multi-document tab behavior: multi-path
# startup, active-tab typing and titles, tab switching, one recovery snapshot
# per modified tab, canceling the unsaved-changes prompt on window close,
# forced kill preserving both snapshots, close-with-Save writing the active
# modified file, partial startup failure keeping the editor open, and an
# all-missing startup closing on Enter.
#
# WHAT IT IS NOT: this is not a substitute for manual GUI review. It requires
# an interactive Windows desktop session (Ctrl+Tab uses keybd_event after
# foreground activation) and is not part of check.bat or CI.
#
# DRIVING MECHANISMS (verified on this project's Windows 11 test machine):
# - Startup arguments: each fixture path is passed as its own quoted argument.
# - Native window title: GetWindowTextW (Unicode), e.g. "файл два.txt - rustypad"
#   or "*файл один.txt - rustypad" when the active tab is modified.
# - Typing: PostMessageW(WM_CHAR) to the main window; the active tab's editor
#   has focus after startup and after a tab activation.
# - Tab switching (first tab): posted WM_LBUTTONDOWN/WM_LBUTTONUP to client
#   coordinates of the first tab. Layout at the default isolated 100% UI scale:
#   40 px title bar + 34 px tab strip, so the first tab spans x 0..>=104 at
#   y 57; coordinates are scaled by the window DPI. This needs no foreground.
# - Ctrl+Tab after canceling a dialog: documented RustyFiles-style key binding
#   driven through foreground activation (ShowWindow/AttachThreadInput/
#   SetForegroundWindow) plus keybd_event; the script checks the window became
#   foreground before sending keys. This is the "subsequent safe action" that
#   proves the in-window dialog was dismissed (while a dialog is open, tab
#   actions are disabled).
# - Dialogs: rustypad dialogs are in-window GPUI overlays, not separate HWNDs.
#   Enter/Escape are posted as WM_KEYDOWN/WM_KEYUP to the same main window
#   (DIALOG_CONTEXT key bindings). A dialog is detected behaviorally:
#   - Unsaved-changes dialog on WM_CLOSE: the process stays alive and the
#     window remains with the same title although modified tabs exist (a clean
#     window closes; verified by the clean close in the Save scenario), and
#     after Escape a Ctrl+Tab changes the title.
#   - Message dialog on partial startup failure: a first WM_CLOSE is ignored
#     while the dialog is open (on_close_requested returns false), Enter
#     dismisses it and keeps the editor open, then a second WM_CLOSE closes
#     the clean window.
#
# ISOLATION: every launched rustypad process gets RUSTYPAD_CONFIG_DIR pointing
# at a fresh folder inside %TEMP%\rustypad-tabs-e2e-<guid>;
# RUSTYFILES_LOOK is removed for the children; fixture files live only inside
# that temporary folder (Unicode and spaces in folder and file names). The
# real %APPDATA%/%LOCALAPPDATA% rustypad data and registry are never touched.
# Only synthetic marker text is typed; document text is never printed (only
# lengths, file names, counts and booleans). The script stops only process IDs
# it started and removes the temporary folder in finally.
#
# PORTABILITY: snapshot parsing uses [System.IO.File]::ReadAllText with an
# explicit UTF-8 encoding and Get-Sha256Hex from common.ps1 (no Get-FileHash
# autoload), so it also works from cmd /c test-tabs-e2e.bat. The script source
# is UTF-8 with BOM because fixture names contain Cyrillic literals.
#
# USAGE (Windows PowerShell 5.1+):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-tabs-e2e.ps1
#   or double-click test-tabs-e2e.bat (RUSTYPAD_NO_PAUSE=1 skips the final pause).
# Default executable: target\release\rustypad.exe. If that default file is
# missing, the script first runs 'cargo build --release --locked'. Use
# -Exe <path> to test another build; an explicitly given path that is missing
# fails without building. Exit code 0 and the last line E2E_TABS_OK only when
# every check passed.

param(
    [string]$Exe = ''
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

$script:StopToken = '__RUSTYPAD_TABS_E2E_STOP__'
$script:Passed = 0
$script:Failed = 0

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
            Fail 'cargo build --release --locked failed. Fix the build (or run build.bat/package.bat), then rerun test-tabs-e2e.bat.'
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
$script:ExePath = (Resolve-Path -LiteralPath $exePath).Path
$script:ExeDir = Split-Path -Parent $script:ExePath
Write-Host ("Executable: " + $script:ExePath)

# ------------------------------------------------------------ native API ---

if (-not ('RustypadTabsNative' -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;

public static class RustypadTabsNative {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool PostMessageW(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern int GetWindowTextW(IntPtr hWnd, StringBuilder text, int count);

    [DllImport("user32.dll")]
    public static extern bool IsWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr hWnd, int command);

    [DllImport("user32.dll")]
    public static extern bool BringWindowToTop(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);

    [DllImport("kernel32.dll")]
    public static extern uint GetCurrentThreadId();

    [DllImport("user32.dll")]
    public static extern bool AttachThreadInput(uint attachThread, uint attachToThread, bool attach);

    [DllImport("user32.dll")]
    public static extern void keybd_event(byte virtualKey, byte scanCode, uint flags, UIntPtr extraInfo);

    [DllImport("user32.dll")]
    public static extern uint GetDpiForWindow(IntPtr hWnd);

    public static string GetTitle(IntPtr hWnd) {
        StringBuilder buffer = new StringBuilder(512);
        GetWindowTextW(hWnd, buffer, buffer.Capacity);
        return buffer.ToString();
    }

    public static bool PostText(IntPtr hWnd, int character) {
        return PostMessageW(hWnd, 0x0102, new IntPtr(character), IntPtr.Zero);
    }

    public static bool ClickClient(IntPtr hWnd, int logicalX, int logicalY) {
        uint dpi = GetDpiForWindow(hWnd);
        if (dpi == 0) { dpi = 96; }
        int x = (int)Math.Round(logicalX * (double)dpi / 96.0);
        int y = (int)Math.Round(logicalY * (double)dpi / 96.0);
        int packed = (y << 16) | (x & 0xFFFF);
        IntPtr lParam = new IntPtr(packed);
        bool down = PostMessageW(hWnd, 0x0201, new IntPtr(1), lParam);
        System.Threading.Thread.Sleep(60);
        bool up = PostMessageW(hWnd, 0x0202, IntPtr.Zero, lParam);
        return down && up;
    }

    public static bool Activate(IntPtr hWnd) {
        ShowWindow(hWnd, 6);
        System.Threading.Thread.Sleep(120);
        ShowWindow(hWnd, 9);
        System.Threading.Thread.Sleep(120);
        uint foregroundPid;
        uint foregroundThread = GetWindowThreadProcessId(GetForegroundWindow(), out foregroundPid);
        uint appPid;
        uint appThread = GetWindowThreadProcessId(hWnd, out appPid);
        uint currentThread = GetCurrentThreadId();
        AttachThreadInput(currentThread, foregroundThread, true);
        AttachThreadInput(currentThread, appThread, true);
        BringWindowToTop(hWnd);
        SetForegroundWindow(hWnd);
        System.Threading.Thread.Sleep(150);
        AttachThreadInput(currentThread, appThread, false);
        AttachThreadInput(currentThread, foregroundThread, false);
        return GetForegroundWindow() == hWnd;
    }

    public static void CtrlTab() {
        keybd_event(0x11, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(60);
        keybd_event(0x09, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(60);
        keybd_event(0x09, 0, 2, UIntPtr.Zero);
        System.Threading.Thread.Sleep(60);
        keybd_event(0x11, 0, 2, UIntPtr.Zero);
    }
}
'@
}

# ------------------------------------------------- isolated temp fixture ---

$tempBase = $env:TEMP
if (-not $tempBase) { $tempBase = [System.IO.Path]::GetTempPath() }
$tempRoot = Join-Path $tempBase ("rustypad-tabs-e2e-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tempRoot -Force | Out-Null

$fixtureDir = Join-Path $tempRoot 'папка с пробелами'
$cfgTabs = Join-Path $tempRoot 'config-tabs'
$cfgSave = Join-Path $tempRoot 'config-save'
$cfgPartial = Join-Path $tempRoot 'config-partial'
$cfgMissing = Join-Path $tempRoot 'config-missing'
foreach ($dir in @($fixtureDir, $cfgTabs, $cfgSave, $cfgPartial, $cfgMissing)) {
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
}
$recoveryTabs = Join-Path $cfgTabs 'recovery'
$recoverySave = Join-Path $cfgSave 'recovery'

$nameA = 'файл один.txt'
$nameB = 'файл два.txt'
$nameC = 'файл три.txt'
$nameD = 'файл четыре.txt'
$nameE = 'файл пять.txt'
$aPath = Join-Path $fixtureDir $nameA
$bPath = Join-Path $fixtureDir $nameB
$cPath = Join-Path $fixtureDir $nameC
$dPath = Join-Path $fixtureDir $nameD
$ePath = Join-Path $fixtureDir $nameE
$missingPartial = Join-Path $fixtureDir 'missing-file.txt'
$missingOnly = Join-Path $fixtureDir 'файл не найден.txt'

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($aPath, 'alpha', $utf8NoBom)
[System.IO.File]::WriteAllText($bPath, 'beta', $utf8NoBom)
[System.IO.File]::WriteAllText($cPath, 'gamma', $utf8NoBom)
[System.IO.File]::WriteAllText($dPath, 'delta', $utf8NoBom)
[System.IO.File]::WriteAllText($ePath, 'epsilon', $utf8NoBom)
$cHashBefore = Get-Sha256Hex $cPath

$titleA = "$nameA - rustypad"
$titleB = "$nameB - rustypad"
$titleModA = "*$nameA - rustypad"
$titleModB = "*$nameB - rustypad"
$titleD = "$nameD - rustypad"
$titleModD = "*$nameD - rustypad"
$titleE = "$nameE - rustypad"

$markerA = 'tabA-marker'
$markerB = 'tabB-marker'
$markerD = 'tabD-marker'

# Environment inherited only by the children started below; restored in finally.
$oldConfig = $env:RUSTYPAD_CONFIG_DIR
$oldLook = $env:RUSTYFILES_LOOK
$env:RUSTYPAD_CONFIG_DIR = $cfgTabs
Remove-Item Env:\RUSTYFILES_LOOK -ErrorAction SilentlyContinue

# ------------------------------------------------------------- helpers ---

$script:StartedProcesses = New-Object System.Collections.ArrayList
$script:TrackedPids = New-Object System.Collections.ArrayList

function Get-JsonProp {
    param($Object, [string]$Name)
    if ($null -eq $Object) { return $null }
    $property = $Object.PSObject.Properties[$Name]
    if ($null -eq $property) { return $null }
    return $property.Value
}

function Get-SnapshotFiles {
    param([string]$RecoveryDir)
    if (-not (Test-Path -LiteralPath $RecoveryDir -PathType Container)) { return @() }
    return @(Get-ChildItem -LiteralPath $RecoveryDir -Filter 'recovery-*.json' -File -ErrorAction SilentlyContinue | Sort-Object Name)
}

# Returns every snapshot file in RecoveryDir with file-name/record validation
# against ExpectedPid. Valid is true only for a canonical
# recovery-<pid>-<stamp>.json file whose JSON record has version 1, the same
# pid and stamp, and non-empty text. Text is kept only for in-memory
# contains/length checks and is never printed.
function Get-RecoverySnapshots {
    param([string]$RecoveryDir, [int]$ExpectedPid)
    $snapshots = New-Object System.Collections.ArrayList
    foreach ($file in @(Get-SnapshotFiles -RecoveryDir $RecoveryDir)) {
        $filePid = -1
        $fileStamp = [uint64]0
        $stampParsed = $false
        $match = [System.Text.RegularExpressions.Regex]::Match($file.Name, '^recovery-(\d+)-(\d+)\.json$')
        if ($match.Success) {
            $filePid = [int]$match.Groups[1].Value
            $fileStamp = [uint64]$match.Groups[2].Value
            $stampParsed = $true
        }
        $record = $null
        try {
            $raw = [System.IO.File]::ReadAllText($file.FullName, [System.Text.Encoding]::UTF8)
            $record = $raw | ConvertFrom-Json
        } catch {
            $record = $null
        }
        $valid = $false
        $text = ''
        $recordStamp = [uint64]0
        if ($stampParsed -and $null -ne $record -and $filePid -eq $ExpectedPid) {
            $version = Get-JsonProp $record 'version'
            $recordPid = Get-JsonProp $record 'pid'
            $stampValue = Get-JsonProp $record 'stamp'
            $textValue = Get-JsonProp $record 'text'
            if ($null -ne $version -and [int]$version -eq 1 -and $null -ne $recordPid -and [int]$recordPid -eq $ExpectedPid -and $null -ne $stampValue) {
                try {
                    $recordStamp = [uint64]$stampValue
                } catch {
                    $recordStamp = [uint64]0
                }
                if ($recordStamp -eq $fileStamp -and $textValue -is [string] -and ([string]$textValue).Length -gt 0) {
                    $valid = $true
                    $text = [string]$textValue
                }
            }
        }
        $originalPath = $null
        $originalValue = Get-JsonProp $record 'original_path'
        if ($originalValue -is [string]) { $originalPath = [string]$originalValue }
        [void]$snapshots.Add([pscustomobject]@{
            Path = $file.FullName
            Name = $file.Name
            FilePid = $filePid
            FileStamp = $fileStamp
            RecordStamp = $recordStamp
            Valid = $valid
            Text = $text
            TextLength = $text.Length
            OriginalPath = $originalPath
        })
    }
    return $snapshots
}

function Wait-Until {
    param([scriptblock]$Condition, [int]$TimeoutMs = 8000)
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($stopwatch.ElapsedMilliseconds -lt $TimeoutMs) {
        $value = $null
        try { $value = & $Condition } catch { $value = $null }
        if ($value) { return $value }
        Start-Sleep -Milliseconds 100
    }
    try { return (& $Condition) } catch { return $null }
}

function Test-ProcessAlive {
    param($Process)
    if ($null -eq $Process) { return $false }
    try {
        $Process.Refresh()
        if ($Process.HasExited) { return $false }
        return $true
    } catch {
        return $false
    }
}

function Wait-ProcessExit {
    param($Process, [int]$TimeoutMs = 8000)
    if ($null -eq $Process) { return $false }
    try {
        if ($Process.WaitForExit($TimeoutMs)) { return $true }
    } catch { }
    try {
        $Process.Refresh()
        return [bool]$Process.HasExited
    } catch {
        return $false
    }
}

function Stop-Rustypad {
    param($Process)
    if ($null -eq $Process) { return }
    try {
        $Process.Refresh()
        if (-not $Process.HasExited) {
            Stop-Process -Id $Process.Id -Force -ErrorAction Stop
        }
    } catch { }
    try { [void]$Process.WaitForExit(5000) } catch { }
}

function Get-ExitCodeOrMinusOne {
    param($Process)
    if ($null -eq $Process) { return -1 }
    try {
        $Process.Refresh()
        if ($Process.HasExited) { return [int]$Process.ExitCode }
    } catch { }
    return -1
}

function Get-WindowTitle {
    param([IntPtr]$Handle)
    if (-not [RustypadTabsNative]::IsWindow($Handle)) { return '' }
    return [RustypadTabsNative]::GetTitle($Handle)
}

function Wait-TitleEquals {
    param([IntPtr]$Handle, [string]$Expected, [int]$TimeoutMs = 8000)
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($stopwatch.ElapsedMilliseconds -lt $TimeoutMs) {
        $current = Get-WindowTitle -Handle $Handle
        if ([string]::Equals($current, $Expected, [System.StringComparison]::Ordinal)) { return $true }
        Start-Sleep -Milliseconds 100
    }
    $current = Get-WindowTitle -Handle $Handle
    return [string]::Equals($current, $Expected, [System.StringComparison]::Ordinal)
}

function Start-Rustypad {
    param([string]$ConfigDir, [string[]]$Documents)
    $env:RUSTYPAD_CONFIG_DIR = $ConfigDir
    Remove-Item Env:\RUSTYFILES_LOOK -ErrorAction SilentlyContinue
    $options = @{}
    $quoted = @()
    foreach ($document in $Documents) { $quoted += ('"' + $document + '"') }
    if ($quoted.Count -gt 0) { $options.ArgumentList = $quoted }
    $process = Start-Process -FilePath $script:ExePath -WorkingDirectory $script:ExeDir -PassThru @options
    [void]$script:StartedProcesses.Add($process)
    [void]$script:TrackedPids.Add($process.Id)
    try { [void]$process.WaitForInputIdle(10000) } catch { }
    $deadline = (Get-Date).AddSeconds(15)
    $visible = $false
    while ((Get-Date) -lt $deadline) {
        try { $process.Refresh() } catch { }
        if ($process.HasExited) {
            throw "rustypad exited before its main window appeared (pid $($process.Id))."
        }
        $handle = $process.MainWindowHandle
        if ($handle -ne [IntPtr]::Zero -and [RustypadTabsNative]::IsWindowVisible($handle)) {
            $visible = $true
            break
        }
        Start-Sleep -Milliseconds 100
    }
    if ($process.HasExited) {
        throw "rustypad exited before its main window appeared (pid $($process.Id))."
    }
    if (-not $visible) {
        Stop-Rustypad -Process $process
        throw "rustypad main window did not become visible within 15 s (pid $($process.Id))."
    }
    Start-Sleep -Milliseconds 200
    return $process
}

function Send-Text {
    param([IntPtr]$Handle, [string]$Text)
    $sent = 0
    foreach ($character in $Text.ToCharArray()) {
        if ([RustypadTabsNative]::PostText($Handle, [int]$character)) { $sent++ }
        Start-Sleep -Milliseconds 30
    }
    return $sent
}

function Send-KeyDownUp {
    param([IntPtr]$Handle, [int]$VirtualKey)
    # The key-down post is the meaningful result: it can synchronously close
    # the window (Enter on an unsaved prompt or startup error), after which
    # the best-effort key-up post has no window left to target.
    $down = [RustypadTabsNative]::PostMessageW($Handle, 0x0100, [IntPtr]$VirtualKey, [IntPtr]0)
    Start-Sleep -Milliseconds 40
    [void][RustypadTabsNative]::PostMessageW($Handle, 0x0101, [IntPtr]$VirtualKey, [IntPtr]0)
    return [bool]$down
}

# --------------------------------------------------------------- checks ---

$p1 = $null
$p2 = $null
$p3 = $null
$p4 = $null
$p1Pid = 0
$p2Pid = 0
$p3Pid = 0
$p4Pid = 0

try {
    Write-Host ''
    Write-Host 'Phase 1: multi-path startup, typing, tab switch, snapshots, close cancel, forced kill'

    # Check 1: startup multi-path opens both files with the last path active.
    $p1 = Start-Rustypad -ConfigDir $cfgTabs -Documents @($aPath, $bPath)
    $p1Pid = $p1.Id
    $h1 = $p1.MainWindowHandle
    $titleOk1 = Wait-TitleEquals -Handle $h1 -Expected $titleB -TimeoutMs 8000
    Start-Sleep -Milliseconds 400
    $title1 = Get-WindowTitle -Handle $h1
    Add-Result 'startup_multi_path_opens_last_active' $titleOk1 ("pid=$p1Pid windowVisible=True titleMatch=$titleOk1 expected=[$titleB] actual=[$title1]")
    if (-not $titleOk1) { Stop-E2E }

    # Check 2: typing marks the active tab and produces a non-empty snapshot.
    $sentB = Send-Text -Handle $h1 -Text $markerB
    $titleStarB = Wait-TitleEquals -Handle $h1 -Expected $titleModB -TimeoutMs 5000
    $snapB = Wait-Until -TimeoutMs 8000 -Condition {
        $all = @(Get-RecoverySnapshots -RecoveryDir $recoveryTabs -ExpectedPid $p1Pid)
        foreach ($snapshot in $all) {
            if ($snapshot.Valid -and $snapshot.TextLength -gt 0 -and $snapshot.Text.Contains($markerB)) { return $snapshot }
        }
        return $null
    }
    $state2 = @(Get-RecoverySnapshots -RecoveryDir $recoveryTabs -ExpectedPid $p1Pid)
    $valid2 = @($state2 | Where-Object { $_.Valid })
    $snapBLen = 0
    $snapBContains = $false
    if ($null -ne $snapB) {
        $snapBLen = $snapB.TextLength
        $snapBContains = $snapB.Text.Contains($markerB)
    }
    $check2 = ($sentB -eq $markerB.Length) -and $titleStarB -and ($null -ne $snapB) -and ($valid2.Count -ge 1)
    Add-Result 'typing_marks_active_tab_and_snapshot' $check2 ("charsSent=$sentB/$($markerB.Length) modifiedTitleMatch=$titleStarB snapshotFound=$($null -ne $snapB) snapshots=$($state2.Count) validSnapshots=$($valid2.Count) textLen=$snapBLen containsMarker=$snapBContains")
    if (-not $check2) { Stop-E2E }

    # Check 3: switch to the first tab by posted left click on the tab strip.
    $clickedFirst = [RustypadTabsNative]::ClickClient($h1, 40, 57)
    $titleFirstOk = Wait-TitleEquals -Handle $h1 -Expected $titleA -TimeoutMs 5000
    $title3 = Get-WindowTitle -Handle $h1
    Add-Result 'switch_to_first_tab_click' ($clickedFirst -and $titleFirstOk) ("clicked=$clickedFirst titleMatch=$titleFirstOk expected=[$titleA] actual=[$title3]")
    if (-not ($clickedFirst -and $titleFirstOk)) { Stop-E2E }
    Start-Sleep -Milliseconds 300

    # Check 4: typing in the first tab gives it its own snapshot with a
    # different stamp; both snapshots are non-empty and hold their tab's text.
    $sentA = Send-Text -Handle $h1 -Text $markerA
    $titleStarA = Wait-TitleEquals -Handle $h1 -Expected $titleModA -TimeoutMs 5000
    $twoSnaps = Wait-Until -TimeoutMs 8000 -Condition {
        $all = @(Get-RecoverySnapshots -RecoveryDir $recoveryTabs -ExpectedPid $p1Pid)
        if ($all.Count -ne 2) { return $null }
        if (-not ($all[0].Valid -and $all[1].Valid)) { return $null }
        if ($all[0].FileStamp -eq $all[1].FileStamp) { return $null }
        if ($all[0].TextLength -le 0 -or $all[1].TextLength -le 0) { return $null }
        $oneEach = ($all[0].Text.Contains($markerA) -and $all[1].Text.Contains($markerB)) -or ($all[0].Text.Contains($markerB) -and $all[1].Text.Contains($markerA))
        if ($oneEach) { return $true }
        return $null
    }
    Start-Sleep -Milliseconds 150
    $state4 = @(Get-RecoverySnapshots -RecoveryDir $recoveryTabs -ExpectedPid $p1Pid)
    $valid4 = @($state4 | Where-Object { $_.Valid })
    $stampsDistinct4 = $false
    $markersOneEach4 = $false
    $totalLen4 = 0
    if ($valid4.Count -eq 2) {
        $stampsDistinct4 = ($valid4[0].FileStamp -ne $valid4[1].FileStamp)
        $markersOneEach4 = ($valid4[0].Text.Contains($markerA) -and $valid4[1].Text.Contains($markerB)) -or ($valid4[0].Text.Contains($markerB) -and $valid4[1].Text.Contains($markerA))
        $totalLen4 = $valid4[0].TextLength + $valid4[1].TextLength
    }
    $check4 = ($sentA -eq $markerA.Length) -and $titleStarA -and [bool]$twoSnaps -and ($state4.Count -eq 2) -and ($valid4.Count -eq 2) -and $stampsDistinct4 -and $markersOneEach4
    Add-Result 'second_snapshot_for_second_tab' $check4 ("charsSent=$sentA/$($markerA.Length) modifiedTitleMatch=$titleStarA snapshots=$($state4.Count) validSnapshots=$($valid4.Count) distinctStamps=$stampsDistinct4 markersOneEach=$markersOneEach4 totalTextLen=$totalLen4")
    if (-not $check4) { Stop-E2E }

    # Check 5: WM_CLOSE on modified tabs shows the in-window unsaved dialog;
    # Escape cancels it, keeps both snapshots, and Ctrl+Tab still works.
    $closePosted5 = [RustypadTabsNative]::PostMessageW($h1, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 800
    $aliveAfterClose5 = Test-ProcessAlive $p1
    $windowAfterClose5 = [RustypadTabsNative]::IsWindow($h1)
    $titleAfterClose5 = Get-WindowTitle -Handle $h1
    $titleUnchanged5 = [string]::Equals($titleAfterClose5, $titleModA, [System.StringComparison]::Ordinal)
    $dialogBlockedClose5 = $aliveAfterClose5 -and $windowAfterClose5 -and $titleUnchanged5
    $escapePosted5 = Send-KeyDownUp -Handle $h1 -VirtualKey 0x1B
    Start-Sleep -Milliseconds 600
    $aliveAfterEscape5 = Test-ProcessAlive $p1
    $windowAfterEscape5 = [RustypadTabsNative]::IsWindow($h1)
    $stateAfterEscape5 = @(Get-RecoverySnapshots -RecoveryDir $recoveryTabs -ExpectedPid $p1Pid)
    $validAfterEscape5 = @($stateAfterEscape5 | Where-Object { $_.Valid })
    $snapshotsKept5 = ($stateAfterEscape5.Count -eq 2 -and $validAfterEscape5.Count -eq 2)
    $activated5 = $false
    $ctrlTabSent5 = $false
    $switchedAfterCancel5 = $false
    if ($aliveAfterEscape5 -and $windowAfterEscape5) {
        $activated5 = [RustypadTabsNative]::Activate($h1)
        if ($activated5) {
            [RustypadTabsNative]::CtrlTab()
            $ctrlTabSent5 = $true
            $switchedAfterCancel5 = Wait-TitleEquals -Handle $h1 -Expected $titleModB -TimeoutMs 4000
        }
    }
    $titleAfterCancel5 = Get-WindowTitle -Handle $h1
    $check5 = [bool]$closePosted5 -and $dialogBlockedClose5 -and [bool]$escapePosted5 -and $aliveAfterEscape5 -and $windowAfterEscape5 -and $snapshotsKept5 -and $switchedAfterCancel5
    Add-Result 'close_cancel_keeps_tabs_and_snapshots' $check5 ("closePosted=$([bool]$closePosted5) dialogBlockedClose=$dialogBlockedClose5 titleUnchanged=$titleUnchanged5 aliveAfterEscape=$aliveAfterEscape5 windowAfterEscape=$windowAfterEscape5 snapshotsKept=$snapshotsKept5 escapePosted=$([bool]$escapePosted5) activated=$activated5 ctrlTabSent=$ctrlTabSent5 switchedToSecondTab=$switchedAfterCancel5 title=[$titleAfterCancel5]")
    if (-not $check5) { Stop-E2E }

    # Check 6: forced kill keeps two valid version-1 snapshots of that pid
    # with distinct stamps and non-empty text.
    Stop-Rustypad -Process $p1
    $gone6 = Wait-Until -TimeoutMs 4000 -Condition { $null -eq (Get-Process -Id $p1Pid -ErrorAction SilentlyContinue) }
    Start-Sleep -Milliseconds 250
    $state6 = @(Get-RecoverySnapshots -RecoveryDir $recoveryTabs -ExpectedPid $p1Pid)
    $valid6 = @($state6 | Where-Object { $_.Valid })
    $distinct6 = $false
    $totalLen6 = 0
    if ($valid6.Count -eq 2) {
        $distinct6 = ($valid6[0].FileStamp -ne $valid6[1].FileStamp) -and ($valid6[0].RecordStamp -ne $valid6[1].RecordStamp)
        $totalLen6 = $valid6[0].TextLength + $valid6[1].TextLength
    }
    $check6 = $gone6 -and ($state6.Count -eq 2) -and ($valid6.Count -eq 2) -and $distinct6
    Add-Result 'kill_with_modified_tabs_keeps_two_valid_snapshots' $check6 ("processGone=$gone6 snapshots=$($state6.Count) validVersion1SamePid=$($valid6.Count) distinctStamps=$distinct6 totalTextLen=$totalLen6")
    if (-not $check6) { Stop-E2E }

    # ------------------------------------------------ Phase 2: close + Save
    Write-Host ''
    Write-Host 'Phase 2: close with Save writes the active modified file and exits'

    $p2 = Start-Rustypad -ConfigDir $cfgSave -Documents @($cPath, $dPath)
    $p2Pid = $p2.Id
    $h2 = $p2.MainWindowHandle
    $titleDOk = Wait-TitleEquals -Handle $h2 -Expected $titleD -TimeoutMs 8000
    if (-not $titleDOk) {
        Add-Result 'close_with_save_writes_active_file_and_closes' $false ("stage=startupTitle titleMatch=False expected=[$titleD] actual=[$(Get-WindowTitle -Handle $h2)]")
        Stop-E2E
    }
    Start-Sleep -Milliseconds 400
    $sentD = Send-Text -Handle $h2 -Text $markerD
    $titleStarD = Wait-TitleEquals -Handle $h2 -Expected $titleModD -TimeoutMs 5000
    if (-not $titleStarD -or ($sentD -ne $markerD.Length)) {
        Add-Result 'close_with_save_writes_active_file_and_closes' $false ("stage=typing charsSent=$sentD/$($markerD.Length) modifiedTitleMatch=$titleStarD actual=[$(Get-WindowTitle -Handle $h2)]")
        Stop-E2E
    }
    $snapD = Wait-Until -TimeoutMs 8000 -Condition {
        $all = @(Get-RecoverySnapshots -RecoveryDir $recoverySave -ExpectedPid $p2Pid)
        if ($all.Count -ne 1) { return $null }
        if (-not $all[0].Valid) { return $null }
        if ($all[0].TextLength -le 0) { return $null }
        if (-not $all[0].Text.Contains($markerD)) { return $null }
        return $all[0]
    }
    if ($null -eq $snapD) {
        $stateD = @(Get-RecoverySnapshots -RecoveryDir $recoverySave -ExpectedPid $p2Pid)
        Add-Result 'close_with_save_writes_active_file_and_closes' $false ("stage=snapshotFound snapshots=$($stateD.Count) title=[$(Get-WindowTitle -Handle $h2)]")
        Stop-E2E
    }
    $closePosted7 = [RustypadTabsNative]::PostMessageW($h2, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 800
    $aliveBeforeEnter7 = Test-ProcessAlive $p2
    $windowBeforeEnter7 = [RustypadTabsNative]::IsWindow($h2)
    $titleBeforeEnter7 = Get-WindowTitle -Handle $h2
    $dialogReady7 = $aliveBeforeEnter7 -and $windowBeforeEnter7 -and [string]::Equals($titleBeforeEnter7, $titleModD, [System.StringComparison]::Ordinal)
    $enterPosted7 = Send-KeyDownUp -Handle $h2 -VirtualKey 0x0D
    $exited7 = Wait-ProcessExit -Process $p2 -TimeoutMs 8000
    $exitCode7 = Get-ExitCodeOrMinusOne $p2
    $dTextAfter = ''
    if (Test-Path -LiteralPath $dPath -PathType Leaf) {
        $dTextAfter = [System.IO.File]::ReadAllText($dPath, [System.Text.Encoding]::UTF8)
    }
    $dContains = $dTextAfter.Contains($markerD)
    $dLen = $dTextAfter.Length
    $cHashAfter = Get-Sha256Hex $cPath
    $cUnchanged = ($cHashAfter -eq $cHashBefore)
    $snapshotsAfter7 = @(Get-SnapshotFiles -RecoveryDir $recoverySave).Count
    $check7 = [bool]$closePosted7 -and $dialogReady7 -and $enterPosted7 -and $exited7 -and ($exitCode7 -eq 0) -and $dContains -and $cUnchanged
    Add-Result 'close_with_save_writes_active_file_and_closes' $check7 ("startupTitleMatch=True charsSent=$sentD/$($markerD.Length) snapshotFound=True dialogBlockedClose=$dialogReady7 enterPosted=$enterPosted7 exited=$exited7 exitCode=$exitCode7 fileDLen=$dLen containsMarker=$dContains fileCUnchanged=$cUnchanged snapshotsAfter=$snapshotsAfter7")
    if (-not $check7) { Stop-E2E }

    # ------------------------------------- Phase 3: partial startup failure
    Write-Host ''
    Write-Host 'Phase 3: partial startup failure keeps the editor open'

    $p3 = Start-Rustypad -ConfigDir $cfgPartial -Documents @($missingPartial, $ePath)
    $p3Pid = $p3.Id
    $h3 = $p3.MainWindowHandle
    $titleEOk = Wait-TitleEquals -Handle $h3 -Expected $titleE -TimeoutMs 8000
    Start-Sleep -Milliseconds 500
    $aliveWithDialog8 = Test-ProcessAlive $p3
    $windowWithDialog8 = [RustypadTabsNative]::IsWindow($h3)
    $titleWithDialog8 = Get-WindowTitle -Handle $h3
    $titleWithDialogOk8 = [string]::Equals($titleWithDialog8, $titleE, [System.StringComparison]::Ordinal)
    # A clean window would close on WM_CLOSE; while the Message dialog is open
    # the close request is ignored, proving the in-window dialog is present.
    $closeWhileDialog8 = [RustypadTabsNative]::PostMessageW($h3, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 800
    $aliveAfterIgnoredClose8 = Test-ProcessAlive $p3
    $windowAfterIgnoredClose8 = [RustypadTabsNative]::IsWindow($h3)
    $dialogPresent8 = $aliveWithDialog8 -and $windowWithDialog8 -and $titleWithDialogOk8 -and $aliveAfterIgnoredClose8 -and $windowAfterIgnoredClose8
    $enter8 = Send-KeyDownUp -Handle $h3 -VirtualKey 0x0D
    Start-Sleep -Milliseconds 700
    $aliveAfterEnter8 = Test-ProcessAlive $p3
    $windowAfterEnter8 = [RustypadTabsNative]::IsWindow($h3)
    $titleAfterEnter8 = Get-WindowTitle -Handle $h3
    $titleAfterEnterOk8 = [string]::Equals($titleAfterEnter8, $titleE, [System.StringComparison]::Ordinal)
    $close8 = [RustypadTabsNative]::PostMessageW($h3, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
    $exited8 = Wait-ProcessExit -Process $p3 -TimeoutMs 8000
    $exitCode8 = Get-ExitCodeOrMinusOne $p3
    $check8 = $titleEOk -and $dialogPresent8 -and [bool]$closeWhileDialog8 -and $enter8 -and $aliveAfterEnter8 -and $windowAfterEnter8 -and $titleAfterEnterOk8 -and [bool]$close8 -and $exited8 -and ($exitCode8 -eq 0)
    Add-Result 'partial_startup_failure_keeps_editor_open' $check8 ("validTitleShown=$titleEOk aliveWithDialog=$aliveWithDialog8 windowExists=$windowWithDialog8 dialogBlockedClose=$dialogPresent8 enterPosted=$enter8 aliveAfterEnter=$aliveAfterEnter8 windowAfterEnter=$windowAfterEnter8 titleKeptAfterEnter=$titleAfterEnterOk8 closePosted=$([bool]$close8) exitedAfterClose=$exited8 exitCode=$exitCode8")
    if (-not $check8) { Stop-E2E }

    # ------------------------------- Phase 4: all startup paths missing
    Write-Host ''
    Write-Host 'Phase 4: all startup paths missing closes on Enter'

    $p4 = Start-Rustypad -ConfigDir $cfgMissing -Documents @($missingOnly)
    $p4Pid = $p4.Id
    $h4 = $p4.MainWindowHandle
    Start-Sleep -Milliseconds 600
    $window9 = [RustypadTabsNative]::IsWindow($h4)
    $alive9 = Test-ProcessAlive $p4
    $enter9 = Send-KeyDownUp -Handle $h4 -VirtualKey 0x0D
    $exited9 = Wait-ProcessExit -Process $p4 -TimeoutMs 8000
    $exitCode9 = Get-ExitCodeOrMinusOne $p4
    $check9 = $window9 -and $alive9 -and $enter9 -and $exited9 -and ($exitCode9 -eq 0)
    Add-Result 'all_missing_startup_closes_on_enter' $check9 ("windowShown=$window9 alive=$alive9 enterPosted=$enter9 exited=$exited9 exitCode=$exitCode9")
    if (-not $check9) { Stop-E2E }
} catch {
    if ($_.Exception.Message -ne $script:StopToken) {
        Add-Result 'unexpected_error' $false $_.Exception.Message
    }
} finally {
    foreach ($process in @($p1, $p2, $p3, $p4)) { Stop-Rustypad -Process $process }
    # Also stop any process this script started that is no longer referenced
    # above (for example after an early failure); only its own tracked PIDs.
    foreach ($process in @($script:StartedProcesses)) { Stop-Rustypad -Process $process }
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
foreach ($trackedPid in @($script:TrackedPids)) {
    if (Get-Process -Id $trackedPid -ErrorAction SilentlyContinue) { [void]$leftPids.Add($trackedPid) }
}
Add-Result 'started_processes_stopped' ($leftPids.Count -eq 0) ("started=$(@($script:TrackedPids).Count) stillRunning=$($leftPids.Count)")
$tempGone = -not (Test-Path -LiteralPath $tempRoot)
Add-Result 'isolated_temp_dir_removed' $tempGone "tempDirRemoved=$tempGone"

Write-Host ''
Write-Host ("Checks: {0} passed, {1} failed" -f $script:Passed, $script:Failed)
if ($script:Failed -eq 0) {
    Write-Host 'E2E_TABS_OK' -ForegroundColor Green
    Wait-IfNeeded
    exit 0
}
Wait-IfNeeded
exit 1
