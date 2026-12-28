# Owner-guided, semi-automated lifecycle check for the rustypad add-on:
# install, Open with unsaved text, Remove (while rustypad runs with unsaved
# text), standalone recovery dialog/Restore, and a LOCAL Update simulation
# (0.1.0 -> 0.1.1 using a byte-identical copy of the local package).
#
# Everything happens inside an isolated copy of RustyFiles under
# dist\test-addon with its own RustyFiles config and its own rustypad config
# (RUSTYFILES_CONFIG_DIR, RUSTYFILES_ADDONS_MANIFEST,
# RUSTYFILES_MULTI_INSTANCE=1, RUSTYPAD_CONFIG_DIR). The main RustyFiles
# installation/settings and the real rustypad settings are never touched.
#
# Run through test-addon-lifecycle.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-addon-lifecycle.ps1
# Options: -SkipPackage (reuse dist\rustypad-<version>-x64.zip),
# -SkipRecoveryCheck (skip the standalone Restore dialog check),
# -TimeoutSeconds N (wait limit per step, default 120),
# -RustyFilesExe <path>.
# RUSTYPAD_NO_PAUSE=1 only skips the final "press Enter" pause; the script
# still waits for your clicks in the isolated RustyFiles window.
#
# This is a LOCAL simulation of Remove and Update. It does not replace the
# public HTTPS verification after a real GitHub Actions release.

