# Prepares an isolated RustyFiles test stand and launches rustypad's add-on
# test in a separate copy of RustyFiles. Never touches the main RustyFiles
# settings or the main add-ons folder.
# Run through test-addon.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-addon.ps1
# To test the public HTTPS release after publishing:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json

param(
    [string]$RustyFilesExe = '',
    [switch]$SkipPackage,
    [switch]$PrepareOnly,
    [string]$PublicEntry = ''
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Title 'rustypad: изолированный тест в RustyFiles'

$cargoToml = Get-Content -Raw -LiteralPath (Join-Path $ProjectRoot 'Cargo.toml')
if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    Fail 'Не удалось определить версию из Cargo.toml.'
}
$version = $Matches[1]

$publicEntryData = $null
if ($PublicEntry) {
    # Test the public HTTPS release through a generated real addons entry.
    if (-not (Test-Path -LiteralPath $PublicEntry)) {
        Fail "Нет файла записи каталога: $PublicEntry (создайте его через scripts\prepare-addon-entry.ps1 после публичного релиза)."
    }
    $publicEntryData = Get-Content -Raw -LiteralPath $PublicEntry | ConvertFrom-Json
    if ($publicEntryData.id -ne 'rustypad' -or -not $publicEntryData.files.x64.url -or $publicEntryData.files.x64.url -notmatch '^https://github\.com/.+/releases/download/') {
        Fail 'Запись каталога должна содержать rustypad и публичный HTTPS-адрес релизного архива GitHub.'
    }
    $version = $publicEntryData.version
    $zipName = "rustypad-$version-x64.zip"
    $zipPath = $publicEntryData.files.x64.url
    $hash = $publicEntryData.files.x64.sha256
    $size = [int64]$publicEntryData.files.x64.size
} else {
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

    $zipName = "rustypad-$version-x64.zip"
    $zipPath = Join-Path $ProjectRoot "dist\$zipName"
    if (-not (Test-Path -LiteralPath $zipPath)) {
        Fail "Нет пакета $zipPath. Запустите test-addon.bat без -SkipPackage."
    }
    $hash = Get-Sha256Hex $zipPath
    $size = (Get-Item -LiteralPath $zipPath).Length
}

# Find a RustyFiles executable to copy.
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
  scripts\test-addon.ps1 -RustyFilesExe "C:\путь\к\rustyfiles.exe"
или задайте переменную окружения RUSTYFILES_EXE.
'@
}
$RustyFilesExe = (Resolve-Path -LiteralPath $RustyFilesExe).Path

$testRoot = Join-Path $ProjectRoot 'dist\test-addon'
if (Test-Path -LiteralPath $testRoot) {
    # Stop only processes started from the previous isolated test copy.
    Get-Process -ErrorAction SilentlyContinue | Where-Object {
        $_.Path -and $_.Path.StartsWith($testRoot, [System.StringComparison]::OrdinalIgnoreCase)
    } | ForEach-Object {
        try { Stop-Process -Id $_.Id -Force -ErrorAction Stop } catch { }
    }
    Start-Sleep -Milliseconds 600
    Remove-Item -LiteralPath $testRoot -Recurse -Force
}
$configDir = Join-Path $testRoot 'rustyfiles-config'
$rustypadConfigDir = Join-Path $testRoot 'rustypad-config'
$copyDir = Join-Path $testRoot 'rustyfiles-copy'
New-Item -ItemType Directory -Path $configDir -Force | Out-Null
New-Item -ItemType Directory -Path $rustypadConfigDir -Force | Out-Null
New-Item -ItemType Directory -Path $copyDir -Force | Out-Null

# Copy RustyFiles so the main installation is untouched.
$sourceDir = Split-Path -Parent $RustyFilesExe
if ((Split-Path -Leaf $sourceDir) -eq 'current' -and (Test-Path -LiteralPath (Join-Path $sourceDir 'rustyfiles-shellguard.exe'))) {
    Write-Step 'Копирование установленной версии RustyFiles в отдельную тестовую папку'
    Copy-Item -Path (Join-Path $sourceDir '*') -Destination $copyDir -Recurse -Force
} else {
    Write-Step 'Копирование rustyfiles.exe в отдельную тестовую папку'
    Copy-Item -LiteralPath $RustyFilesExe -Destination (Join-Path $copyDir 'rustyfiles.exe')
}
$testExe = Join-Path $copyDir 'rustyfiles.exe'
if (-not (Test-Path -LiteralPath $testExe)) {
    Fail "Не удалось подготовить тестовую копию RustyFiles: нет $testExe"
}

