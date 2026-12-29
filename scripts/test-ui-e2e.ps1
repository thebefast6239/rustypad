# Automated real-process keyboard/UI E2E check for rustypad (Windows only).
#
# WHAT IT IS: launches the built rustypad.exe in fresh isolated temporary
# config directories and drives the real window with Win32 messages to verify
# the keyboard and accessibility paths added for this milestone:
#   1. F10 menu keyboard navigation and settings toggles (View -> Word Wrap,
#      Settings -> Restore last session), Escape closing the menu and typing
#      back in the editor with a matching recovery snapshot.
#   2. Edit menu Select All activated by keyboard, followed by typing: the
#      selection is replaced and focus returned to the editor.
#   3. Find/Replace panel opened from the Edit menu: typing the query and the
#      replacement, Tab focus order to Replace All, the confirmation dialog
#      (Escape cancels without a change, Enter applies in memory), and saving
#      the result through the File menu.
#   4. look.json language following: default language from look.json (no
#      --lang), live language switch de-DE -> fr-FR preserving the document,
#      look.json winning over --lang, and --lang without a look file; plus
#      the Editor Font dialog keyboard path (Right to Custom, Tab to Size
#      minus, Space steps 19 -> 18, Apply writes editor_font/editor_font_size,
#      reopen, Left back to Follow, Apply clears both overrides).
#   5. Recovery Snapshots manager: seeded dead-owner snapshot, Tab -> Restore,
#      Enter restores and hands off the snapshot; Delete opens the delete
#      confirmation, Escape keeps the snapshot, Alt+D removes it; Tab x2 ->
#      Close (empty list cycle Refresh -> Close) activated with Space returns
#      focus to the editor.
#   6. Session restore notice: a seeded dead session with a missing file shows
#      the notice strip; typing works while it is visible, Escape dismisses
#      it, typing keeps appending. The strip is observed through UI
#      Automation (Role::Status accessible name before/after Escape).
#
# WHAT IT IS NOT: this is not a substitute for manual GUI review or a screen
# reader test. It requires an interactive Windows desktop session. Most input
# is posted directly to the window (WM_CHAR / WM_KEYDOWN / WM_KEYUP), which
# needs no foreground. Because GPUI reads modifiers from the live keyboard
# state, every posted key first waits (bounded) for physical Shift/Ctrl/Alt/
# Win keys to be released, so a person using the desktop during the run does
# not turn posted keys into modified shortcuts. Only the Alt+D confirmation
# chord in the delete dialog uses keybd_event after foreground activation
# (Activate + foreground check), like the Ctrl+Tab check in
# test-tabs-e2e.ps1. It is not part of check.bat or CI. Mouse-only affordances
# outside these keyboard paths (for example the pointer click on the Delete
# button) are not exercised here.
#
# DATA SAFETY / ISOLATION: every launched rustypad process gets
# RUSTYPAD_CONFIG_DIR pointing at a fresh folder inside
# %TEMP%\rustypad-ui-e2e-<guid> and RUSTYFILES_LOOK only inside that folder
# (or removed). Fixtures live only inside that temporary folder. The real
# %APPDATA%/%LOCALAPPDATA% rustypad data and the user's documents are never
# touched. Only synthetic markers are typed; document text is never printed
# (the UIA probe compares accessible names in memory and prints only
# booleans). The script stops only process IDs it started and removes the
# temporary folder in finally.
#
# PORTABILITY: snapshot parsing uses [System.IO.File]::ReadAllText with an
# explicit UTF-8 encoding and Get-Sha256Hex from common.ps1 (no Get-FileHash
# autoload), so it also works through cmd /c test-ui-e2e.bat. The script
# source is pure ASCII.
#
# USAGE (Windows PowerShell 5.1+):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-ui-e2e.ps1
#   or double-click test-ui-e2e.bat (RUSTYPAD_NO_PAUSE=1 skips the final pause).
# Default executable: target\release\rustypad.exe. If that default file is
# missing, the script first runs 'cargo build --release --locked'. Use
# -Exe <path> to test another build; an explicitly given path that is missing
# fails without building. Exit code 0 and the last line E2E_UI_OK only when
# every check passed.