param(
    [string]$RustyFilesExe = '',
    [switch]$SkipPackage,
    [switch]$SkipRecoveryCheck,
    [int]$TimeoutSeconds = 120,
    [int]$PollMilliseconds = 500
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

if ($TimeoutSeconds -lt 5) {
    Fail 'Параметр -TimeoutSeconds должен быть не меньше 5 секунд.'
}
if ($PollMilliseconds -lt 100) { $PollMilliseconds = 100 }

$script:Results = New-Object System.Collections.ArrayList
$script:StopMessage = '__RUSTYPAD_LIFECYCLE_STOP__'

function Stop-Scenario {
    throw [System.Exception]::new($script:StopMessage)
}

function Add-CheckResult {
    param([string]$Phase, [string]$Name, [string]$Status, [string]$Detail)
    $entry = [pscustomobject]@{
        phase  = $Phase
        name   = $Name
        status = $Status
        detail = $Detail
    }
    [void]$script:Results.Add($entry)
    if ($Status -eq 'PASS') {
        Write-Host "  [PASS] $Name — $Detail" -ForegroundColor Green
    } elseif ($Status -eq 'FAIL') {
        Write-Host "  [FAIL] $Name — $Detail" -ForegroundColor Red
    } else {
        Write-Host "  [ИНФО] $Name — $Detail" -ForegroundColor Yellow
    }
}

# Property lookup that is safe under Set-StrictMode for parsed JSON objects.
function Get-JsonProperty {
    param($Object, [string]$Name)
    if ($null -eq $Object) { return $null }
    $property = $Object.PSObject.Properties[$Name]
    if ($null -eq $property) { return $null }
    return $property.Value
}

# Only processes whose executable lies strictly inside Path are returned.
function Get-ProcessesUnder {
    param([string]$Path)
    $full = [System.IO.Path]::GetFullPath($Path).TrimEnd('\')
    $prefix = $full + '\'
    $matched = New-Object System.Collections.ArrayList
    foreach ($process in @(Get-Process -ErrorAction SilentlyContinue)) {
        $processPath = $null
        try { $processPath = $process.Path } catch { $processPath = $null }
        if (-not $processPath) { continue }
        if ($processPath.StartsWith($prefix, [System.StringComparison]::OrdinalIgnoreCase)) {
            [void]$matched.Add($process)
        }
    }
    return $matched
}

function Stop-ProcessesUnder {
    param([string]$Path)
    $processes = @(Get-ProcessesUnder -Path $Path)
    foreach ($process in $processes) {
        try { Stop-Process -Id $process.Id -Force -ErrorAction Stop } catch { }
    }
    return $processes.Count
}

# Polls Condition until it returns a truthy value or TimeoutSeconds pass.
# Prints a short reminder every 20 seconds while still waiting.
function Wait-ForCondition {
    param(
        [string]$Description,
        [scriptblock]$Condition,
        [int]$TimeoutSeconds = 120
    )
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    $nextNotice = (Get-Date).AddSeconds(20)
    while ($true) {
        $value = $null
        try { $value = & $Condition } catch { $value = $null }
        if ($value) { return $value }
        $now = Get-Date
        if ($now -ge $deadline) { return $null }
        if ($now -ge $nextNotice) {
            $remaining = [int][Math]::Max(0, ($deadline - $now).TotalSeconds)
            Write-Host "  ... всё ещё ждём: $Description (осталось ~$remaining с)" -ForegroundColor DarkYellow
            $nextNotice = $now.AddSeconds(20)
        }
        Start-Sleep -Milliseconds $PollMilliseconds
    }
}

function Read-InstalledInfo {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { return $null }
    try {
        $info = Get-Content -Raw -LiteralPath $Path | ConvertFrom-Json
    } catch {
        return $null
    }
    if ($null -eq $info) { return $null }
    $installedVersion = Get-JsonProperty $info 'version'
    $installedExe = Get-JsonProperty $info 'exe'
    if ($null -eq $installedVersion -or $null -eq $installedExe) { return $null }
    return [pscustomobject]@{
        Version = [string]$installedVersion
        Exe     = [string]$installedExe
    }
}

# Recovery snapshots in Dir: canonical recovery-<pid>-<stamp>.json files whose
# JSON record has layout version 1 and the same pid and stamp as the file name
# (text may be empty here; Test-RecoverySnapshot requires non-empty text).
# Throws nothing; unreadable or mismatched files are skipped.
function Get-RecoverySnapshots {
    param([string]$Dir)
    $snapshots = New-Object System.Collections.ArrayList
    if (-not (Test-Path -LiteralPath $Dir -PathType Container)) { return $snapshots }
    foreach ($file in @(Get-ChildItem -LiteralPath $Dir -Filter 'recovery-*.json' -File -ErrorAction SilentlyContinue)) {
        if ($file.Name -notmatch '^recovery-(\d+)-(\d+)\.json$') { continue }
        $filePid = [int64]$Matches[1]
        $fileStamp = [int64]$Matches[2]
        $snapshot = $null
        try {
            $record = Get-Content -Raw -LiteralPath $file.FullName | ConvertFrom-Json
            if ($null -ne $record) {
                $sha = Get-Sha256Hex $file.FullName
                $length = [int64](Get-Item -LiteralPath $file.FullName).Length
                $recordVersion = Get-JsonProperty $record 'version'
                $recordPid = Get-JsonProperty $record 'pid'
                $recordStamp = Get-JsonProperty $record 'stamp'
                $recordText = Get-JsonProperty $record 'text'
                if ($null -ne $recordVersion -and [int64]$recordVersion -eq 1) {
                    if ($null -ne $recordPid -and [int64]$recordPid -eq $filePid) {
                        if ($null -ne $recordStamp -and [int64]$recordStamp -eq $fileStamp) {
                            if ($recordText -is [string]) {
                                $snapshot = [pscustomobject]@{
                                    File    = $file.FullName
                                    Name    = $file.Name
                                    FilePid = $filePid
                                    Length  = $length
                                    Sha256  = $sha
                                    Record  = $record
                                }
                            }
                        }
                    }
                }
            }
        } catch {
            $snapshot = $null
        }
        if ($null -ne $snapshot) { [void]$snapshots.Add($snapshot) }
    }
    return $snapshots
}

# Returns $null when Snapshot is a valid non-empty snapshot of ExpectedPid,
# otherwise a short problem description. Never returns or prints the text.
function Test-RecoverySnapshot {
    param($Snapshot, [int64]$ExpectedPid)
    $snapshotFilePid = Get-JsonProperty $Snapshot 'FilePid'
    if ($null -eq $snapshotFilePid -or [int64]$snapshotFilePid -ne $ExpectedPid) {
        return "pid файла снимка не совпадает с процессом $ExpectedPid"
    }
    $record = Get-JsonProperty $Snapshot 'Record'
    if ($null -eq $record) { return 'файл не читается как JSON' }
    $recordVersion = Get-JsonProperty $record 'version'
    $recordPid = Get-JsonProperty $record 'pid'
    $recordText = Get-JsonProperty $record 'text'
    if ($null -eq $recordVersion -or [int64]$recordVersion -ne 1) { return "неизвестная версия записи '$recordVersion'" }
    if ($null -eq $recordPid -or [int64]$recordPid -ne $ExpectedPid) {
        return "pid записи не совпадает с процессом $ExpectedPid"
    }
    if ($recordText -isnot [string] -or [string]::IsNullOrEmpty($recordText)) { return 'поле text пустое' }
    return $null
}

# Waits until the valid snapshot for ExpectedPid has not changed for about
# 1.8 seconds (so trailing debounce writes have settled), then returns it.
function Wait-SnapshotStable {
    param([string]$Dir, [int64]$ExpectedPid, [int]$TimeoutSeconds = 20)
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    $lastSha = $null
    $stableSince = $null
    $current = $null
    while ($true) {
        $current = $null
        foreach ($snapshot in @(Get-RecoverySnapshots -Dir $Dir)) {
            if ($snapshot.FilePid -ne $ExpectedPid) { continue }
            if ($null -eq (Test-RecoverySnapshot -Snapshot $snapshot -ExpectedPid $ExpectedPid)) {
                $current = $snapshot
                break
            }
        }
        if ($null -ne $current) {
            if ($current.Sha256 -eq $lastSha) {
                if ($null -ne $stableSince -and ((Get-Date) - $stableSince).TotalMilliseconds -ge 1800) {
                    return $current
                }
            } else {
                $lastSha = $current.Sha256
                $stableSince = Get-Date
            }
        }
        if ((Get-Date) -ge $deadline) { return $current }
        Start-Sleep -Milliseconds 300
    }
}

function Write-TestManifest {
    param(
        [string]$Path,
        [string]$EntryVersion,
        [string]$ArchivePath,
        [string]$ArchiveHash,
        [int64]$ArchiveSize,
        [string]$Label
    )
    $manifest = [ordered]@{
        addons = @(
            [ordered]@{
                id           = 'rustypad'
                name         = 'rustypad (local test)'
                version      = $EntryVersion
                license      = 'MIT'
                by           = 'community'
                author       = 'local-test'
                experimental = $true
                source       = 'local-test-only'
                files        = [ordered]@{
                    x64 = [ordered]@{
                        url    = $ArchivePath
                        sha256 = $ArchiveHash
                        size   = $ArchiveSize
                    }
                }
                summary      = 'Local isolated test entry for rustypad.'
                description  = "This manifest exists only inside dist\test-addon for the local lifecycle simulation ($Label). It is not the catalog entry."
                usage        = 'Open Settings > Add-ons, install rustypad, then press Open.'
            }
        )
    }
    # The simulated version label says nothing about a reused ZIP's capabilities.
    if (-not $SkipPackage) { $manifest.addons[0]['uninstall'] = '--uninstall' }
    $json = $manifest | ConvertTo-Json -Depth 8
    [System.IO.File]::WriteAllText($Path, $json + "`n", (New-Object System.Text.UTF8Encoding($false)))
}

function Export-ExeFromZip {
    param([string]$ArchivePath, [string]$Destination)
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [System.IO.Compression.ZipFile]::OpenRead($ArchivePath)
    try {
        $entry = $archive.Entries | Where-Object { $_.FullName.Replace('\', '/') -eq 'rustypad.exe' } | Select-Object -First 1
        if (-not $entry) { throw "В архиве нет rustypad.exe в корне: $ArchivePath" }
        [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $Destination, $true)
    } finally {
        $archive.Dispose()
    }
}

function Get-SettingsState {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        return [pscustomobject]@{
            Exists = $false
            Valid  = $true
            Sha256 = ''
            Detail = 'файла settings.json нет (настройки по умолчанию) — это нормально'
        }
    }
    $valid = $false
    $sha = $null
    try {
        $parsed = Get-Content -Raw -LiteralPath $Path | ConvertFrom-Json
        if ($null -ne $parsed) { $valid = $true }
        $sha = Get-Sha256Hex $Path
    } catch {
        $valid = $false
    }
    $detail = 'settings.json повреждён'
    if ($valid) { $detail = 'settings.json на месте и читается как JSON' }
    return [pscustomobject]@{
        Exists = $true
        Valid  = $valid
        Sha256 = [string]$sha
        Detail = $detail
    }
}

# Checks that rustypad settings/recovery live outside the versioned add-on
# folder and that the add-on folder contains no settings.json or recovery dir.
function Test-UserDataOutsideAddon {
    param(
        [string]$AddonDirectory,
        [string]$ConfigDirectory,
        [string]$RecoveryDirectory,
        [string]$SettingsPath
    )
    $problems = New-Object System.Collections.ArrayList
    $addonFull = [System.IO.Path]::GetFullPath($AddonDirectory).TrimEnd('\')
    $addonPrefix = $addonFull + '\'
    foreach ($path in @($ConfigDirectory, $RecoveryDirectory, $SettingsPath)) {
        $full = [System.IO.Path]::GetFullPath($path)
        if ($full.Equals($addonFull, [System.StringComparison]::OrdinalIgnoreCase) -or $full.StartsWith($addonPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
            [void]$problems.Add("путь $full находится внутри папки аддона")
        }
    }
    if (Test-Path -LiteralPath $AddonDirectory -PathType Container) {
        $forbidden = @(Get-ChildItem -LiteralPath $AddonDirectory -Recurse -Force -ErrorAction SilentlyContinue | Where-Object {
            ($_.PSIsContainer -and $_.Name -eq 'recovery') -or ((-not $_.PSIsContainer) -and $_.Name -eq 'settings.json')
        })
        foreach ($item in $forbidden) {
            [void]$problems.Add("в папке аддона найден файл или папка данных: $($item.FullName)")
        }
    }
    return $problems
}

Write-Title 'rustypad: жизненный цикл в изолированном RustyFiles (Remove и Update)'
Write-Info 'Это локальная симуляция в dist\test-addon. Основные RustyFiles и настройки rustypad не затрагиваются.'
Write-Info "Сценарий проверит установку, Open с несохранённым текстом, Remove, восстановление текста и локальное обновление; таймаут шага: $TimeoutSeconds с."

# ---------------------------------------------------------------- preparation
$cargoToml = Get-Content -Raw -LiteralPath (Join-Path $ProjectRoot 'Cargo.toml')
if ($cargoToml -notmatch '(?m)^name\s*=\s*"rustypad"') {
    Fail 'В Cargo.toml имя пакета должно быть rustypad.'
}
if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    Fail 'Не удалось определить версию из Cargo.toml.'
}
$version = $Matches[1]
if ($version -notmatch '^(\d+)\.(\d+)\.(\d+)$') {
    Fail "Версия '$version' в Cargo.toml не подходит для симуляции обновления (нужна вида X.Y.Z)."
}
$nextVersion = "{0}.{1}.{2}" -f $Matches[1], $Matches[2], ([int]$Matches[3] + 1)

$zipName = "rustypad-$version-x64.zip"
$zipPath = Join-Path $ProjectRoot "dist\$zipName"
if (-not $SkipPackage) {
    Write-Step 'Сборка локального пакета (package.ps1)'
    $env:RUSTYPAD_NO_PAUSE = '1'
    & "$PSScriptRoot\package.ps1"
    $packageCode = $LASTEXITCODE
    Remove-Item Env:\RUSTYPAD_NO_PAUSE -ErrorAction SilentlyContinue
    if ($packageCode -ne 0) {
        Fail 'Не удалось собрать локальный пакет. Запустите package.bat и посмотрите сообщения.'
    }
}
if (-not (Test-Path -LiteralPath $zipPath -PathType Leaf)) {
    Fail "Нет пакета $zipPath. Запустите test-addon-lifecycle.bat без -SkipPackage."
}
$hash = Get-Sha256Hex $zipPath
$size = [int64](Get-Item -LiteralPath $zipPath).Length
$updateZipName = "rustypad-$nextVersion-x64.zip"

# Find a RustyFiles executable to copy (same lookup as test-addon.ps1).
if (-not $RustyFilesExe) {
    if ($env:RUSTYFILES_EXE) {
        $RustyFilesExe = $env:RUSTYFILES_EXE
    } else {
        $candidates = @(
            (Join-Path $env:LOCALAPPDATA 'rustyfiles\current\rustyfiles.exe'),
            (Join-Path $ProjectRoot '..\rustyfiles\rustyfiles\target\release\rustyfiles.exe'),
            (Join-Path $ProjectRoot '..\rustyfiles\rustyfiles\target\debug\rustyfiles.exe')
        )
        foreach ($candidate in $candidates) {
            if ($candidate -and (Test-Path -LiteralPath $candidate)) {
                $RustyFilesExe = (Resolve-Path -LiteralPath $candidate).Path
                break
            }
        }
    }
}
if (-not $RustyFilesExe -or -not (Test-Path -LiteralPath $RustyFilesExe)) {
    Fail @'
Не найден rustyfiles.exe для тестовой копии.
Установите RustyFiles или укажите путь вручную:
  scripts\test-addon-lifecycle.ps1 -RustyFilesExe "C:\путь\к\rustyfiles.exe"
или задайте переменную окружения RUSTYFILES_EXE.
'@
}
$RustyFilesExe = (Resolve-Path -LiteralPath $RustyFilesExe).Path

$testRoot = Join-Path $ProjectRoot 'dist\test-addon'
if (Test-Path -LiteralPath $testRoot) {
    Write-Step 'Остановка процессов предыдущего изолированного стенда'
    [void](Stop-ProcessesUnder -Path $testRoot)
    Start-Sleep -Milliseconds 600
    Remove-Item -LiteralPath $testRoot -Recurse -Force
}
$configDir = Join-Path $testRoot 'rustyfiles-config'
$rustypadConfigDir = Join-Path $testRoot 'rustypad-config'
$copyDir = Join-Path $testRoot 'rustyfiles-copy'
$lifecycleDir = Join-Path $testRoot 'lifecycle'
$standaloneDir = Join-Path $lifecycleDir 'standalone'
$addonsDir = Join-Path $configDir 'addons'
$addonDir = Join-Path $addonsDir 'rustypad'
$installedFile = Join-Path $addonDir 'installed.json'
$lookFile = Join-Path $addonsDir 'look.json'
$recoveryDir = Join-Path $rustypadConfigDir 'recovery'
$settingsFile = Join-Path $rustypadConfigDir 'settings.json'
$manifestPath = Join-Path $testRoot 'addons.json'
$updateZip = Join-Path $lifecycleDir $updateZipName
$standaloneExe = Join-Path $standaloneDir 'rustypad.exe'
$reportPath = Join-Path $testRoot 'lifecycle-report.json'
$testExe = Join-Path $copyDir 'rustyfiles.exe'

New-Item -ItemType Directory -Path $configDir -Force | Out-Null
New-Item -ItemType Directory -Path $rustypadConfigDir -Force | Out-Null
New-Item -ItemType Directory -Path $copyDir -Force | Out-Null
New-Item -ItemType Directory -Path $lifecycleDir -Force | Out-Null
New-Item -ItemType Directory -Path $standaloneDir -Force | Out-Null

# Copy RustyFiles so the main installation is untouched.
$sourceDir = Split-Path -Parent $RustyFilesExe
if ((Split-Path -Leaf $sourceDir) -eq 'current' -and (Test-Path -LiteralPath (Join-Path $sourceDir 'rustyfiles-shellguard.exe'))) {
    Write-Step 'Копирование установленной версии RustyFiles в отдельную тестовую папку'
    Copy-Item -Path (Join-Path $sourceDir '*') -Destination $copyDir -Recurse -Force
} else {
    Write-Step 'Копирование rustyfiles.exe в отдельную тестовую папку'
    Copy-Item -LiteralPath $RustyFilesExe -Destination $testExe
}
if (-not (Test-Path -LiteralPath $testExe)) {
    Fail "Не удалось подготовить тестовую копию RustyFiles: нет $testExe"
}

# Local update simulation archive: byte-identical copy of the local package
# under the next patch version name. Only a stand artifact, never a release.
Copy-Item -LiteralPath $zipPath -Destination $updateZip -Force
$updateHash = Get-Sha256Hex $updateZip
$updateSize = [int64](Get-Item -LiteralPath $updateZip).Length
if ($updateHash -ne $hash -or $updateSize -ne $size) {
    Fail 'Копия архива для симуляции обновления не совпадает с локальным пакетом.'
}

try {
    Export-ExeFromZip -ArchivePath $zipPath -Destination $standaloneExe
} catch {
    Fail "Не удалось извлечь rustypad.exe из локального архива: $($_.Exception.Message)"
}
if (-not (Test-Path -LiteralPath $standaloneExe -PathType Leaf)) { Fail 'В архиве нет rustypad.exe.' }
$localExeHash = Get-Sha256Hex $standaloneExe
$localExeSize = [int64](Get-Item -LiteralPath $standaloneExe).Length

Write-TestManifest -Path $manifestPath -EntryVersion $version -ArchivePath $zipPath -ArchiveHash $hash -ArchiveSize $size -Label "initial $version entry"

Add-CheckResult 'Подготовка' 'Локальный пакет' 'PASS' "$zipName, $size байт, SHA-256 $hash (локальная сборка, origin: local-build)"
Add-CheckResult 'Подготовка' 'Копия архива для симуляции обновления' 'PASS' "$updateZipName — побайтовая копия локального пакета (локальная симуляция, не настоящий релиз $nextVersion)"
Add-CheckResult 'Подготовка' 'rustypad.exe извлечён из локального архива' 'PASS' "$standaloneExe, SHA-256 $localExeHash (только для standalone-проверки восстановления)"

$env:RUSTYFILES_CONFIG_DIR = $configDir
$env:RUSTYFILES_ADDONS_MANIFEST = $manifestPath
$env:RUSTYFILES_MULTI_INSTANCE = '1'
$env:RUSTYPAD_CONFIG_DIR = $rustypadConfigDir
Remove-Item Env:\RUSTYFILES_LOOK -ErrorAction SilentlyContinue

$exeForVersion = Join-Path $addonDir "$version\rustypad.exe"
$exeForNextVersion = Join-Path $addonDir "$nextVersion\rustypad.exe"
$oldVersionDir = Join-Path $addonDir $version
$keptSnapshotName = $null
$unexpectedFailure = $false

try {
    # ------------------------------------------------------ Phase 1: install
    Write-Title 'Этап 1. Установка, запуск и несохранённый текст'
    Write-Host "Изолированный стенд: $testRoot"
    Write-Host "  RustyFiles (копия):   $testExe"
    Write-Host "  Настройки RustyFiles: $configDir"
    Write-Host "  Настройки rustypad:   $rustypadConfigDir"
    Write-Host "  Тестовый список:      $manifestPath"
    Write-Host 'Сейчас откроется тестовая копия RustyFiles. Основной RustyFiles не затрагивается.' -ForegroundColor Yellow
    Start-Process -FilePath $testExe -WorkingDirectory $copyDir | Out-Null

    $phase = 'Этап 1: установка и запуск'
    $started = Wait-ForCondition -Description 'запуск тестовой копии RustyFiles' -TimeoutSeconds $TimeoutSeconds -Condition {
        @(Get-ProcessesUnder -Path $copyDir).Count -gt 0
    }
    if (-not $started) {
        Add-CheckResult $phase 'Тестовая копия RustyFiles запущена' 'FAIL' "процесс из $copyDir не появился за $TimeoutSeconds с"
        Stop-Scenario
    }
    Add-CheckResult $phase 'Тестовая копия RustyFiles запущена' 'PASS' "процесс из $copyDir (основной RustyFiles не используется)"

    Write-Host ''
    Write-Host 'Что сделать в тестовом RustyFiles:' -ForegroundColor Cyan
    Write-Host '  1. Откройте Настройки → Аддоны (Settings → Add-ons).'
    Write-Host '  2. У карточки «rustypad (local test)» нажмите «Установить» (Install).'
    Write-Host "Скрипт ждёт установки версии $version (до $TimeoutSeconds с)..."

    $installed = Wait-ForCondition -Description "установка rustypad $version из локального тестового списка" -TimeoutSeconds $TimeoutSeconds -Condition {
        $info = Read-InstalledInfo -Path $installedFile
        if ($null -eq $info) { return $null }
        if ($info.Version -ne $version -or $info.Exe -ne 'rustypad.exe') { return $null }
        if (-not (Test-Path -LiteralPath $exeForVersion -PathType Leaf)) { return $null }
        return $info
    }
    if ($null -eq $installed) {
        Add-CheckResult $phase 'Установка rustypad' 'FAIL' "не дождались installed.json с версией $version и файла $exeForVersion за $TimeoutSeconds с (Install нажат?)"
        Stop-Scenario
    }
    Add-CheckResult $phase 'Установка rustypad' 'PASS' "installed.json: version $($installed.Version), exe $($installed.Exe); $exeForVersion на месте"

    $lookReady = Wait-ForCondition -Description 'файл addons\look.json в изолированной копии RustyFiles' -TimeoutSeconds $TimeoutSeconds -Condition {
        if (-not (Test-Path -LiteralPath $lookFile -PathType Leaf)) { return $null }
        try {
            $lookData = Get-Content -Raw -LiteralPath $lookFile | ConvertFrom-Json
        } catch {
            return $null
        }
        if ($null -eq $lookData) { return $null }
        return $lookFile
    }
    if ($lookReady) {
        Add-CheckResult $phase 'look.json в изолированной копии' 'PASS' "$lookFile существует и читается как JSON"
    } else {
        Add-CheckResult $phase 'look.json в изолированной копии' 'FAIL' "нет читаемого $lookFile за $TimeoutSeconds с"
    }

    Write-Host ''
    Write-Host '  3. Нажмите «Открыть» (Open) у карточки rustypad — запустится rustypad.'
    Write-Host "Скрипт ждёт процесс $exeForVersion (до $TimeoutSeconds с)..."

    $addonProcess = Wait-ForCondition -Description 'запуск установленного rustypad.exe из папки аддона' -TimeoutSeconds $TimeoutSeconds -Condition {
        foreach ($process in @(Get-ProcessesUnder -Path $addonDir)) {
            $processPath = $null
            try { $processPath = $process.Path } catch { $processPath = $null }
            if ($processPath -and $processPath.Equals($exeForVersion, [System.StringComparison]::OrdinalIgnoreCase)) {
                return $process
            }
        }
        return $null
    }
    if ($null -eq $addonProcess) {
        Add-CheckResult $phase 'Запуск rustypad из папки аддона' 'FAIL' "процесс $exeForVersion не появился за $TimeoutSeconds с (Open нажат?)"
        Stop-Scenario
    }
    $addonPid = [int64]$addonProcess.Id
    Add-CheckResult $phase 'Запуск rustypad из папки аддона' 'PASS' "pid $addonPid, путь $exeForVersion (внутри изолированного стенда)"

    Write-Host ''
    Write-Host '  4. В окне rustypad напишите несколько слов (например: тест восстановления) и НЕ закрывайте окно.'
    Write-Host '     Подождите примерно 2 секунды: rustypad сохранит локальную копию несохранённого текста.'
    Write-Host "Скрипт ждёт снимок восстановления recovery-*.json для pid $addonPid (до $TimeoutSeconds с)..."

    $firstSnapshot = Wait-ForCondition -Description "снимок восстановления для pid $addonPid" -TimeoutSeconds $TimeoutSeconds -Condition {
        foreach ($snapshot in @(Get-RecoverySnapshots -Dir $recoveryDir)) {
            if ($snapshot.FilePid -ne $addonPid) { continue }
            if ($null -eq (Test-RecoverySnapshot -Snapshot $snapshot -ExpectedPid $addonPid)) {
                return $snapshot
            }
        }
        return $null
    }
    if ($null -eq $firstSnapshot) {
        Add-CheckResult $phase 'Снимок несохранённого текста' 'FAIL' "в $recoveryDir нет корректного recovery-*.json для pid $addonPid за $TimeoutSeconds с (текст введён и окно rustypad открыто?)"
        Stop-Scenario
    }
    $stableSnapshot = Wait-SnapshotStable -Dir $recoveryDir -ExpectedPid $addonPid -TimeoutSeconds 20
    if ($null -ne $stableSnapshot) { $firstSnapshot = $stableSnapshot }
    Add-CheckResult $phase 'Снимок несохранённого текста' 'PASS' "$($firstSnapshot.Name): корректный JSON, version 1, pid $addonPid, непустой text (содержимое не выводится)"

    if ($null -eq (Get-Process -Id $addonPid -ErrorAction SilentlyContinue)) {
        Add-CheckResult $phase 'Окно rustypad остаётся открытым' 'FAIL' "процесс pid $addonPid завершился до Remove; перезапустите сценарий"
        Stop-Scenario
    }
    Add-CheckResult $phase 'Окно rustypad остаётся открытым' 'PASS' "pid $addonPid работает; несохранённый текст в окне"

    $insideProblems = @(Test-UserDataOutsideAddon -AddonDirectory $addonDir -ConfigDirectory $rustypadConfigDir -RecoveryDirectory $recoveryDir -SettingsPath $settingsFile)
    if ($insideProblems.Count -eq 0) {
        Add-CheckResult $phase 'Настройки и восстановление вне папки аддона' 'PASS' "rustypad-config ($rustypadConfigDir) отдельно от $addonDir; в папке аддона нет settings.json и recovery"
    } else {
        Add-CheckResult $phase 'Настройки и восстановление вне папки аддона' 'FAIL' ($insideProblems -join '; ')
    }

    # --------------------------------------------------------- Phase 2: Remove
    Write-Title 'Этап 2. Удаление (Remove) при несохранённом тексте'
    Write-Host 'Не закрывайте окно rustypad с введённым текстом.'
    Write-Host 'В тестовом RustyFiles на странице «Аддоны» нажмите у карточки rustypad «Удалить» (Remove).'
    Write-Host 'RustyFiles завершит процесс rustypad и удалит папку аддона, но настройки и копия текста останутся.'
    Write-Host "Скрипт ждёт исчезновения папки $addonDir (до $TimeoutSeconds с)..."

    $phase = 'Этап 2: удаление (Remove)'
    $removeDetected = Wait-ForCondition -Description 'удаление addons\rustypad после Remove' -TimeoutSeconds $TimeoutSeconds -Condition {
        -not (Test-Path -LiteralPath $addonDir)
    }
    if (-not $removeDetected) {
        $stillAlive = $null -ne (Get-Process -Id $addonPid -ErrorAction SilentlyContinue)
        Add-CheckResult $phase 'Папка addons\rustypad удалена' 'FAIL' "папка $addonDir всё ещё существует через $TimeoutSeconds с (Remove нажат?); процесс rustypad pid $addonPid работает: $stillAlive"
        Stop-Scenario
    }
    Add-CheckResult $phase 'Папка addons\rustypad удалена' 'PASS' "$addonDir удалена RustyFiles"

    $processesLeft = @(Get-ProcessesUnder -Path $addonDir).Count
    if ($processesLeft -gt 0) {
        $processGone = Wait-ForCondition -Description 'завершение процессов rustypad из папки аддона' -TimeoutSeconds 30 -Condition {
            @(Get-ProcessesUnder -Path $addonDir).Count -eq 0
        }
    } else {
        $processGone = $true
    }
    if ($processGone) {
        Add-CheckResult $phase 'Процесс(ы) rustypad из папки аддона завершены' 'PASS' "после Remove процессов из $addonDir не осталось (pid $addonPid завершён)"
    } else {
        Add-CheckResult $phase 'Процесс(ы) rustypad из папки аддона завершены' 'FAIL' "процессы из $addonDir всё ещё работают через 30 с после Remove"
    }

    $lookValid = $false
    if (Test-Path -LiteralPath $lookFile -PathType Leaf) {
        try {
            $lookAfterRemove = Get-Content -Raw -LiteralPath $lookFile | ConvertFrom-Json
            if ($null -ne $lookAfterRemove) { $lookValid = $true }
        } catch {
            $lookValid = $false
        }
    }
    if ($lookValid) {
        Add-CheckResult $phase 'look.json остался на месте' 'PASS' "$lookFile не удалён и читается как JSON"
    } else {
        Add-CheckResult $phase 'look.json остался на месте' 'FAIL' "$lookFile отсутствует или повреждён после Remove"
    }

    $removedSnapshots = @(Get-RecoverySnapshots -Dir $recoveryDir)
    $removedSnapshot = $removedSnapshots | Where-Object { $_.FilePid -eq $addonPid } | Select-Object -First 1
    if ($null -eq $removedSnapshot) {
        Add-CheckResult $phase 'Снимок несохранённого текста сохранён' 'FAIL' "в $recoveryDir нет корректного снимка для pid $addonPid после Remove"
        Stop-Scenario
    }
    $removedSnapshotProblem = Test-RecoverySnapshot -Snapshot $removedSnapshot -ExpectedPid $addonPid
    if ($null -eq $removedSnapshotProblem) {
        Add-CheckResult $phase 'Снимок несохранённого текста сохранён' 'PASS' "$($removedSnapshot.Name) в ${recoveryDir}: корректный JSON, pid $addonPid, непустой text (содержимое не выводится)"
    } else {
        Add-CheckResult $phase 'Снимок несохранённого текста сохранён' 'FAIL' "снимок $($removedSnapshot.Name) повреждён: $removedSnapshotProblem"
        Stop-Scenario
    }
    $removedSnapshotText = [string](Get-JsonProperty $removedSnapshot.Record 'text')

    $settingsAfterRemove = Get-SettingsState -Path $settingsFile
    if ($settingsAfterRemove.Valid) {
        Add-CheckResult $phase 'Настройки rustypad в изолированной папке сохранены' 'PASS' $settingsAfterRemove.Detail
    } else {
        Add-CheckResult $phase 'Настройки rustypad в изолированной папке сохранены' 'FAIL' $settingsAfterRemove.Detail
    }

    # ------------------------------------- Phase 2b: standalone recovery dialog
    Write-Title 'Этап 2b. Восстановление несохранённого текста в standalone rustypad.exe'
    $phase = 'Этап 2b: восстановление (standalone)'
    if ($SkipRecoveryCheck) {
        Add-CheckResult $phase 'Проверка диалога восстановления' 'NOTE' 'пропущена по параметру -SkipRecoveryCheck'
    } else {
        Write-Host 'Сейчас запустится отдельная копия rustypad.exe из локального архива (без RustyFiles).'
        Write-Host 'Она использует ТОЛЬКО изолированную папку настроек и не трогает настоящие настройки rustypad.'
        $psi = New-Object System.Diagnostics.ProcessStartInfo
        $psi.FileName = $standaloneExe
        $psi.WorkingDirectory = $standaloneDir
        $psi.UseShellExecute = $false
        foreach ($name in @('RUSTYFILES_CONFIG_DIR', 'RUSTYFILES_ADDONS_MANIFEST', 'RUSTYFILES_MULTI_INSTANCE', 'RUSTYFILES_LOOK')) {
            if ($psi.EnvironmentVariables.ContainsKey($name)) { $psi.EnvironmentVariables.Remove($name) }
        }
        $psi.EnvironmentVariables['RUSTYPAD_CONFIG_DIR'] = $rustypadConfigDir
        $standaloneProcess = [System.Diagnostics.Process]::Start($psi)
        if ($null -eq $standaloneProcess) {
            Add-CheckResult $phase 'Запуск standalone rustypad.exe' 'FAIL' "не удалось запустить $standaloneExe"
            Stop-Scenario
        }
        $standalonePid = [int64]$standaloneProcess.Id
        $standaloneStarted = Wait-ForCondition -Description 'запуск standalone rustypad.exe из папки стенда' -TimeoutSeconds $TimeoutSeconds -Condition {
            $process = Get-Process -Id $standalonePid -ErrorAction SilentlyContinue
            if ($null -eq $process) { return $null }
            $processPath = $null
            try { $processPath = $process.Path } catch { $processPath = $null }
            if ($processPath -and $processPath.Equals($standaloneExe, [System.StringComparison]::OrdinalIgnoreCase)) { return $processPath }
            return $null
        }
        if (-not $standaloneStarted) {
            Add-CheckResult $phase 'Запуск standalone rustypad.exe' 'FAIL' "процесс $standaloneExe (pid $standalonePid) не подтверждён за $TimeoutSeconds с"
            Stop-Scenario
        }
        Add-CheckResult $phase 'Запуск standalone rustypad.exe' 'PASS' "pid $standalonePid, путь $standaloneExe (внутри стенда); RUSTYFILES_LOOK не задан, RUSTYPAD_CONFIG_DIR изолирован"

        Write-Host ''
        Write-Host 'В окне rustypad должен появиться диалог «Найден несохранённый текст» (Unsaved text recovered).' -ForegroundColor Cyan
        Write-Host 'Нажмите «Восстановить» (Restore, или Enter) — текст вернётся в новый безымянный документ. Не печатайте в этом окне до конца проверки.'
        Write-Host "Скрипт ждёт новый снимок восстановления для pid $standalonePid (до $TimeoutSeconds с)..."

        $restoredSnapshot = Wait-ForCondition -Description "восстановление текста в standalone (новый снимок для pid $standalonePid)" -TimeoutSeconds $TimeoutSeconds -Condition {
            foreach ($snapshot in @(Get-RecoverySnapshots -Dir $recoveryDir)) {
                if ($snapshot.FilePid -ne $standalonePid) { continue }
                if ($null -eq (Test-RecoverySnapshot -Snapshot $snapshot -ExpectedPid $standalonePid)) {
                    return $snapshot
                }
            }
            return $null
        }
        if ($null -eq $restoredSnapshot) {
            Add-CheckResult $phase 'Диалог восстановления и Restore' 'FAIL' "не дождались нового снимка для pid $standalonePid за $TimeoutSeconds с (нажали «Восстановить»?)"
            try { Stop-Process -Id $standalonePid -Force -ErrorAction Stop } catch { }
        } else {
            $stableRestored = Wait-SnapshotStable -Dir $recoveryDir -ExpectedPid $standalonePid -TimeoutSeconds 20
            if ($null -ne $stableRestored) { $restoredSnapshot = $stableRestored }
            Add-CheckResult $phase 'Диалог восстановления и Restore' 'PASS' "новый снимок $($restoredSnapshot.Name) для pid $standalonePid создан (текст в новый документ восстановлен)"

            $restoredText = [string](Get-JsonProperty $restoredSnapshot.Record 'text')
            if ($restoredText -eq $removedSnapshotText -and $removedSnapshotText.Length -gt 0) {
                Add-CheckResult $phase 'Восстановленный текст совпадает с исходным' 'PASS' 'текст восстановленного документа равен тексту снимка до Remove (содержимое не выводится)'
            } else {
                Add-CheckResult $phase 'Восстановленный текст совпадает с исходным' 'FAIL' 'текст восстановленного документа отличается от снимка до Remove (не печатайте в окне standalone до конца проверки)'
            }

            $oldSnapshotsLeft = @(Get-RecoverySnapshots -Dir $recoveryDir | Where-Object { $_.FilePid -eq $addonPid })
            if ($oldSnapshotsLeft.Count -eq 0) {
                Add-CheckResult $phase 'Исходный снимок удалён после Restore' 'PASS' "снимок $($removedSnapshot.Name) удалён после передачи текста новому документу"
            } else {
                Add-CheckResult $phase 'Исходный снимок удалён после Restore' 'FAIL' "снимок исходного pid $addonPid остался в $recoveryDir после Restore"
            }
            $keptSnapshotName = $restoredSnapshot.Name
            try { Stop-Process -Id $standalonePid -Force -ErrorAction Stop } catch { }
            Start-Sleep -Milliseconds 300
            Add-CheckResult $phase 'Закрытие standalone-копии' 'PASS' "процесс стенда pid $standalonePid остановлен скриптом (остаётся только в dist\test-addon)"
        }
    }

    # ------------------------------------------ Phase 3: local Update simulation
    Write-Title "Этап 3. Симуляция обновления ($version -> $nextVersion, локальный тестовый список)"
    $phase = 'Этап 3: симуляция обновления'

    Write-TestManifest -Path $manifestPath -EntryVersion $version -ArchivePath $zipPath -ArchiveHash $hash -ArchiveSize $size -Label "initial $version entry for reinstall"
    if ($keptSnapshotName) {
        Write-Host ''
        Write-Host 'ВНИМАНИЕ: в изолированной папке восстановления остался снимок от standalone-проверки.' -ForegroundColor Yellow
        Write-Host 'Когда откроется новое окно rustypad, появится диалог «Найден несохранённый текст» (Unsaved text recovered)' -ForegroundColor Yellow
        Write-Host 'именно для ЭТОГО старого снимка. Нажмите «Не сейчас» (Not Now, клавиша Escape).' -ForegroundColor Yellow
        Write-Host 'НЕ нажимайте «Восстановить» (Restore/Enter) и «Удалить» (Discard): они заберут или удалят этот снимок,' -ForegroundColor Yellow
        Write-Host 'и проверка его сохранности после обновления будет провалена.' -ForegroundColor Yellow
    }
    Write-Host 'Шаг A. В тестовом RustyFiles (страница «Аддоны»): при необходимости нажмите «Обновить» (Refresh),'
    Write-Host "        затем установите rustypad $version заново (Install)."
    Write-Host "Скрипт ждёт повторной установки $version (до $TimeoutSeconds с)..."

    $installedAgain = Wait-ForCondition -Description "повторная установка rustypad $version" -TimeoutSeconds $TimeoutSeconds -Condition {
        $info = Read-InstalledInfo -Path $installedFile
        if ($null -eq $info) { return $null }
        if ($info.Version -ne $version -or $info.Exe -ne 'rustypad.exe') { return $null }
        if (-not (Test-Path -LiteralPath $exeForVersion -PathType Leaf)) { return $null }
        return $info
    }
    if ($null -eq $installedAgain) {
        Add-CheckResult $phase "Повторная установка $version" 'FAIL' "installed.json с версией $version не появился за $TimeoutSeconds с (Install нажат?)"
        Stop-Scenario
    }
    Add-CheckResult $phase "Повторная установка $version" 'PASS' "installed.json: version $($installedAgain.Version), exe $($installedAgain.Exe)"

    Write-Host ''
    Write-Host "Шаг B. Нажмите «Открыть» (Open) у карточки rustypad — запустится rustypad $version."
    if ($keptSnapshotName) {
        Write-Host 'ВАЖНО: если в окне rustypad появится диалог «Найден несохранённый текст» (Unsaved text recovered)' -ForegroundColor Yellow
        Write-Host 'от прошлой standalone-проверки — нажмите «Не сейчас» (Not Now, Escape).' -ForegroundColor Yellow
        Write-Host 'НЕ нажимайте «Восстановить» (Restore/Enter) и «Удалить» (Discard): снимок нужен для проверок обновления.' -ForegroundColor Yellow
    }
    Write-Host 'Скрипт ждёт новый процесс rustypad...'
    $addonProcess2 = Wait-ForCondition -Description "запуск rustypad $version после повторной установки" -TimeoutSeconds $TimeoutSeconds -Condition {
        foreach ($process in @(Get-ProcessesUnder -Path $addonDir)) {
            $processPath = $null
            try { $processPath = $process.Path } catch { $processPath = $null }
            if ($processPath -and $processPath.Equals($exeForVersion, [System.StringComparison]::OrdinalIgnoreCase) -and $process.Id -ne $addonPid) {
                return $process
            }
        }
        return $null
    }
    if ($null -eq $addonProcess2) {
        Add-CheckResult $phase "Запуск rustypad $version после повторной установки" 'FAIL' "процесс $exeForVersion не появился за $TimeoutSeconds с (Open нажат?)"
        Stop-Scenario
    }
    $addonPid2 = [int64]$addonProcess2.Id
    Add-CheckResult $phase "Запуск rustypad $version после повторной установки" 'PASS' "pid $addonPid2, путь $exeForVersion"

    Write-Host ''
    Write-Host "Шаг C. В окне rustypad $version напишите несколько слов и подождите ~2 секунды; окно НЕ закрывайте."
    Write-Host "Скрипт ждёт снимок восстановления для pid $addonPid2 (до $TimeoutSeconds с)..."
    $beforeUpdateSnapshot = Wait-ForCondition -Description "снимок несохранённого текста для pid $addonPid2" -TimeoutSeconds $TimeoutSeconds -Condition {
        foreach ($snapshot in @(Get-RecoverySnapshots -Dir $recoveryDir)) {
            if ($snapshot.FilePid -ne $addonPid2) { continue }
            if ($null -eq (Test-RecoverySnapshot -Snapshot $snapshot -ExpectedPid $addonPid2)) {
                return $snapshot
            }
        }
        return $null
    }
    if ($null -eq $beforeUpdateSnapshot) {
        Add-CheckResult $phase "Снимок несохранённого текста ($version)" 'FAIL' "в $recoveryDir нет корректного снимка для pid $addonPid2 за $TimeoutSeconds с"
        Stop-Scenario
    }
    $stableBeforeUpdate = Wait-SnapshotStable -Dir $recoveryDir -ExpectedPid $addonPid2 -TimeoutSeconds 20
    if ($null -ne $stableBeforeUpdate) { $beforeUpdateSnapshot = $stableBeforeUpdate }
    $beforeUpdateText = [string](Get-JsonProperty $beforeUpdateSnapshot.Record 'text')
    Add-CheckResult $phase "Снимок несохранённого текста ($version)" 'PASS' "$($beforeUpdateSnapshot.Name) в ${recoveryDir}: корректный JSON, pid $addonPid2, непустой text (содержимое не выводится)"
    $settingsBeforeUpdate = Get-SettingsState -Path $settingsFile

    Write-TestManifest -Path $manifestPath -EntryVersion $nextVersion -ArchivePath $updateZip -ArchiveHash $updateHash -ArchiveSize $updateSize -Label "simulated $nextVersion update entry, local copy of the $version zip"
    Write-Host ''
    Write-Host "Тестовый список переключён на локальную симуляцию версии $nextVersion." -ForegroundColor Cyan
    Write-Host "  Архив: $updateZip — побайтовая копия локального $zipName; это НЕ настоящий релиз $nextVersion." -ForegroundColor Yellow
    Write-Host 'Шаг D. В тестовом RustyFiles нажмите «Обновить» (Refresh) на странице аддонов, затем у карточки rustypad —'
    Write-Host '        «Обновить» (Update) / «Новая версия». Не печатайте больше в окне rustypad до конца проверки.'
    Write-Host "Скрипт ждёт installed.json с версией $nextVersion (до $TimeoutSeconds с)..."

    $updatedInfo = Wait-ForCondition -Description "обновление аддона до локальной симуляции $nextVersion" -TimeoutSeconds $TimeoutSeconds -Condition {
        $info = Read-InstalledInfo -Path $installedFile
        if ($null -eq $info) { return $null }
        if ($info.Version -ne $nextVersion -or $info.Exe -ne 'rustypad.exe') { return $null }
        return $info
    }
    if ($null -eq $updatedInfo) {
        Add-CheckResult $phase "Обновление до $nextVersion" 'FAIL' "installed.json не показывает версию $nextVersion через $TimeoutSeconds с (Refresh и Update нажаты?)"
        Stop-Scenario
    }
    Add-CheckResult $phase "Обновление до $nextVersion" 'PASS' "installed.json: version $($updatedInfo.Version), exe $($updatedInfo.Exe) (локальная симуляция, не публичный релиз)"

    if (Test-Path -LiteralPath $exeForNextVersion -PathType Leaf) {
        $newExeHash = Get-Sha256Hex $exeForNextVersion
        $newExeSize = [int64](Get-Item -LiteralPath $exeForNextVersion).Length
        if ($newExeHash -eq $localExeHash -and $newExeSize -eq $localExeSize) {
            Add-CheckResult $phase "Новый exe $nextVersion" 'PASS' "$exeForNextVersion совпадает побайтово с rustypad.exe из локального пакета $version (SHA-256 $newExeHash)"
        } else {
            Add-CheckResult $phase "Новый exe $nextVersion" 'FAIL' "$exeForNextVersion не совпадает с rustypad.exe из локального пакета (хеш или размер отличаются)"
        }
    } else {
        Add-CheckResult $phase "Новый exe $nextVersion" 'FAIL' "нет файла $exeForNextVersion после обновления"
    }

    $oldProcesses = @(Get-ProcessesUnder -Path $oldVersionDir)
    if ($oldProcesses.Count -eq 0) {
        $oldDirRemoved = Wait-ForCondition -Description "удаление папки старой версии $version" -TimeoutSeconds 15 -Condition {
            -not (Test-Path -LiteralPath $oldVersionDir)
        }
        if ($oldDirRemoved) {
            Add-CheckResult $phase "Папка старой версии $version удалена" 'PASS' "$oldVersionDir удалена после обновления"
        } else {
            Add-CheckResult $phase "Папка старой версии $version удалена" 'FAIL' "папка $oldVersionDir осталась, хотя процессов $version из неё нет"
        }
    } else {
        Add-CheckResult $phase "Папка старой версии $version" 'NOTE' "старый процесс $version ещё запущен (pid $($oldProcesses[0].Id)) — папка $version может остаться до закрытия его окна (так работает RustyFiles); это не ошибка симуляции"
    }

    $lookValidAfterUpdate = $false
    if (Test-Path -LiteralPath $lookFile -PathType Leaf) {
        try {
            $lookAfterUpdate = Get-Content -Raw -LiteralPath $lookFile | ConvertFrom-Json
            if ($null -ne $lookAfterUpdate) { $lookValidAfterUpdate = $true }
        } catch {
            $lookValidAfterUpdate = $false
        }
    }
    if ($lookValidAfterUpdate) {
        Add-CheckResult $phase 'look.json остался на месте после обновления' 'PASS' "$lookFile не удалён и читается как JSON"
    } else {
        Add-CheckResult $phase 'look.json остался на месте после обновления' 'FAIL' "$lookFile отсутствует или повреждён после обновления"
    }

    $afterUpdateSnapshots = @(Get-RecoverySnapshots -Dir $recoveryDir)
    $snapshotAfterUpdate = $afterUpdateSnapshots | Where-Object { $_.FilePid -eq $addonPid2 } | Select-Object -First 1
    if ($null -eq $snapshotAfterUpdate) {
        Add-CheckResult $phase 'Снимок несохранённого текста сохранён после обновления' 'FAIL' "снимок для pid $addonPid2 не найден в $recoveryDir после обновления"
    } else {
        $problemAfterUpdate = Test-RecoverySnapshot -Snapshot $snapshotAfterUpdate -ExpectedPid $addonPid2
        $textAfterUpdate = [string](Get-JsonProperty $snapshotAfterUpdate.Record 'text')
        if ($null -ne $problemAfterUpdate) {
            Add-CheckResult $phase 'Снимок несохранённого текста сохранён после обновления' 'FAIL' "снимок $($snapshotAfterUpdate.Name) повреждён: $problemAfterUpdate"
        } elseif ($textAfterUpdate -ne $beforeUpdateText) {
            Add-CheckResult $phase 'Снимок несохранённого текста сохранён после обновления' 'FAIL' 'текст снимка изменился после обновления (печатали в окне rustypad во время обновления?)'
        } else {
            Add-CheckResult $phase 'Снимок несохранённого текста сохранён после обновления' 'PASS' "$($snapshotAfterUpdate.Name) на месте в изолированной папке recovery, текст не изменился (содержимое не выводится)"
        }
    }
    if ($keptSnapshotName) {
        $keptStillThere = @($afterUpdateSnapshots | Where-Object { $_.Name -eq $keptSnapshotName }).Count -gt 0
        if ($keptStillThere) {
            Add-CheckResult $phase 'Другие снимки восстановления не удалены' 'PASS' "снимок standalone-проверки $keptSnapshotName тоже сохранился"
        } else {
            Add-CheckResult $phase 'Другие снимки восстановления не удалены' 'FAIL' "снимок standalone-проверки $keptSnapshotName пропал после обновления: вероятно, в диалоге восстановления нажали «Восстановить»/Enter или «Удалить»/Discard. Этот диалог относился к прошлой standalone-проверке — нужно было нажать «Не сейчас»/Escape. Перезапустите сценарий."
        }
    }

    $settingsAfterUpdate = Get-SettingsState -Path $settingsFile
    if (-not $settingsAfterUpdate.Valid) {
        Add-CheckResult $phase 'Настройки rustypad сохранены после обновления' 'FAIL' $settingsAfterUpdate.Detail
    } elseif ($settingsBeforeUpdate.Exists -and -not $settingsAfterUpdate.Exists) {
        Add-CheckResult $phase 'Настройки rustypad сохранены после обновления' 'FAIL' 'файл settings.json был до обновления и пропал после него'
    } elseif ($settingsBeforeUpdate.Exists -and $settingsAfterUpdate.Sha256 -ne $settingsBeforeUpdate.Sha256) {
        Add-CheckResult $phase 'Настройки rustypad сохранены после обновления' 'FAIL' 'содержимое settings.json изменилось во время обновления'
    } else {
        Add-CheckResult $phase 'Настройки rustypad сохранены после обновления' 'PASS' $settingsAfterUpdate.Detail
    }

    $insideProblemsAfterUpdate = @(Test-UserDataOutsideAddon -AddonDirectory $addonDir -ConfigDirectory $rustypadConfigDir -RecoveryDirectory $recoveryDir -SettingsPath $settingsFile)
    if ($insideProblemsAfterUpdate.Count -eq 0) {
        Add-CheckResult $phase 'Настройки и восстановление вне папки аддона (после обновления)' 'PASS' "rustypad-config ($rustypadConfigDir) отдельно от $addonDir; в папке аддона нет settings.json и recovery"
    } else {
        Add-CheckResult $phase 'Настройки и восстановление вне папки аддона (после обновления)' 'FAIL' ($insideProblemsAfterUpdate -join '; ')
    }

    Write-Host ''
    Write-Host "Шаг E (необязательно, но рекомендуется). Нажмите «Открыть» (Open) у карточки rustypad — должна запуститься версия $nextVersion."
    if ($keptSnapshotName) {
        Write-Host 'Если снова появится диалог «Найден несохранённый текст» от standalone-проверки — нажмите «Не сейчас» (Not Now, Escape).' -ForegroundColor Yellow
    }
    Write-Host "Скрипт ждёт новый процесс $exeForNextVersion (до $TimeoutSeconds с)..."
    $newProcess = Wait-ForCondition -Description "запуск rustypad $nextVersion из папки новой версии" -TimeoutSeconds $TimeoutSeconds -Condition {
        foreach ($process in @(Get-ProcessesUnder -Path $addonDir)) {
            $processPath = $null
            try { $processPath = $process.Path } catch { $processPath = $null }
            if ($processPath -and $processPath.Equals($exeForNextVersion, [System.StringComparison]::OrdinalIgnoreCase)) {
                return $process
            }
        }
        return $null
    }
    if ($null -eq $newProcess) {
        Add-CheckResult $phase "Запуск новой версии $nextVersion" 'NOTE' "процесс $exeForNextVersion не появился за $TimeoutSeconds с (Open не нажат?) — шаг необязательный"
    } else {
        Add-CheckResult $phase "Запуск новой версии $nextVersion" 'PASS' "pid $($newProcess.Id), путь $exeForNextVersion — новая версия запускается из своей папки"
    }
} catch {
    if ($_.Exception.Message -eq $script:StopMessage) {
        Add-CheckResult 'Сценарий' 'Продолжение остановлено' 'NOTE' 'важный шаг не выполнен — остальные этапы пропущены (см. [FAIL] выше)'
    } else {
        $unexpectedFailure = $true
        Add-CheckResult 'Сценарий' 'Непредвиденная ошибка' 'FAIL' $_.Exception.Message
    }
}

# ------------------------------------------------------------------ cleanup
Write-Title 'Завершение: остановка только процессов внутри dist\test-addon'
$stoppedCount = Stop-ProcessesUnder -Path $testRoot
Start-Sleep -Milliseconds 400
$leftOver = @(Get-ProcessesUnder -Path $testRoot)
if ($leftOver.Count -eq 0) {
    Add-CheckResult 'Очистка' 'Процессы стенда остановлены' 'PASS' "остановлено процессов: $stoppedCount; под $testRoot процессов не осталось (основной RustyFiles не затронут)"
} else {
    Add-CheckResult 'Очистка' 'Процессы стенда остановлены' 'FAIL' "под $testRoot осталось процессов: $($leftOver.Count)"
}

# ----------------------------------------------------------- summary and report
$passCount = @($script:Results | Where-Object { $_.status -eq 'PASS' }).Count
$failCount = @($script:Results | Where-Object { $_.status -eq 'FAIL' }).Count
$noteCount = @($script:Results | Where-Object { $_.status -eq 'NOTE' }).Count
$allOk = ($failCount -eq 0 -and -not $unexpectedFailure)

Write-Title 'ИТОГ проверки жизненного цикла (локальный изолированный стенд)'
foreach ($result in $script:Results) {
    $color = 'Green'
    if ($result.status -eq 'FAIL') { $color = 'Red' } elseif ($result.status -eq 'NOTE') { $color = 'Yellow' }
    Write-Host ("  [{0}] {1} — {2}: {3}" -f $result.status, $result.phase, $result.name, $result.detail) -ForegroundColor $color
}
Write-Host ''
Write-Host ("Пройдено: {0}; провалено: {1}; информационных заметок: {2}" -f $passCount, $failCount, $noteCount)
if ($allOk) {
    Write-Host 'ИТОГ: сценарий жизненного цикла в изолированном стенде пройден.' -ForegroundColor Green
} else {
    Write-Host 'ИТОГ: есть проваленные проверки (см. [FAIL] выше).' -ForegroundColor Red
}
Write-Host 'Важно: это локальная симуляция в dist\test-addon (локальный список и копия архива).' -ForegroundColor Yellow
Write-Host 'Она не заменяет проверку официального публичного релиза GitHub Actions по HTTPS.' -ForegroundColor Yellow
Write-Host 'Настоящие RustyFiles и настройки rustypad не затрагиваются.' -ForegroundColor Yellow

$report = [ordered]@{
    schema                   = 1
    origin                   = 'local-simulation'
    note                     = 'Local isolated lifecycle simulation under dist\test-addon. Not an official release verification; does not replace public HTTPS verification.'
    created_at               = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    test_root                = $testRoot
    version                  = $version
    simulated_update_version = $nextVersion
    timeout_seconds          = $TimeoutSeconds
    summary                  = [ordered]@{
        pass = $passCount
        fail = $failCount
        note = $noteCount
        ok   = $allOk
    }
    results                  = @($script:Results | ForEach-Object {
        [ordered]@{
            phase  = $_.phase
            name   = $_.name
            status = $_.status
            detail = $_.detail
        }
    })
}
try {
    $reportJson = $report | ConvertTo-Json -Depth 6
    [System.IO.File]::WriteAllText($reportPath, $reportJson + "`n", (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "Отчёт: $reportPath"
} catch {
    Write-WarnLine "Не удалось записать отчёт ${reportPath}: $($_.Exception.Message)"
}

Wait-IfNeeded
if ($allOk) { exit 0 }
exit 1