# Test manifest. Default: local ZIP file (no public release needed). With
# -PublicEntry: the verified public entry pointing at the GitHub release.
$manifestPath = Join-Path $testRoot 'addons.json'
if ($publicEntryData) {
    $localEntry = [ordered]@{
        id           = $publicEntryData.id
        name         = $publicEntryData.name
        version      = $publicEntryData.version
        license      = $publicEntryData.license
        by           = $publicEntryData.by
        author       = $publicEntryData.author
        experimental = $publicEntryData.experimental
        source       = $publicEntryData.source
        files        = $publicEntryData.files
        icon         = $publicEntryData.icon
        summary      = $publicEntryData.summary
        description  = $publicEntryData.description
        usage        = $publicEntryData.usage
        screenshots  = $publicEntryData.screenshots
    }
    if ($publicEntryData.PSObject.Properties['uninstall']) {
        if ([version]$version -le [version]'0.1.1' -or $publicEntryData.uninstall -cne '--uninstall') { Fail 'Unexpected uninstall argument.' }
        $localEntry['uninstall'] = '--uninstall'
    }
    $manifest = [ordered]@{ addons = @($localEntry) }
} else {
    $manifest = [ordered]@{
        addons = @(
            [ordered]@{
                id           = 'rustypad'
                name         = 'rustypad (local test)'
                version      = $version
                license      = 'MIT'
                by           = 'community'
                author       = 'local-test'
                experimental = $true
                source       = 'local-test-only'
                files        = [ordered]@{
                    x64 = [ordered]@{
                        url    = $zipPath
                        sha256 = $hash
                        size   = $size
                    }
                }
                summary      = 'Local isolated test entry for rustypad.'
                description  = 'This manifest exists only inside dist\test-addon for local testing of install, open, update and remove in a separate copy of RustyFiles. It is not the catalog entry.'
                usage        = 'Open Settings > Add-ons, install rustypad, then press Open.'
            }
        )
    }
    # A reused ZIP could be a legacy editor that opens a window for unknown flags.
    if (-not $SkipPackage) { $manifest.addons[0]['uninstall'] = '--uninstall' }
}
$manifestJson = $manifest | ConvertTo-Json -Depth 8
[System.IO.File]::WriteAllText($manifestPath, $manifestJson + "`n", (New-Object System.Text.UTF8Encoding($false)))

$env:RUSTYFILES_CONFIG_DIR = $configDir
$env:RUSTYFILES_ADDONS_MANIFEST = $manifestPath
$env:RUSTYFILES_MULTI_INSTANCE = '1'
$env:RUSTYPAD_CONFIG_DIR = $rustypadConfigDir
Remove-Item Env:\RUSTYFILES_LOOK -ErrorAction SilentlyContinue

Write-Host ''
Write-Host 'Изолированный стенд готов:' -ForegroundColor Green
Write-Host "  RustyFiles (копия):  $testExe"
Write-Host "  Настройки RustyFiles: $configDir"
Write-Host "  Настройки rustypad:   $rustypadConfigDir"
Write-Host "  Тестовый список:      $manifestPath"
Write-Host "  Архив:                $zipPath"
Write-Host "  SHA-256:              $hash"
Write-Host "  Размер:               $size байт"
Write-Host ''

if ($PrepareOnly) {
    Write-Host 'Подготовка завершена (запуск не выполнялся).'
    exit 0
}

Start-Process -FilePath $testExe -WorkingDirectory $copyDir | Out-Null

Write-Host 'Что делать в открытом тестовом RustyFiles:' -ForegroundColor Cyan
Write-Host '  1. Откройте Настройки → Аддоны (Settings → Add-ons).'
Write-Host '  2. Найдите карточку rustypad и нажмите «Установить» (Install).'
Write-Host '  3. Нажмите «Открыть» (Open) — запустится rustypad.'
Write-Host '  4. Проверьте внешний вид, ввод текста, закрытие, удаление (Remove).'
Write-Host ''
Write-Host 'Это локальный тестовый список (архив берётся с диска). Он проверяет' -ForegroundColor Yellow
Write-Host 'установку, запуск и удаление в изолированной копии, но не заменяет' -ForegroundColor Yellow
Write-Host 'проверку официального публичного релиза из GitHub Actions.' -ForegroundColor Yellow
Write-Host 'Настоящие настройки RustyFiles и rustypad не затрагиваются.' -ForegroundColor Yellow
Write-Host ''
Wait-IfNeeded
exit 0