param(
    [string]$Exe = ''
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

$script:StopToken = '__RUSTYPAD_UI_E2E_STOP__'
$script:Passed = 0
$script:Failed = 0

# Virtual-key codes used by the posted key sequences.
$vkTab = 0x09
$vkEnter = 0x0D
$vkEscape = 0x1B
$vkLeft = 0x25
$vkRight = 0x27
$vkDown = 0x28
$vkDelete = 0x2E
$vkF10 = 0x79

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

function Format-TriState {
    param($Value)
    if ($null -eq $Value) { return 'unavailable' }
    if ($Value -eq $true) { return 'yes' }
    return 'no'
}

# ------------------------------------------------- executable selection ---

if (-not $Exe) {
    $exePath = Join-Path $ProjectRoot 'target\release\rustypad.exe'
    if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
        Write-Host 'target\release\rustypad.exe not found; running cargo build --release --locked ...'
        & cargo build --release --locked
        if ($LASTEXITCODE -ne 0) {
            Fail 'cargo build --release --locked failed. Fix the build (or run build.bat/package.bat), then rerun test-ui-e2e.bat.'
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

if (-not ('RustypadUiNative' -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;

public static class RustypadUiNative {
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
    public static extern short GetAsyncKeyState(int virtualKey);

    // True while any keyboard modifier (Shift, Ctrl, Alt, Win) is physically
    // down anywhere on the desktop. GPUI builds each posted key's modifiers
    // from the live key state, so a real user holding a modifier would turn a
    // posted Tab/Down/Enter into Shift+Tab/Ctrl+Enter and cause stray edits.
    public static bool ModifiersDown() {
        int[] keys = { 0x10, 0x11, 0x12, 0x5B, 0x5C };
        foreach (int key in keys) {
            if ((GetAsyncKeyState(key) & 0x8000) != 0) {
                return true;
            }
        }
        return false;
    }

    public static string GetTitle(IntPtr hWnd) {
        StringBuilder buffer = new StringBuilder(512);
        GetWindowTextW(hWnd, buffer, buffer.Capacity);
        return buffer.ToString();
    }

    public static bool PostText(IntPtr hWnd, int character) {
        return PostMessageW(hWnd, 0x0102, new IntPtr(character), IntPtr.Zero);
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

    // Alt+D chord for the delete confirmation dialog (VK_MENU + 'D').
    public static void AltD() {
        keybd_event(0x12, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(60);
        keybd_event(0x44, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(70);
        keybd_event(0x44, 0, 2, UIntPtr.Zero);
        System.Threading.Thread.Sleep(60);
        keybd_event(0x12, 0, 2, UIntPtr.Zero);
    }
}
'@
}

# ------------------------------------------------- isolated temp fixture ---

$tempBase = $env:TEMP
if (-not $tempBase) { $tempBase = [System.IO.Path]::GetTempPath() }
$tempRoot = Join-Path $tempBase ("rustypad-ui-e2e-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tempRoot -Force | Out-Null

$fixtureDir = Join-Path $tempRoot 'fixtures'
$cfgMenu = Join-Path $tempRoot 'config-menu'
$cfgEdit = Join-Path $tempRoot 'config-edit'
$cfgFind = Join-Path $tempRoot 'config-find'
$cfgLook = Join-Path $tempRoot 'config-look'
$cfgLookArg = Join-Path $tempRoot 'config-look-arg'
$cfgLang = Join-Path $tempRoot 'config-lang'
$cfgFont = Join-Path $tempRoot 'config-font'
$cfgMgr = Join-Path $tempRoot 'config-manager'
$cfgNotice = Join-Path $tempRoot 'config-notice'
foreach ($dir in @($fixtureDir, $cfgMenu, $cfgEdit, $cfgFind, $cfgLook, $cfgLookArg, $cfgLang, $cfgFont, $cfgMgr, $cfgNotice)) {
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
}

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)

$findPath = Join-Path $fixtureDir 'find.txt'
$findOriginal = 'alpha alpha alpha'
$findReplaced = 'BETA BETA BETA'
[System.IO.File]::WriteAllText($findPath, $findOriginal, $utf8NoBom)
$findOriginalHash = Get-Sha256Hex $findPath

$lookLivePath = Join-Path $tempRoot 'look-live.json'
$lookDePath = Join-Path $tempRoot 'look-de.json'
$lookFontPath = Join-Path $tempRoot 'look-font.json'
$lookDeText = '{"version":1,"theme":"light","language":"de-DE","font":"Consolas","text_percent":125}'
$lookFrText = '{"version":1,"theme":"light","language":"fr-FR","font":"Consolas","text_percent":125}'
$lookFontText = '{"version":1,"theme":"light","font":"Consolas","text_percent":125}'
[System.IO.File]::WriteAllText($lookLivePath, $lookDeText, $utf8NoBom)
[System.IO.File]::WriteAllText($lookDePath, $lookDeText, $utf8NoBom)
[System.IO.File]::WriteAllText($lookFontPath, $lookFontText, $utf8NoBom)

$titleUntitled = 'Untitled - rustypad'
$titleUntitledMod = '*Untitled - rustypad'
$titleDeUntitled = 'Unbenannt - rustypad'
$titleDeUntitledMod = '*Unbenannt - rustypad'
$titleFrUntitled = 'Sans titre - rustypad'
$titleFrUntitledMod = '*Sans titre - rustypad'
$titleFind = 'find.txt - rustypad'
$titleFindMod = '*find.txt - rustypad'

# Environment inherited only by the children started below; restored in finally.
$oldConfig = $env:RUSTYPAD_CONFIG_DIR
$oldLook = $env:RUSTYFILES_LOOK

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

function Get-SettingsObject {
    param([string]$ConfigDir)
    $path = Join-Path $ConfigDir 'settings.json'
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { return $null }
    try {
        $raw = [System.IO.File]::ReadAllText($path, [System.Text.Encoding]::UTF8)
        return ($raw | ConvertFrom-Json)
    } catch {
        return $null
    }
}

function Write-Utf8File {
    param([string]$Path, [string]$Text)
    [System.IO.File]::WriteAllText($Path, $Text, (New-Object System.Text.UTF8Encoding($false)))
}

# Replaces a file atomically on the same volume (temp file + replace), which
# mirrors how RustyFiles rewrites look.json and makes the 500 ms watcher see
# the new bytes as one change.
function Write-Utf8FileAtomic {
    param([string]$Path, [string]$Text)
    $tmp = $Path + '.tmp'
    Write-Utf8File -Path $tmp -Text $Text
    if (Test-Path -LiteralPath $Path -PathType Leaf) {
        try {
            # [NullString]::Value passes a real null backup path (a plain
            # $null is converted to an empty string by PowerShell).
            [System.IO.File]::Replace($tmp, $Path, [NullString]::Value)
            return
        } catch {
            # Fall through to delete + move.
            if (Test-Path -LiteralPath $Path) { [System.IO.File]::Delete($Path) }
        }
    }
    [System.IO.File]::Move($tmp, $Path)
}

function Get-DeadPid {
    param([int[]]$Exclude = @())
    for ($candidate = 310000; $candidate -le 310400; $candidate += 4) {
        if ($Exclude -contains $candidate) { continue }
        if ($null -eq (Get-Process -Id $candidate -ErrorAction SilentlyContinue)) { return $candidate }
    }
    throw 'No unused PID candidate found for a dead-owner fixture.'
}

# Writes a canonical dead-owner recovery snapshot record
# (recovery-<pid>-<stamp>.json). The JSON field names match recovery.rs:
# version, pid, stamp, saved_at_ms, original_path, encoding, line_ending, text.
# TextEncoding serializes as "Utf8"; LineEnding uses lowercase names ("lf").
function Write-RecoveryFixture {
    param([string]$Dir, [int]$OwnerPid, [uint64]$Stamp, [uint64]$SavedAtMs, [string]$Text)
    New-Item -ItemType Directory -Path $Dir -Force | Out-Null
    $record = [ordered]@{
        version = 1
        pid = $OwnerPid
        stamp = $Stamp
        saved_at_ms = $SavedAtMs
        original_path = $null
        encoding = 'Utf8'
        line_ending = 'lf'
        text = $Text
    }
    $path = Join-Path $Dir ("recovery-{0}-{1}.json" -f $OwnerPid, $Stamp)
    [System.IO.File]::WriteAllText($path, ($record | ConvertTo-Json -Compress), (New-Object System.Text.UTF8Encoding($false)))
    return $path
}

# Writes a canonical dead-owner session record (session-<pid>-<stamp>.json)
# with one saved-path tab. The JSON field names match session.rs.
function Write-SessionFixture {
    param([string]$Dir, [int]$OwnerPid, [uint64]$Stamp, [uint64]$SavedAtMs, [string]$TabPath)
    New-Item -ItemType Directory -Path $Dir -Force | Out-Null
    $record = [ordered]@{
        version = 1
        pid = $OwnerPid
        stamp = $Stamp
        saved_at_ms = $SavedAtMs
        active_tab = 0
        tabs = @([ordered]@{
            path = $TabPath
            cursor = 0
            anchor = $null
            scroll_y = 0.0
        })
    }
    $path = Join-Path $Dir ("session-{0}-{1}.json" -f $OwnerPid, $Stamp)
    [System.IO.File]::WriteAllText($path, ($record | ConvertTo-Json -Compress -Depth 5), (New-Object System.Text.UTF8Encoding($false)))
    return $path
}

# Returns every snapshot file in RecoveryDir with file-name/record validation
# against ExpectedPid. Valid is true only for a canonical
# recovery-<pid>-<stamp>.json file whose JSON record has version 1, the same
# pid and stamp, and non-empty text. Text is kept only for in-memory
# equality/length checks and is never printed.
function Get-RecoverySnapshots {
    param([string]$RecoveryDir, [int]$ExpectedPid)
    $snapshots = New-Object System.Collections.ArrayList
    if (-not (Test-Path -LiteralPath $RecoveryDir -PathType Container)) { return $snapshots }
    $files = @(Get-ChildItem -LiteralPath $RecoveryDir -Filter 'recovery-*.json' -File -ErrorAction SilentlyContinue | Sort-Object Name)
    foreach ($file in $files) {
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
        [void]$snapshots.Add([pscustomobject]@{
            Path = $file.FullName
            Name = $file.Name
            FilePid = $filePid
            FileStamp = $fileStamp
            RecordStamp = $recordStamp
            Valid = $valid
            Text = $text
            TextLength = $text.Length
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

# Waits until exactly one valid snapshot for ExpectedPid exists with text
# exactly equal (ordinal) to ExpectedText; returns that snapshot or $null.
# Used for untitled documents whose only tab belongs to the tested process.
function Wait-SingleSnapshotExact {
    param([string]$RecoveryDir, [int]$ExpectedPid, [string]$ExpectedText, [int]$TimeoutMs = 8000)
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($stopwatch.ElapsedMilliseconds -lt $TimeoutMs) {
        $all = @(Get-RecoverySnapshots -RecoveryDir $RecoveryDir -ExpectedPid $ExpectedPid)
        if ($all.Count -eq 1 -and $all[0].Valid -and [string]::Equals($all[0].Text, $ExpectedText, [System.StringComparison]::Ordinal)) {
            return $all[0]
        }
        Start-Sleep -Milliseconds 100
    }
    $all = @(Get-RecoverySnapshots -RecoveryDir $RecoveryDir -ExpectedPid $ExpectedPid)
    if ($all.Count -eq 1 -and $all[0].Valid -and [string]::Equals($all[0].Text, $ExpectedText, [System.StringComparison]::Ordinal)) {
        return $all[0]
    }
    return $null
}

# Observes the AccessKit accessibility tree through UI Automation: checks
# whether an element whose accessible name equals Text is present (or, with
# ExpectedPresent false, absent). Returns $true when the expected state was
# observed within TimeoutMs, $false when it timed out, and $null when the
# UIAutomation client assemblies are unavailable. No accessible name is
# printed or stored.
function Get-UiaNameProbe {
    param([IntPtr]$Handle, [string]$Text, [bool]$ExpectedPresent, [int]$TimeoutMs = 3000)
    try {
        Add-Type -AssemblyName UIAutomationClient -ErrorAction Stop
        Add-Type -AssemblyName UIAutomationTypes -ErrorAction Stop
    } catch {
        return $null
    }
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($stopwatch.ElapsedMilliseconds -lt $TimeoutMs) {
        try {
            $root = [System.Windows.Automation.AutomationElement]::FromHandle($Handle)
            if ($null -ne $root) {
                $condition = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Text)
                $found = $root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
                $present = ($null -ne $found)
                if ($present -eq $ExpectedPresent) { return $true }
            }
        } catch {
            # The provider can be briefly unavailable while the tree updates.
        }
        Start-Sleep -Milliseconds 200
    }
    return $false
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

function Get-WindowTitle {
    param([IntPtr]$Handle)
    if (-not [RustypadUiNative]::IsWindow($Handle)) { return '' }
    return [RustypadUiNative]::GetTitle($Handle)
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

# Starts rustypad with a per-launch isolated config dir, optional look file and
# quoted arguments; waits for a visible main window.
function Start-Rustypad {
    param(
        [string]$ConfigDir,
        [string[]]$Arguments = @(),
        [string[]]$Documents = @(),
        [string]$LookPath = ''
    )
    $env:RUSTYPAD_CONFIG_DIR = $ConfigDir
    if ($LookPath) {
        $env:RUSTYFILES_LOOK = $LookPath
    } else {
        Remove-Item Env:\RUSTYFILES_LOOK -ErrorAction SilentlyContinue
    }
    $quoted = @()
    foreach ($argument in $Arguments) { $quoted += ('"' + $argument + '"') }
    foreach ($document in $Documents) { $quoted += ('"' + $document + '"') }
    $options = @{}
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
        if ($handle -ne [IntPtr]::Zero -and [RustypadUiNative]::IsWindowVisible($handle)) {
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
    Start-Sleep -Milliseconds 250
    return $process
}

function Send-Text {
    param([IntPtr]$Handle, [string]$Text)
    $sent = 0
    foreach ($character in $Text.ToCharArray()) {
        if ([RustypadUiNative]::PostText($Handle, [int]$character)) { $sent++ }
        Start-Sleep -Milliseconds 30
    }
    return $sent
}

# Posted keys are dispatched by GPUI with modifiers read from the live
# keyboard state (GetKeyState), not from the synthetic message. If a person
# using the desktop holds Shift/Ctrl/Alt/Win at that moment, an intended Down
# or Enter becomes Shift+Down / Ctrl+Enter and is ignored or edits the wrong
# target. Wait for all physical modifiers to be released before posting a key
# (bounded, so a stuck key cannot hang the script forever).
function Wait-ModifiersClear {
    param([int]$TimeoutMs = 4000)
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    while ([RustypadUiNative]::ModifiersDown() -and $stopwatch.ElapsedMilliseconds -lt $TimeoutMs) {
        Start-Sleep -Milliseconds 20
    }
}

function Send-KeyDownUp {
    param([IntPtr]$Handle, [int]$VirtualKey)
    Wait-ModifiersClear
    [void][RustypadUiNative]::PostMessageW($Handle, 0x0100, [IntPtr]$VirtualKey, [IntPtr]0)
    Start-Sleep -Milliseconds 40
    [void][RustypadUiNative]::PostMessageW($Handle, 0x0101, [IntPtr]$VirtualKey, [IntPtr]0)
}

# Posts a sequence of virtual keys (key-down, 35 ms, key-up, DelayMs pause).
# Modifier state is re-checked before every key so a modifier pressed by the
# person at the desktop mid-sequence waits instead of corrupting that key.
function Send-KeySequence {
    param([IntPtr]$Handle, [int[]]$Keys, [int]$DelayMs = 130)
    foreach ($virtualKey in $Keys) {
        if (-not [RustypadUiNative]::IsWindow($Handle)) { return }
        Wait-ModifiersClear
        [void][RustypadUiNative]::PostMessageW($Handle, 0x0100, [IntPtr]$virtualKey, [IntPtr]0)
        Start-Sleep -Milliseconds 35
        [void][RustypadUiNative]::PostMessageW($Handle, 0x0101, [IntPtr]$virtualKey, [IntPtr]0)
        Start-Sleep -Milliseconds $DelayMs
    }
}

# Space is activated on key-up by the menu popup, find panel sink, recovery
# manager and font dialog; a plain key-down/key-up pair follows that path.
function Send-SpaceKey {
    param([IntPtr]$Handle)
    Wait-ModifiersClear
    [void][RustypadUiNative]::PostMessageW($Handle, 0x0100, [IntPtr]0x20, [IntPtr]0)
    Start-Sleep -Milliseconds 45
    [void][RustypadUiNative]::PostMessageW($Handle, 0x0101, [IntPtr]0x20, [IntPtr]0)
}

# --------------------------------------------------------------- checks ---

$p = $null

try {
    # ------------------------------------------- Phase 1: F10 menu keyboard
    Write-Host ''
    Write-Host 'Phase 1: F10 menu keyboard navigation, settings toggles, Escape and focus'

    $p = Start-Rustypad -ConfigDir $cfgMenu -Arguments @('--lang', 'en')
    $h = $p.MainWindowHandle
    $appPid = $p.Id
    $titleOk = Wait-TitleEquals -Handle $h -Expected $titleUntitled -TimeoutMs 8000
    Add-Result 'menu_phase_startup_untitled_en' $titleOk ("pid=$appPid expected=[$titleUntitled] actual=[$(Get-WindowTitle -Handle $h)]")
    if (-not $titleOk) { Stop-E2E }
    Start-Sleep -Milliseconds 250

    # F10 opens the File menu with the first actionable row (New) highlighted;
    # Right moves File -> Edit -> View (first row Word Wrap highlighted); Enter
    # activates the highlighted row. Default word_wrap is true.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkRight, $vkRight) -DelayMs 140
    Send-KeyDownUp -Handle $h -VirtualKey $vkEnter
    Start-Sleep -Milliseconds 250
    $wordWrapOff = [bool](Wait-Until -TimeoutMs 4000 -Condition {
        $s = Get-SettingsObject -ConfigDir $cfgMenu
        return ($null -ne $s) -and ((Get-JsonProp $s 'word_wrap') -eq $false)
    })
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkRight, $vkRight, $vkEnter) -DelayMs 140
    Start-Sleep -Milliseconds 250
    $wordWrapBackOn = [bool](Wait-Until -TimeoutMs 4000 -Condition {
        $s = Get-SettingsObject -ConfigDir $cfgMenu
        return ($null -ne $s) -and ((Get-JsonProp $s 'word_wrap') -eq $true)
    })
    $check2 = $wordWrapOff -and $wordWrapBackOn
    Add-Result 'menu_view_word_wrap_toggles_off_and_on' $check2 ("wordWrapToggledOff=$wordWrapOff wordWrapToggledBackOn=$wordWrapBackOn")
    if (-not $check2) { Stop-E2E }

    # Settings menu actionable order: Follow RustyFiles (0), System (1),
    # Light (2), Dark (3), Black (4), Editor Font (5), Restore last session
    # (6), Text Defaults (7, Windows), About (8). Six Downs reach Restore
    # last session; default restore_session is true.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkRight, $vkRight, $vkRight, $vkDown, $vkDown, $vkDown, $vkDown, $vkDown, $vkDown, $vkEnter) -DelayMs 120
    Start-Sleep -Milliseconds 250
    $restoreOff = [bool](Wait-Until -TimeoutMs 4000 -Condition {
        $s = Get-SettingsObject -ConfigDir $cfgMenu
        return ($null -ne $s) -and ((Get-JsonProp $s 'restore_session') -eq $false)
    })
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkRight, $vkRight, $vkRight, $vkDown, $vkDown, $vkDown, $vkDown, $vkDown, $vkDown, $vkEnter) -DelayMs 120
    Start-Sleep -Milliseconds 250
    $restoreBackOn = [bool](Wait-Until -TimeoutMs 4000 -Condition {
        $s = Get-SettingsObject -ConfigDir $cfgMenu
        return ($null -ne $s) -and ((Get-JsonProp $s 'restore_session') -eq $true)
    })
    $check3 = $restoreOff -and $restoreBackOn
    Add-Result 'menu_settings_restore_session_toggles_off_and_on' $check3 ("restoreSessionToggledOff=$restoreOff restoreSessionToggledBackOn=$restoreBackOn")
    if (-not $check3) { Stop-E2E }

    # F10 opens File, Escape dismisses the menu and returns focus to the
    # editor: typing the marker reaches the document and its recovery snapshot.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeyDownUp -Handle $h -VirtualKey $vkEscape
    Start-Sleep -Milliseconds 300
    $markerMenu = 'MenuMark'
    $sentMenu = Send-Text -Handle $h -Text $markerMenu
    $starMenu = Wait-TitleEquals -Handle $h -Expected $titleUntitledMod -TimeoutMs 4000
    $snapMenu = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgMenu 'recovery') -ExpectedPid $appPid -ExpectedText $markerMenu -TimeoutMs 8000
    $check4 = ($sentMenu -eq $markerMenu.Length) -and $starMenu -and ($null -ne $snapMenu)
    Add-Result 'menu_escape_closes_and_typing_returns_to_editor' $check4 ("charsSent=$sentMenu/$($markerMenu.Length) modifiedTitleMatch=$starMenu snapshotExact=$($null -ne $snapMenu) title=[$(Get-WindowTitle -Handle $h)]")
    if (-not $check4) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # ------------------------------- Phase 2: Edit -> Select All refocus
    Write-Host ''
    Write-Host 'Phase 2: Edit menu Select All via keyboard restores editor focus'

    $p = Start-Rustypad -ConfigDir $cfgEdit -Arguments @('--lang', 'en')
    $h = $p.MainWindowHandle
    $appPid = $p.Id
    $titleOk = Wait-TitleEquals -Handle $h -Expected $titleUntitled -TimeoutMs 8000
    if (-not $titleOk) {
        Add-Result 'edit_select_all_refocuses_editor' $false ("stage=startupTitle expected=[$titleUntitled] actual=[$(Get-WindowTitle -Handle $h)]")
        Stop-E2E
    }
    Start-Sleep -Milliseconds 250

    $oldText = 'old'
    $sentOld = Send-Text -Handle $h -Text $oldText
    $snapOld = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgEdit 'recovery') -ExpectedPid $appPid -ExpectedText $oldText -TimeoutMs 8000
    if (($sentOld -ne $oldText.Length) -or ($null -eq $snapOld)) {
        Add-Result 'edit_select_all_refocuses_editor' $false ("stage=seed charsSent=$sentOld/$($oldText.Length) snapshotExact=$($null -ne $snapOld)")
        Stop-E2E
    }

    # Edit menu actionable order: Undo (0), Redo (1), Cut (2), Copy (3),
    # Paste (4), Select All (5), Find (6), Find Next (7), Find Previous (8),
    # Replace (9). F10 -> Right opens Edit with Undo highlighted; five Downs
    # reach Select All; Enter runs it and returns focus to the editor.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkRight, $vkDown, $vkDown, $vkDown, $vkDown, $vkDown, $vkEnter) -DelayMs 130
    Start-Sleep -Milliseconds 300
    $markerSelect = 'S'
    $sentSelect = Send-Text -Handle $h -Text $markerSelect
    $starSelect = Wait-TitleEquals -Handle $h -Expected $titleUntitledMod -TimeoutMs 4000
    $snapSelect = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgEdit 'recovery') -ExpectedPid $appPid -ExpectedText $markerSelect -TimeoutMs 8000
    $check5 = ($sentSelect -eq 1) -and $starSelect -and ($null -ne $snapSelect)
    Add-Result 'edit_select_all_refocuses_editor' $check5 ("charsSent=$sentSelect/1 modifiedTitleMatch=$starSelect snapshotEqualsMarker=$($null -ne $snapSelect) title=[$(Get-WindowTitle -Handle $h)]")
    if (-not $check5) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # -------------------------------------- Phase 3: Find and Replace
    Write-Host ''
    Write-Host 'Phase 3: Find/Replace panel via keyboard, Replace All confirm, save'

    $p = Start-Rustypad -ConfigDir $cfgFind -Arguments @('--lang', 'en') -Documents @($findPath)
    $h = $p.MainWindowHandle
    $appPid = $p.Id
    $titleOk = Wait-TitleEquals -Handle $h -Expected $titleFind -TimeoutMs 8000
    Add-Result 'find_replace_file_opens_with_title' $titleOk ("pid=$appPid expected=[$titleFind] actual=[$(Get-WindowTitle -Handle $h)]")
    if (-not $titleOk) { Stop-E2E }
    Start-Sleep -Milliseconds 300

    # F10 -> Right (Edit, Undo highlighted) -> nine Downs (Replace) -> Enter.
    # The replace panel opens with the query field focused and empty.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    $editReplaceKeys = @($vkRight)
    for ($i = 0; $i -lt 9; $i++) { $editReplaceKeys += $vkDown }
    $editReplaceKeys += $vkEnter
    Send-KeySequence -Handle $h -Keys $editReplaceKeys -DelayMs 120
    Start-Sleep -Milliseconds 300
    $sentQuery = Send-Text -Handle $h -Text 'alpha'
    Start-Sleep -Milliseconds 700
    # Tab from the query field moves to the replacement field.
    Send-KeyDownUp -Handle $h -VirtualKey $vkTab
    Start-Sleep -Milliseconds 220
    $sentReplace = Send-Text -Handle $h -Text 'BETA'
    Start-Sleep -Milliseconds 250
    # Replace-mode focus order after the replacement field: Match case,
    # Whole word, Previous, Next, Replace one, Replace All, Close.
    # Previous/Next/Replace one/Replace All are enabled because the query is
    # non-empty, the 120 ms search settled and three matches exist.
    Send-KeySequence -Handle $h -Keys @($vkTab, $vkTab, $vkTab, $vkTab, $vkTab, $vkTab) -DelayMs 140
    Send-KeyDownUp -Handle $h -VirtualKey $vkEnter
    Start-Sleep -Milliseconds 350
    # Replace All confirmation dialog: Escape cancels it, keeps the panel and
    # returns focus to the replacement field; document and file are unchanged.
    Send-KeyDownUp -Handle $h -VirtualKey $vkEscape
    Start-Sleep -Milliseconds 400
    $titleAfterCancel = Get-WindowTitle -Handle $h
    $titleCleanCancel = [string]::Equals($titleAfterCancel, $titleFind, [System.StringComparison]::Ordinal)
    $hashAfterCancel = Get-Sha256Hex $findPath
    $fileUnchangedCancel = [string]::Equals($hashAfterCancel, $findOriginalHash, [System.StringComparison]::OrdinalIgnoreCase)
    $check7 = $titleCleanCancel -and $fileUnchangedCancel
    Add-Result 'find_replace_confirm_escape_keeps_document_clean' $check7 ("titleClean=$titleCleanCancel fileUnchanged=$fileUnchangedCancel charsSentQuery=$sentQuery/5 charsSentReplace=$sentReplace/4 title=[$titleAfterCancel]")
    if (-not $check7) { Stop-E2E }

    # Repeat from the replacement field: six Tabs reach Replace All again;
    # Enter opens the confirmation and Enter confirms it.
    Send-KeySequence -Handle $h -Keys @($vkTab, $vkTab, $vkTab, $vkTab, $vkTab, $vkTab) -DelayMs 140
    Send-KeyDownUp -Handle $h -VirtualKey $vkEnter
    Start-Sleep -Milliseconds 400
    Send-KeyDownUp -Handle $h -VirtualKey $vkEnter
    $starReplaced = Wait-TitleEquals -Handle $h -Expected $titleFindMod -TimeoutMs 5000
    $snapReplaced = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgFind 'recovery') -ExpectedPid $appPid -ExpectedText $findReplaced -TimeoutMs 8000
    $hashAfterReplace = Get-Sha256Hex $findPath
    $diskStillOriginal = [string]::Equals($hashAfterReplace, $findOriginalHash, [System.StringComparison]::OrdinalIgnoreCase)
    $check8 = $starReplaced -and ($null -ne $snapReplaced) -and $diskStillOriginal
    Add-Result 'find_replace_confirm_applies_replace_all_in_memory' $check8 ("modifiedTitleMatch=$starReplaced snapshotEqualsReplaced=$($null -ne $snapReplaced) diskStillOriginal=$diskStillOriginal title=[$(Get-WindowTitle -Handle $h)]")
    if (-not $check8) { Stop-E2E }

    # File -> Save via keyboard: F10 opens File with New highlighted. Opening
    # find.txt recorded it in this fresh config's recent list, so the
    # actionable order is New (0), Open (1), find.txt recent (2), Clear Recent
    # Files (3), Save (4); four Downs reach Save and Enter saves the active tab.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkDown, $vkDown, $vkDown, $vkDown, $vkEnter) -DelayMs 130
    Start-Sleep -Milliseconds 400
    $titleCleanSave = Wait-TitleEquals -Handle $h -Expected $titleFind -TimeoutMs 5000
    $fileTextAfterSave = ''
    if (Test-Path -LiteralPath $findPath -PathType Leaf) {
        $fileTextAfterSave = [System.IO.File]::ReadAllText($findPath, [System.Text.Encoding]::UTF8)
    }
    $fileTextExact = [string]::Equals($fileTextAfterSave, $findReplaced, [System.StringComparison]::Ordinal)
    $snapshotsCleared = [bool](Wait-Until -TimeoutMs 5000 -Condition {
        return (@(Get-RecoverySnapshots -RecoveryDir (Join-Path $cfgFind 'recovery') -ExpectedPid $appPid).Count -eq 0)
    })
    $check9 = $titleCleanSave -and $fileTextExact -and $snapshotsCleared
    Add-Result 'find_replace_menu_save_writes_file_and_clears_snapshot' $check9 ("titleClean=$titleCleanSave fileTextExact=$fileTextExact fileLen=$($fileTextAfterSave.Length) snapshotCleared=$snapshotsCleared")
    if (-not $check9) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # ------------- Phase 4: look.json language follow and Editor Font dialog
    Write-Host ''
    Write-Host 'Phase 4: look.json language following and Editor Font dialog keyboard'

    # 4a: bare launch with a look file (language de-DE) and no --lang: the
    # interface language follows look.json.
    $p = Start-Rustypad -ConfigDir $cfgLook -LookPath $lookLivePath
    $h = $p.MainWindowHandle
    $appPid = $p.Id
    $titleDeOk = Wait-TitleEquals -Handle $h -Expected $titleDeUntitled -TimeoutMs 8000
    Add-Result 'look_language_default_de_follows_look_json' $titleDeOk ("expected=[$titleDeUntitled] actual=[$(Get-WindowTitle -Handle $h)]")
    if (-not $titleDeOk) { Stop-E2E }
    Start-Sleep -Milliseconds 250

    # Type a marker, wait for its snapshot, then atomically switch look.json
    # language to fr-FR (same other fields). The live title must switch to
    # French; the document must be preserved and typing must still append.
    $markerLang = 'LangA'
    $sentLang = Send-Text -Handle $h -Text $markerLang
    $starDe = Wait-TitleEquals -Handle $h -Expected $titleDeUntitledMod -TimeoutMs 4000
    $snapLang = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgLook 'recovery') -ExpectedPid $appPid -ExpectedText $markerLang -TimeoutMs 8000
    if (($sentLang -ne $markerLang.Length) -or (-not $starDe) -or ($null -eq $snapLang)) {
        Add-Result 'look_language_live_switch_fr_preserves_document' $false ("stage=seed charsSent=$sentLang/$($markerLang.Length) modifiedTitleMatch=$starDe snapshotExact=$($null -ne $snapLang)")
        Stop-E2E
    }
    Write-Utf8FileAtomic -Path $lookLivePath -Text $lookFrText
    $titleFrOk = Wait-TitleEquals -Handle $h -Expected $titleFrUntitledMod -TimeoutMs 6000
    $afterSwitch = @(Get-RecoverySnapshots -RecoveryDir (Join-Path $cfgLook 'recovery') -ExpectedPid $appPid)
    $documentPreserved = ($afterSwitch.Count -eq 1) -and $afterSwitch[0].Valid -and [string]::Equals($afterSwitch[0].Text, $markerLang, [System.StringComparison]::Ordinal)
    $sentMore = Send-Text -Handle $h -Text 'M'
    $snapLangAppended = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgLook 'recovery') -ExpectedPid $appPid -ExpectedText ($markerLang + 'M') -TimeoutMs 8000
    $check11 = $titleFrOk -and $documentPreserved -and ($sentMore -eq 1) -and ($null -ne $snapLangAppended)
    Add-Result 'look_language_live_switch_fr_preserves_document' $check11 ("frTitleMatch=$titleFrOk documentPreserved=$documentPreserved appendedAfterSwitch=$($null -ne $snapLangAppended) title=[$(Get-WindowTitle -Handle $h)]")
    if (-not $check11) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # 4b: look.json language wins over --lang.
    $p = Start-Rustypad -ConfigDir $cfgLookArg -Arguments @('--lang', 'fr-FR') -LookPath $lookDePath
    $h = $p.MainWindowHandle
    $lookWins = Wait-TitleEquals -Handle $h -Expected $titleDeUntitled -TimeoutMs 8000
    Add-Result 'look_language_overrides_cli_lang' $lookWins ("expected=[$titleDeUntitled] actual=[$(Get-WindowTitle -Handle $h)]")
    if (-not $lookWins) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # 4c: without a look file, --lang fr-FR is used.
    $p = Start-Rustypad -ConfigDir $cfgLang -Arguments @('--lang', 'fr-FR')
    $h = $p.MainWindowHandle
    $cliFr = Wait-TitleEquals -Handle $h -Expected $titleFrUntitled -TimeoutMs 8000
    Add-Result 'cli_lang_fr_without_look' $cliFr ("expected=[$titleFrUntitled] actual=[$(Get-WindowTitle -Handle $h)]")
    if (-not $cliFr) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # 4d: look with text_percent 125 and Consolas plus --lang en. With no
    # overrides the dialog opens in Follow mode with focus on Cancel and the
    # custom size seeded from 15 px * 125% = 18.75 px -> 19.
    $p = Start-Rustypad -ConfigDir $cfgFont -Arguments @('--lang', 'en') -LookPath $lookFontPath
    $h = $p.MainWindowHandle
    $appPid = $p.Id
    $titleOk = Wait-TitleEquals -Handle $h -Expected $titleUntitled -TimeoutMs 8000
    if (-not $titleOk) {
        Add-Result 'editor_font_custom_mode_tab_space_steps_size_and_applies' $false ("stage=startupTitle actual=[$(Get-WindowTitle -Handle $h)]")
        Stop-E2E
    }
    Start-Sleep -Milliseconds 250

    # F10 -> Settings (Right x3), five Downs reach Editor Font, Enter opens it.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkRight, $vkRight, $vkRight, $vkDown, $vkDown, $vkDown, $vkDown, $vkDown, $vkEnter) -DelayMs 120
    Start-Sleep -Milliseconds 800
    # Follow mode: focus starts on Cancel. Right switches to Custom (focus
    # clamps to Cancel, which stays enabled). Tab x4 from Cancel in the custom
    # order [Filter, Font list, Size minus, Size plus, Cancel, Apply] is
    # Apply -> Filter -> Font list -> Size minus. Space steps 19 -> 18.
    Send-KeyDownUp -Handle $h -VirtualKey $vkRight
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkTab, $vkTab, $vkTab, $vkTab) -DelayMs 140
    Send-SpaceKey -Handle $h
    Start-Sleep -Milliseconds 280
    # Tab x3: Size minus -> Size plus -> Cancel -> Apply. Space applies.
    Send-KeySequence -Handle $h -Keys @($vkTab, $vkTab, $vkTab) -DelayMs 140
    Send-SpaceKey -Handle $h
    Start-Sleep -Milliseconds 600
    $fontApplied = [bool](Wait-Until -TimeoutMs 4000 -Condition {
        $s = Get-SettingsObject -ConfigDir $cfgFont
        if ($null -eq $s) { return $false }
        $font = Get-JsonProp $s 'editor_font'
        $size = Get-JsonProp $s 'editor_font_size'
        return ($font -is [string]) -and ($font.Length -gt 0) -and ($null -ne $size) -and ([int]$size -eq 18)
    })
    $fontSettings = Get-SettingsObject -ConfigDir $cfgFont
    $fontName = ''
    $fontSize = $null
    if ($null -ne $fontSettings) {
        $fontNameValue = Get-JsonProp $fontSettings 'editor_font'
        if ($fontNameValue -is [string]) { $fontName = [string]$fontNameValue }
        $fontSize = Get-JsonProp $fontSettings 'editor_font_size'
    }
    # Apply must have closed the dialog and returned focus to the editor.
    $markerFont = 'FontMark'
    $sentFont = Send-Text -Handle $h -Text $markerFont
    $starFont = Wait-TitleEquals -Handle $h -Expected $titleUntitledMod -TimeoutMs 4000
    $snapFont = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgFont 'recovery') -ExpectedPid $appPid -ExpectedText $markerFont -TimeoutMs 8000
    $check14 = $fontApplied -and ($sentFont -eq $markerFont.Length) -and $starFont -and ($null -ne $snapFont)
    Add-Result 'editor_font_custom_mode_tab_space_steps_size_and_applies' $check14 ("fontSettingApplied=$fontApplied fontNameLen=$($fontName.Length) fontIsConsolas=$([string]::Equals($fontName, 'Consolas', [System.StringComparison]::OrdinalIgnoreCase)) fontSize=$fontSize charsSent=$sentFont/$($markerFont.Length) modifiedTitleMatch=$starFont snapshotExact=$($null -ne $snapFont)")
    if (-not $check14) { Stop-E2E }

    # Reopen: saved overrides start the dialog in Custom mode on the font
    # list. Left switches back to Follow (focus clamps to Cancel); Tab ->
    # Apply; Space applies Follow and clears both overrides.
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys @($vkRight, $vkRight, $vkRight, $vkDown, $vkDown, $vkDown, $vkDown, $vkDown, $vkEnter) -DelayMs 120
    Start-Sleep -Milliseconds 800
    Send-KeyDownUp -Handle $h -VirtualKey $vkLeft
    Start-Sleep -Milliseconds 220
    Send-KeyDownUp -Handle $h -VirtualKey $vkTab
    Start-Sleep -Milliseconds 180
    Send-SpaceKey -Handle $h
    Start-Sleep -Milliseconds 600
    $overridesCleared = [bool](Wait-Until -TimeoutMs 4000 -Condition {
        $s = Get-SettingsObject -ConfigDir $cfgFont
        if ($null -eq $s) { return $false }
        $fontProp = $s.PSObject.Properties['editor_font']
        $sizeProp = $s.PSObject.Properties['editor_font_size']
        if ($null -eq $fontProp -or $null -eq $sizeProp) { return $false }
        return ($null -eq $fontProp.Value) -and ($null -eq $sizeProp.Value)
    })
    $sentFollow = Send-Text -Handle $h -Text '2'
    $snapFollow = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgFont 'recovery') -ExpectedPid $appPid -ExpectedText ($markerFont + '2') -TimeoutMs 8000
    $starFollow = [string]::Equals((Get-WindowTitle -Handle $h), $titleUntitledMod, [System.StringComparison]::Ordinal)
    $check15 = $overridesCleared -and ($sentFollow -eq 1) -and ($null -ne $snapFollow) -and $starFollow
    Add-Result 'editor_font_follow_mode_applies_clears_overrides_and_returns_focus' $check15 ("overridesCleared=$overridesCleared charsSent=$sentFollow/1 snapshotExact=$($null -ne $snapFollow) modifiedTitle=$starFollow")
    if (-not $check15) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # ------------------------------- Phase 5: Recovery Snapshots manager
    Write-Host ''
    Write-Host 'Phase 5: Recovery Snapshots manager keyboard (restore, delete confirm, close)'

    $p = Start-Rustypad -ConfigDir $cfgMgr -Arguments @('--lang', 'en')
    $h = $p.MainWindowHandle
    $appPid = $p.Id
    $titleOk = Wait-TitleEquals -Handle $h -Expected $titleUntitled -TimeoutMs 8000
    Add-Result 'manager_phase_startup_untitled_en' $titleOk ("pid=$appPid expected=[$titleUntitled] actual=[$(Get-WindowTitle -Handle $h)]")
    if (-not $titleOk) { Stop-E2E }
    Start-Sleep -Milliseconds 350

    $mgrRecovery = Join-Path $cfgMgr 'recovery'
    $deadPid1 = Get-DeadPid -Exclude @($script:TrackedPids)
    $deadPid2 = Get-DeadPid -Exclude (@($script:TrackedPids) + @($deadPid1))
    $snap1Text = 'MgrSnapOne'
    $snap2Text = 'MgrSnapTwo'
    # Seeded after launch so no startup recovery offer dialog appears.
    $snap1Path = Write-RecoveryFixture -Dir $mgrRecovery -OwnerPid $deadPid1 -Stamp ([uint64]1798500000000001) -SavedAtMs ([uint64]1798500000100) -Text $snap1Text

    # F10 -> File. A fresh config has no recent files, so the actionable
    # order is New (0), Open (1), Save (2), Save As (3), Save with Encoding
    # (4), Save as UTF-8 (5), Reopen with Encoding (6), Recovery Snapshots
    # (7), Exit (8). Seven Downs reach Recovery Snapshots; Enter opens the
    # manager.
    $fileManagerKeys = @()
    for ($i = 0; $i -lt 7; $i++) { $fileManagerKeys += $vkDown }
    $fileManagerKeys += $vkEnter
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys $fileManagerKeys -DelayMs 120
    Start-Sleep -Milliseconds 450
    # One dead row is selected and the row list has focus. Tab -> Restore;
    # Enter activates Restore: the snapshot is restored into the pristine
    # tab, handed off to a new snapshot for this process and the source is
    # removed.
    Send-KeyDownUp -Handle $h -VirtualKey $vkTab
    Start-Sleep -Milliseconds 180
    Send-KeyDownUp -Handle $h -VirtualKey $vkEnter
    $restoreOk = [bool](Wait-Until -TimeoutMs 6000 -Condition {
        $title = Get-WindowTitle -Handle $h
        if (-not [string]::Equals($title, $titleUntitledMod, [System.StringComparison]::Ordinal)) { return $false }
        if (Test-Path -LiteralPath $snap1Path) { return $false }
        $all = @(Get-RecoverySnapshots -RecoveryDir $mgrRecovery -ExpectedPid $appPid)
        if ($all.Count -ne 1) { return $false }
        if (-not $all[0].Valid) { return $false }
        if (-not [string]::Equals($all[0].Text, $snap1Text, [System.StringComparison]::Ordinal)) { return $false }
        if (@(Get-ChildItem -LiteralPath $mgrRecovery -Filter 'recovery-*.json.tmp' -File -ErrorAction SilentlyContinue).Count -ne 0) { return $false }
        return $true
    })
    Start-Sleep -Milliseconds 150
    $ownAfterRestore = @(Get-RecoverySnapshots -RecoveryDir $mgrRecovery -ExpectedPid $appPid)
    $ownExact = ($ownAfterRestore.Count -eq 1) -and $ownAfterRestore[0].Valid -and [string]::Equals($ownAfterRestore[0].Text, $snap1Text, [System.StringComparison]::Ordinal)
    $snap1Removed = -not (Test-Path -LiteralPath $snap1Path)
    $tmpCountRestore = @(Get-ChildItem -LiteralPath $mgrRecovery -Filter 'recovery-*.json.tmp' -File -ErrorAction SilentlyContinue).Count
    $check17 = $restoreOk -and $ownExact -and $snap1Removed -and ($tmpCountRestore -eq 0)
    Add-Result 'manager_tab_restore_restores_snapshot_and_hands_off' $check17 ("restoreCompleted=$restoreOk sourceRemoved=$snap1Removed ownSnapshotExact=$ownExact ownSnapshots=$($ownAfterRestore.Count) tmpFiles=$tmpCountRestore title=[$(Get-WindowTitle -Handle $h)]")
    if (-not $check17) { Stop-E2E }

    # Seed a second dead-owner snapshot while the first restored document owns
    # its own (live-process) snapshot, which the manager excludes.
    $snap2Path = Write-RecoveryFixture -Dir $mgrRecovery -OwnerPid $deadPid2 -Stamp ([uint64]1798500000000002) -SavedAtMs ([uint64]1798500000200) -Text $snap2Text
    $snap2Hash = Get-Sha256Hex $snap2Path
    Send-KeyDownUp -Handle $h -VirtualKey $vkF10
    Start-Sleep -Milliseconds 220
    Send-KeySequence -Handle $h -Keys $fileManagerKeys -DelayMs 120
    Start-Sleep -Milliseconds 450
    # Row list focused with the dead row selected: Delete opens the delete
    # confirmation dialog (Delete, like Escape/Enter, does nothing on the
    # other manager controls).
    Send-KeyDownUp -Handle $h -VirtualKey $vkDelete
    Start-Sleep -Milliseconds 350
    # Escape cancels the confirmation and returns to the manager; the
    # snapshot file is unchanged.
    Send-KeyDownUp -Handle $h -VirtualKey $vkEscape
    Start-Sleep -Milliseconds 400
    $snap2Still = Test-Path -LiteralPath $snap2Path -PathType Leaf
    $snap2Same = $false
    if ($snap2Still) {
        $snap2Same = [string]::Equals((Get-Sha256Hex $snap2Path), $snap2Hash, [System.StringComparison]::OrdinalIgnoreCase)
    }
    $check18 = $snap2Still -and $snap2Same
    Add-Result 'manager_delete_confirm_escape_keeps_snapshot' $check18 ("snapshotStillExists=$snap2Still snapshotUnchanged=$snap2Same")
    if (-not $check18) { Stop-E2E }

    # Delete opens the confirmation again; Alt+D is the dialog's keyboard
    # confirmation for the danger action. The chord needs a foreground window
    # (keybd_event), so the window is activated first and the foreground is
    # re-checked right before the chord (the desktop user can switch away at
    # any moment); modifiers must be released or GPUI would see Shift+Alt+D.
    # One retry is allowed for a race with the dialog opening.
    Send-KeyDownUp -Handle $h -VirtualKey $vkDelete
    Start-Sleep -Milliseconds 350
    $snap2Removed = $false
    $altDActivated = $false
    $altDAttempts = 0
    for ($attempt = 1; $attempt -le 2 -and -not $snap2Removed; $attempt++) {
        $altDAttempts = $attempt
        $altDActivated = [RustypadUiNative]::Activate($h)
        if ($altDActivated) {
            Wait-ModifiersClear
            if ([RustypadUiNative]::GetForegroundWindow() -ne $h) {
                $altDActivated = [RustypadUiNative]::Activate($h)
            }
        }
        if ($altDActivated -and ([RustypadUiNative]::GetForegroundWindow() -eq $h)) {
            [RustypadUiNative]::AltD()
            $snap2Removed = [bool](Wait-Until -TimeoutMs 1500 -Condition { return (-not (Test-Path -LiteralPath $snap2Path)) })
        }
        if (-not $snap2Removed) { Start-Sleep -Milliseconds 400 }
    }
    Start-Sleep -Milliseconds 350
    $snap2Gone = -not (Test-Path -LiteralPath $snap2Path)
    $ownAfterDelete = @(Get-RecoverySnapshots -RecoveryDir $mgrRecovery -ExpectedPid $appPid)
    $ownKept = ($ownAfterDelete.Count -eq 1) -and $ownAfterDelete[0].Valid -and [string]::Equals($ownAfterDelete[0].Text, $snap1Text, [System.StringComparison]::Ordinal)
    $check19 = $snap2Gone -and $ownKept
    Add-Result 'manager_delete_confirm_alt_d_removes_snapshot' $check19 ("activated=$altDActivated attempts=$altDAttempts snapshotRemoved=$snap2Gone ownSnapshotKept=$ownKept")
    if (-not $check19) { Stop-E2E }

    # Deleting the last dead row clears the Restore/Delete focus: the manager
    # is empty and the Tab cycle is Refresh -> Close. Tab x2 -> Close; Space
    # activates Close on key-up and returns focus to the restored document.
    # set_value resets a multi-line selection to 0..0, so the restored caret
    # sits at the start and typing one character prepends it.
    Send-KeySequence -Handle $h -Keys @($vkTab, $vkTab) -DelayMs 160
    Send-SpaceKey -Handle $h
    Start-Sleep -Milliseconds 450
    $sentZ = Send-Text -Handle $h -Text 'Z'
    $snapZ = Wait-SingleSnapshotExact -RecoveryDir $mgrRecovery -ExpectedPid $appPid -ExpectedText ('Z' + $snap1Text) -TimeoutMs 8000
    $starZ = [string]::Equals((Get-WindowTitle -Handle $h), $titleUntitledMod, [System.StringComparison]::Ordinal)
    $check20 = ($sentZ -eq 1) -and ($null -ne $snapZ) -and $starZ
    Add-Result 'manager_tab_to_close_via_space_returns_editor_focus' $check20 ("charsSent=$sentZ/1 snapshotExact=$($null -ne $snapZ) modifiedTitle=$starZ title=[$(Get-WindowTitle -Handle $h)]")
    if (-not $check20) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null

    # ------------------------------- Phase 6: session notice + Escape
    Write-Host ''
    Write-Host 'Phase 6: session restore notice strip, Escape dismissal and typing'

    # Seed a dead-owner session whose only path tab is missing. Startup
    # restore consumes the session, keeps the untitled tab and shows the
    # localized "not reopened (not found)" notice strip.
    $deadPidNotice = Get-DeadPid -Exclude (@($script:TrackedPids) + @($deadPid1) + @($deadPid2))
    $missingPath = Join-Path $fixtureDir 'missing-session.txt'
    $seedSessionPath = Write-SessionFixture -Dir (Join-Path $cfgNotice 'session') -OwnerPid $deadPidNotice -Stamp ([uint64]1798500000000003) -SavedAtMs ([uint64]1798500000000300) -TabPath $missingPath
    $p = Start-Rustypad -ConfigDir $cfgNotice -Arguments @('--lang', 'en')
    $h = $p.MainWindowHandle
    $appPid = $p.Id
    $titleOk = Wait-TitleEquals -Handle $h -Expected $titleUntitled -TimeoutMs 8000
    Add-Result 'session_notice_phase_startup_untitled_en' $titleOk ("pid=$appPid expected=[$titleUntitled] actual=[$(Get-WindowTitle -Handle $h)]")
    if (-not $titleOk) { Stop-E2E }
    Start-Sleep -Milliseconds 500

    # English SessionMissingNotice text + the missing file name.
    $noticeText = 'Not reopened (not found): missing-session.txt'
    $uiaBefore = Get-UiaNameProbe -Handle $h -Text $noticeText -ExpectedPresent $true -TimeoutMs 4000
    $markerNoticeFirst = 'N'
    $markerNoticeBoth = 'NM'
    $sentN = Send-Text -Handle $h -Text $markerNoticeFirst
    $starN = Wait-TitleEquals -Handle $h -Expected $titleUntitledMod -TimeoutMs 4000
    $snapN = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgNotice 'recovery') -ExpectedPid $appPid -ExpectedText $markerNoticeFirst -TimeoutMs 8000
    # Root Escape precedence: no dialog, menu or find panel is open, so Escape
    # dismisses the notice; focus stays in the editor and typing appends.
    Send-KeyDownUp -Handle $h -VirtualKey $vkEscape
    Start-Sleep -Milliseconds 450
    $uiaAfter = Get-UiaNameProbe -Handle $h -Text $noticeText -ExpectedPresent $false -TimeoutMs 3000
    $sentM = Send-Text -Handle $h -Text 'M'
    $snapNM = Wait-SingleSnapshotExact -RecoveryDir (Join-Path $cfgNotice 'recovery') -ExpectedPid $appPid -ExpectedText $markerNoticeBoth -TimeoutMs 8000
    $starFinal = [string]::Equals((Get-WindowTitle -Handle $h), $titleUntitledMod, [System.StringComparison]::Ordinal)
    $seedConsumed = -not (Test-Path -LiteralPath $seedSessionPath)
    $behaviorOk = ($sentN -eq 1) -and $starN -and ($null -ne $snapN) -and ($sentM -eq 1) -and ($null -ne $snapNM) -and $starFinal -and $seedConsumed
    Add-Result 'session_notice_missing_restore_typing_and_escape_focus' $behaviorOk ("seedConsumed=$seedConsumed charsBefore=$sentN/1 snapshotN=$($null -ne $snapN) charsAfter=$sentM/1 snapshotNM=$($null -ne $snapNM) modifiedTitle=$starFinal uiaPresentBefore=$(Format-TriState $uiaBefore) uiaAbsentAfter=$(Format-TriState $uiaAfter)")
    if (-not $behaviorOk) { Stop-E2E }
    $uiaOk = ($uiaBefore -eq $true) -and ($uiaAfter -eq $true)
    Add-Result 'session_notice_uia_visible_then_dismissed' $uiaOk ("uiaPresentBefore=$(Format-TriState $uiaBefore) uiaAbsentAfter=$(Format-TriState $uiaAfter) stripVerified=$uiaOk")
    if (-not $uiaOk) { Stop-E2E }
    Stop-Rustypad -Process $p
    $p = $null
} catch {
    if ($_.Exception.Message -ne $script:StopToken) {
        Add-Result 'unexpected_error' $false $_.Exception.Message
    }
} finally {
    Stop-Rustypad -Process $p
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
    Write-Host 'E2E_UI_OK' -ForegroundColor Green
    Wait-IfNeeded
    exit 0
}
Wait-IfNeeded
exit 1
