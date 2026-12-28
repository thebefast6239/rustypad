# Updates the existing rustypad add-ons entry and builds a minimal patch for
# RustyFiles only from a real public GitHub Actions release. rustypad is already
# listed in the upstream catalog (add-ons PR #7018), so this script replaces the
# existing rustypad entry in place; it never appends a duplicate. It refuses
# local builds and verifies release provenance, version, file names, SHA-256,
# size, ZIP contents and icon, then updates only version, files.x64 (url,
# sha256, size), the release-based icon link and the version tag in screenshots,
# adding the uninstall argument for versions after 0.1.1 and preserving other fields.
# Run after the public repository and release exist:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\prepare-addon-entry.ps1
# The PR title follows docs/addons.md, for example:
#   rustypad in the add-on list is 0.1.1
# The owner uploads the ZIP to VirusTotal separately and puts the scan link in
# the PR — the script does not create or add a VirusTotal link automatically.

param(
    [string]$Repository = '',
    [string]$Version = '',
    [string]$UpstreamAddonsUrl = 'https://raw.githubusercontent.com/gelenmedya/rustyfiles/main/addons.json',
    # Optional local upstream addons.json for offline patch-generation tests only.
    # Release provenance checks below still always use the public GitHub release.
    [string]$UpstreamAddonsPath = '',
    [switch]$LegacyRemovalReviewed
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

# --- JSON-aware helpers (strings, escapes and nesting are scanned raw) ---

function Skip-JsonWhitespace {
    param([string]$Text, [int]$Index)
    while ($Index -lt $Text.Length) {
        $code = [int]$Text[$Index]
        if ($code -eq 32 -or $code -eq 9 -or $code -eq 10 -or $code -eq 13) {
            $Index++
        } else {
            break
        }
    }
    return $Index
}

function Get-JsonStringEnd {
    param([string]$Text, [int]$Start)
    if ($Start -lt 0 -or $Start -ge $Text.Length -or $Text[$Start] -ne '"') {
        throw "Ожидалась строка JSON в позиции $Start."
    }
    $i = $Start + 1
    while ($i -lt $Text.Length) {
        $c = $Text[$i]
        if ($c -eq '\') {
            $i += 2
            continue
        }
        if ($c -eq '"') { return $i + 1 }
        $i++
    }
    throw "Незакрытая строка JSON в позиции $Start."
}

function Get-JsonValueEnd {
    param([string]$Text, [int]$Start)
    $i = Skip-JsonWhitespace $Text $Start
    if ($i -ge $Text.Length) { throw 'Неожиданный конец JSON.' }
    $c = $Text[$i]
    if ($c -eq '"') { return (Get-JsonStringEnd $Text $i) }
    if ($c -eq '{' -or $c -eq '[') {
        $depth = 0
        while ($i -lt $Text.Length) {
            $ch = $Text[$i]
            if ($ch -eq '"') {
                $i = Get-JsonStringEnd $Text $i
                continue
            }
            if ($ch -eq '{' -or $ch -eq '[') {
                $depth++
            } elseif ($ch -eq '}' -or $ch -eq ']') {
                $depth--
                if ($depth -le 0) { return $i + 1 }
            }
            $i++
        }
        throw 'Незакрытый объект или массив JSON.'
    }
    $primitiveStart = $i
    while ($i -lt $Text.Length) {
        $ch = $Text[$i]
        $code = [int]$ch
        if ($ch -eq ',' -or $ch -eq '}' -or $ch -eq ']' -or $code -eq 32 -or $code -eq 9 -or $code -eq 10 -or $code -eq 13) {
            break
        }
        $i++
    }
    if ($i -eq $primitiveStart) { throw "Не удалось разобрать значение JSON в позиции $Start." }
    return $i
}

function Get-JsonObjectPropertySpans {
    param([string]$Text, [int]$Start, [int]$End)
    if ($Start -lt 0 -or $End -gt $Text.Length -or $Start -ge $End -or $Text[$Start] -ne '{' -or $Text[$End - 1] -ne '}') {
        throw "Повреждён объект JSON в позиции $Start."
    }
    $props = New-Object System.Collections.ArrayList
    $i = Skip-JsonWhitespace $Text ($Start + 1)
    if ($i -eq ($End - 1)) {
        return @($props.ToArray())
    }
    while ($i -lt ($End - 1)) {
        $keyStart = $i
        $keyEnd = Get-JsonStringEnd $Text $keyStart
        $keyToken = $Text.Substring($keyStart, $keyEnd - $keyStart)
        $key = [string]($keyToken | ConvertFrom-Json)
        $i = Skip-JsonWhitespace $Text $keyEnd
        if ($i -ge ($End - 1) -or $Text[$i] -ne ':') {
            throw "Ожидалось ':' после ключа '$key' в позиции $i."
        }
        $i = Skip-JsonWhitespace $Text ($i + 1)
        $valueStart = $i
        $valueEnd = Get-JsonValueEnd $Text $valueStart
        if ($valueEnd -gt ($End - 1)) {
            throw "Значение ключа '$key' выходит за границы объекта."
        }
        [void]$props.Add([pscustomobject]@{
            Name       = $key
            NameStart  = $keyStart
            NameEnd    = $keyEnd
            ValueStart = $valueStart
            ValueEnd   = $valueEnd
        })
        $i = Skip-JsonWhitespace $Text $valueEnd
        if ($i -lt ($End - 1) -and $Text[$i] -eq ',') {
            $i = Skip-JsonWhitespace $Text ($i + 1)
            continue
        }
        break
    }
    if ($i -ne ($End - 1) -or $Text[$i] -ne '}') {
        throw "Объект JSON в позиции $Start имеет неожиданный формат."
    }
    return @($props.ToArray())
}

function Get-JsonArrayElementSpans {
    param([string]$Text, [int]$Start, [int]$End)
    if ($Start -lt 0 -or $End -gt $Text.Length -or $Start -ge $End -or $Text[$Start] -ne '[' -or $Text[$End - 1] -ne ']') {
        throw "Повреждён массив JSON в позиции $Start."
    }
    $items = New-Object System.Collections.ArrayList
    $i = Skip-JsonWhitespace $Text ($Start + 1)
    if ($i -eq ($End - 1)) {
        return @($items.ToArray())
    }
    while ($i -lt ($End - 1)) {
        $valueStart = $i
        $valueEnd = Get-JsonValueEnd $Text $valueStart
        if ($valueEnd -gt ($End - 1)) {
            throw 'Элемент массива JSON выходит за границы массива.'
        }
        [void]$items.Add([pscustomobject]@{ Start = $valueStart; End = $valueEnd })
        $i = Skip-JsonWhitespace $Text $valueEnd
        if ($i -lt ($End - 1) -and $Text[$i] -eq ',') {
            $i = Skip-JsonWhitespace $Text ($i + 1)
            continue
        }
        break
    }
    if ($i -ne ($End - 1) -or $Text[$i] -ne ']') {
        throw "Массив JSON в позиции $Start имеет неожиданный формат."
    }
    return @($items.ToArray())
}

function Get-JsonPropertySpan {
    param([object[]]$Properties, [string]$Name)
    $found = @($Properties | Where-Object { $_.Name -ceq $Name })
    if ($found.Count -eq 0) { return $null }
    if ($found.Count -gt 1) { throw "Ключ '$Name' встречается в объекте JSON несколько раз." }
    return $found[0]
}

function ConvertFrom-JsonStringSpan {
    param([string]$Text, [int]$Start, [int]$End)
    if ($Start -lt 0 -or $End -gt $Text.Length -or $End -le $Start -or $Text[$Start] -ne '"') {
        throw "Ожидалась строка JSON в позиции $Start."
    }
    return [string]($Text.Substring($Start, $End - $Start) | ConvertFrom-Json)
}

function ConvertTo-JsonStringToken {
    param([string]$Value)
    $sb = New-Object System.Text.StringBuilder
    [void]$sb.Append('"')
    foreach ($ch in $Value.ToCharArray()) {
        $code = [int]$ch
        if ($ch -eq '\') {
            [void]$sb.Append('\\')
        } elseif ($ch -eq '"') {
            [void]$sb.Append('\"')
        } elseif ($code -eq 8) {
            [void]$sb.Append('\b')
        } elseif ($code -eq 12) {
            [void]$sb.Append('\f')
        } elseif ($code -eq 10) {
            [void]$sb.Append('\n')
        } elseif ($code -eq 13) {
            [void]$sb.Append('\r')
        } elseif ($code -eq 9) {
            [void]$sb.Append('\t')
        } elseif ($code -lt 32) {
            [void]$sb.Append(('\u{0:x4}' -f $code))
        } else {
            [void]$sb.Append($ch)
        }
    }
    [void]$sb.Append('"')
    return $sb.ToString()
}

function ConvertTo-ComparableJson {
    param([object]$Value)
    return (ConvertTo-Json -InputObject $Value -Depth 32 -Compress)
}

function Get-LineNumberAt {
    param([string]$Text, [int]$Index)
    if ($Text.Length -eq 0) { return 1 }
    $limit = [Math]::Min($Index, $Text.Length - 1)
    $line = 1
    for ($i = 0; $i -lt $limit; $i++) {
        if ([int]$Text[$i] -eq 10) { $line++ }
    }
    return $line
}

# --- Main ---

Write-Title 'rustypad: подготовка записи addons.json по публичному релизу'

if (-not $Version) {
    $cargoToml = Get-Content -Raw -LiteralPath (Join-Path $ProjectRoot 'Cargo.toml')
    if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
        Fail 'Не удалось определить версию из Cargo.toml.'
    }
    $Version = $Matches[1]
}
if ($Version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') {
    Fail "Версия '$Version' должна иметь формат X.Y.Z (как тег релиза vX.Y.Z)."
}
$tag = "v$Version"

if (-not $Repository) {
    $remote = ''
    $previousEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $remote = (& git remote get-url origin 2>$null)
        if ($LASTEXITCODE -ne 0) { $remote = '' }
    } catch {
        $remote = ''
    } finally {
        $ErrorActionPreference = $previousEap
    }
    if ($remote -match 'github\.com[:/]([^/]+/[^/]+?)(\.git)?$') {
        $Repository = $Matches[1]
    }
}
if ($Repository -notmatch '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$') {
    Fail @'
Не удалось определить публичный GitHub-репозиторий.
Сначала создайте публичный репозиторий и привяжите remote origin, либо передайте:
  -Repository "владелец/rustypad"
'@
}
$zipName = "rustypad-$Version-x64.zip"
$shaName = "$zipName.sha256"
$metaName = 'release-metadata.json'
$iconName = 'rustypad-256.png'

$tmp = Join-Path $ProjectRoot ('dist\_entry_tmp_' + [System.Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp -Force | Out-Null
try {
    $ProgressPreference = 'SilentlyContinue'
    try {
        [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12
    } catch { }

    Write-Step "Получение данных релиза $tag из https://github.com/$Repository"
    $headers = @{ 'User-Agent' = 'rustypad-addon-check'; 'Accept' = 'application/vnd.github+json' }
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repository/releases/tags/$tag" -Headers $headers -UseBasicParsing
    } catch {
        Fail @"
Не удалось получить публичный релиз $tag репозитория $Repository.
Проверьте, что репозиторий публичный, тег $tag отправлен, а workflow Release
успешно завершился и создал релиз. Подробности: $($_.Exception.Message)
"@
    }
    if ($release.draft -or $release.prerelease) {
        Fail "Релиз $tag является черновиком или предрелизом; нужен обычный публичный релиз."
    }
    if ($release.tag_name -ne $tag) {
        Fail "Тег релиза ($($release.tag_name)) не совпадает с $tag."
    }
    $authorLogin = $release.author.login
    if ($authorLogin -ne 'github-actions[bot]') {
        Fail "Релиз создан не GitHub Actions (автор: $authorLogin). Нужен релиз, созданный workflow из тега."
    }

    $assetsByName = @{}
    foreach ($asset in $release.assets) { $assetsByName[$asset.name] = $asset }
    $needed = @($zipName, $shaName, $metaName, $iconName)
    foreach ($name in $needed) {
        if (-not $assetsByName.ContainsKey($name)) {
            Fail "В релизе $tag нет обязательного файла $name."
        }
        $asset = $assetsByName[$name]
        if ($asset.uploader.login -ne 'github-actions[bot]') {
            Fail "Файл $name загружен не GitHub Actions (загрузил: $($asset.uploader.login))."
        }
        $expectedUrl = "https://github.com/$Repository/releases/download/$tag/$name"
        if ($asset.browser_download_url -ne $expectedUrl) {
            Fail "Неожиданный адрес файла $name`: $($asset.browser_download_url). Ожидался $expectedUrl."
        }
    }

    Write-Step 'Скачивание метаданных CI и архива для проверки'
    $metaPath = Join-Path $tmp $metaName
    Invoke-WebRequest -Uri $assetsByName[$metaName].browser_download_url -OutFile $metaPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    $meta = Get-Content -Raw -LiteralPath $metaPath | ConvertFrom-Json

    $why = New-Object System.Collections.ArrayList
    if ($meta.origin -ne 'github-actions') { [void]$why.Add('origin не github-actions') }
    if ($meta.repository -ne $Repository) { [void]$why.Add("repository=$($meta.repository)") }
    if ($meta.tag -ne $tag) { [void]$why.Add("tag=$($meta.tag)") }
    if ($meta.version -ne $Version) { [void]$why.Add("version=$($meta.version)") }
    if ($meta.package_file -ne $zipName) { [void]$why.Add("package_file=$($meta.package_file)") }
    if ($meta.commit -notmatch '^[0-9a-f]{40}$') { [void]$why.Add('commit не 40 hex-символов') }
    if ($meta.run_url -notmatch "^https://github\.com/$([regex]::Escape($Repository))/actions/runs/\d+") { [void]$why.Add("run_url=$($meta.run_url)") }
    if ($meta.sha256 -notmatch '^[0-9a-f]{64}$') { [void]$why.Add('sha256 в метаданных не 64 hex-символа') }
    if ([int64]$meta.size -le 0) { [void]$why.Add('size в метаданных <= 0') }
    if ($why.Count -gt 0) {
        Fail ('Метаданные CI не прошли проверку: ' + ($why -join '; '))
    }

    $zipPath = Join-Path $tmp $zipName
    Invoke-WebRequest -Uri $assetsByName[$zipName].browser_download_url -OutFile $zipPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    $zipSize = (Get-Item -LiteralPath $zipPath).Length
    if ($zipSize -ne [int64]$meta.size) {
        Fail "Размер скачанного архива ($zipSize) не совпадает с метаданными CI ($($meta.size))."
    }
    if ($assetsByName[$zipName].size -ne $zipSize) {
        Fail "Размер архива в GitHub Release не совпадает с метаданными CI."
    }
    $actualHash = Get-Sha256Hex $zipPath
    if ($actualHash -ne $meta.sha256) {
        Fail "SHA-256 скачанного архива ($actualHash) не совпадает с метаданными CI ($($meta.sha256))."
    }

    $shaPath = Join-Path $tmp $shaName
    Invoke-WebRequest -Uri $assetsByName[$shaName].browser_download_url -OutFile $shaPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    $shaLine = ((Get-Content -Raw -LiteralPath $shaPath).Trim() -split '\s+')
    if ($shaLine.Count -lt 2 -or $shaLine[0] -ne $actualHash -or $shaLine[1] -ne $zipName) {
        Fail 'Файл .sha256 в релизе не совпадает с контрольной суммой архива.'
    }

    # Check the archive contents too: only the four expected root files
    # (LICENSE, README.md, THIRD_PARTY_NOTICES.md, rustypad.exe), no nested
    # paths, extra/personal files, and rustypad.exe starts with the MZ header.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $expectedZipNames = @('LICENSE', 'README.md', 'THIRD_PARTY_NOTICES.md', 'rustypad.exe') | Sort-Object
    $zip = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
    try {
        $zipEntries = @($zip.Entries)
        $names = @($zipEntries | ForEach-Object { $_.FullName.Replace('\', '/') })
        $exeEntry = $zipEntries | Where-Object { $_.FullName.Replace('\', '/') -eq 'rustypad.exe' } | Select-Object -First 1
        $exeMagic = $null
        if ($exeEntry) {
            $entryStream = $exeEntry.Open()
            try {
                $first = New-Object byte[] 2
                $readBytes = $entryStream.Read($first, 0, 2)
                if ($readBytes -eq 2) { $exeMagic = $first }
            } finally {
                $entryStream.Dispose()
            }
        }
    } finally {
        $zip.Dispose()
    }
    $nestedNames = @($names | Where-Object { $_ -match '[/\\]' })
    if ($nestedNames.Count -gt 0) {
        Fail ('В публичном архиве есть вложенные пути: ' + ($nestedNames -join ', ') + '. Ожидаются только файлы в корне архива.')
    }
    if ($names -notcontains 'rustypad.exe') {
        Fail 'В публичном архиве нет rustypad.exe в корне.'
    }
    $zipDiff = @(Compare-Object -ReferenceObject $expectedZipNames -DifferenceObject ($names | Sort-Object))
    if ($zipDiff.Count -gt 0) {
        $zipDiffText = ($zipDiff | ForEach-Object { "$($_.InputObject) ($($_.SideIndicator))" }) -join ', '
        Fail ('Состав публичного архива не совпадает с ожидаемым (ровно LICENSE, README.md, THIRD_PARTY_NOTICES.md, rustypad.exe). Отличия: ' + $zipDiffText + '; <= ожидался, но отсутствует, => лишний файл.')
    }
    if (-not $exeMagic -or $exeMagic[0] -ne 0x4D -or $exeMagic[1] -ne 0x5A) {
        Fail 'Файл rustypad.exe в публичном архиве не похож на исполняемый файл Windows (нет сигнатуры MZ).'
    }

    $iconPath = Join-Path $tmp $iconName
    Invoke-WebRequest -Uri $assetsByName[$iconName].browser_download_url -OutFile $iconPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    Add-Type -AssemblyName System.Drawing
    try {
        $img = [System.Drawing.Image]::FromFile($iconPath)
        try {
            if ($img.Width -ne 256 -or $img.Height -ne 256) {
                Fail "Иконка в релизе не 256x256 ($($img.Width)x$($img.Height))."
            }
        } finally { $img.Dispose() }
    } catch {
        Fail "Не удалось прочитать иконку из релиза: $($_.Exception.Message)"
    }

    Write-Step 'Формирование обновлённой записи каталога и минимального патча'

    $verifiedZipUrl = [string]$assetsByName[$zipName].browser_download_url
    $verifiedIconUrl = [string]$assetsByName[$iconName].browser_download_url

    if ($UpstreamAddonsPath) {
        if (-not (Test-Path -LiteralPath $UpstreamAddonsPath -PathType Leaf)) {
            Fail "Локальный файл upstream addons.json не найден: $UpstreamAddonsPath"
        }
        Write-WarnLine "addons.json берётся из локального файла (режим офлайн-проверки): $UpstreamAddonsPath"
        $upstreamFullPath = (Resolve-Path -LiteralPath $UpstreamAddonsPath).Path
        $rawBytes = [System.IO.File]::ReadAllBytes($upstreamFullPath)
    } else {
        $upstreamPath = Join-Path $tmp 'upstream-addons.json'
        Invoke-WebRequest -Uri $UpstreamAddonsUrl -OutFile $upstreamPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
        $rawBytes = [System.IO.File]::ReadAllBytes($upstreamPath)
    }
    $raw = [System.Text.Encoding]::UTF8.GetString($rawBytes)

    # Locate the addons array and exactly one rustypad entry object without
    # reserializing the catalog, so unrelated entries stay byte-identical.
    $rustyIndex = -1
    $entryStart = -1
    $entryEnd = -1
    $oldCount = 0
    $entryProps = @()
    try {
        $rootStart = Skip-JsonWhitespace $raw 0
        if ($rootStart -ge $raw.Length -or $raw[$rootStart] -ne '{') {
            throw 'корневой элемент не является объектом JSON'
        }
        $rootEnd = Get-JsonValueEnd $raw $rootStart
        if ($raw.Substring($rootEnd).Trim().Length -ne 0) {
            throw 'после корневого объекта есть лишние данные'
        }
        $rootProps = @(Get-JsonObjectPropertySpans $raw $rootStart $rootEnd)
        $addonsProp = Get-JsonPropertySpan $rootProps 'addons'
        if ($null -eq $addonsProp) { throw 'нет поля addons' }
        if ($raw[$addonsProp.ValueStart] -ne '[') { throw 'поле addons не является массивом' }
        $addonsElements = @(Get-JsonArrayElementSpans $raw $addonsProp.ValueStart $addonsProp.ValueEnd)
        $oldCount = $addonsElements.Count
        if ($oldCount -lt 1) { throw 'список addons пуст' }
        $rustyMatches = New-Object System.Collections.ArrayList
        for ($ei = 0; $ei -lt $oldCount; $ei++) {
            $es = $addonsElements[$ei]
            if ($raw[$es.Start] -ne '{') { throw "элемент addons №$($ei + 1) не является объектом" }
            $elemProps = @(Get-JsonObjectPropertySpans $raw $es.Start $es.End)
            $idProp = Get-JsonPropertySpan $elemProps 'id'
            if ($null -eq $idProp) { continue }
            if ($raw[$idProp.ValueStart] -ne '"') { continue }
            $idValue = ConvertFrom-JsonStringSpan $raw $idProp.ValueStart $idProp.ValueEnd
            if ($idValue -ceq 'rustypad') {
                [void]$rustyMatches.Add([pscustomobject]@{
                    Index = $ei
                    Start = $es.Start
                    End   = $es.End
                    Props = $elemProps
                })
            }
        }
        if ($rustyMatches.Count -eq 0) {
            throw 'в addons.json нет существующей записи с id "rustypad"; скрипт обновляет только уже добавленную запись и не добавляет дубликат'
        }
        if ($rustyMatches.Count -gt 1) {
            throw "в addons.json найдено несколько записей с id `"rustypad`" ($($rustyMatches.Count)); удалите дубликат вручную"
        }
        $rusty = $rustyMatches[0]
        $rustyIndex = $rusty.Index
        $entryStart = $rusty.Start
        $entryEnd = $rusty.End
        $entryProps = @($rusty.Props)
    } catch {
        Fail "addons.json RustyFiles имеет неожиданный формат: $($_.Exception.Message)"
    }

    $oldEntryRaw = $raw.Substring($entryStart, $entryEnd - $entryStart)

    try {
        $upstreamObj = ConvertFrom-Json -InputObject $raw
    } catch {
        Fail "addons.json RustyFiles не является корректным JSON: $($_.Exception.Message)"
    }
    if (@($upstreamObj.addons).Count -ne $oldCount) {
        Fail 'Количество записей addons в разобранном JSON не совпадает с результатом сканера.'
    }

    $oldEntryObj = $null
    $expectedEntry = $null
    $oldVersion = ''
    $replacements = New-Object System.Collections.ArrayList
    $iconUpdated = $false
    $screenshotUpdates = @{}
    $preservedScreenshots = 0
    $actualSize = [int64]$zipSize

    try {
        $oldEntryObj = $oldEntryRaw | ConvertFrom-Json
        $expectedEntry = $oldEntryRaw | ConvertFrom-Json

        $versionProp = Get-JsonPropertySpan $entryProps 'version'
        if ($null -eq $versionProp) { throw 'нет поля version' }
        if ($raw[$versionProp.ValueStart] -ne '"') { throw 'поле version не является строкой' }
        $oldVersion = ConvertFrom-JsonStringSpan $raw $versionProp.ValueStart $versionProp.ValueEnd
        if (-not $oldVersion) { throw 'поле version пустое' }

        $filesProp = Get-JsonPropertySpan $entryProps 'files'
        if ($null -eq $filesProp) { throw 'нет поля files' }
        if ($raw[$filesProp.ValueStart] -ne '{') { throw 'поле files не является объектом' }
        $filesProps = @(Get-JsonObjectPropertySpans $raw $filesProp.ValueStart $filesProp.ValueEnd)
        $x64Prop = Get-JsonPropertySpan $filesProps 'x64'
        if ($null -eq $x64Prop) { throw 'нет поля files.x64' }
        if ($raw[$x64Prop.ValueStart] -ne '{') { throw 'поле files.x64 не является объектом' }
        $x64Props = @(Get-JsonObjectPropertySpans $raw $x64Prop.ValueStart $x64Prop.ValueEnd)

        $urlProp = Get-JsonPropertySpan $x64Props 'url'
        if ($null -eq $urlProp -or $raw[$urlProp.ValueStart] -ne '"') { throw 'нет строкового поля files.x64.url' }
        $shaProp = Get-JsonPropertySpan $x64Props 'sha256'
        if ($null -eq $shaProp -or $raw[$shaProp.ValueStart] -ne '"') { throw 'нет строкового поля files.x64.sha256' }
        $sizeProp = Get-JsonPropertySpan $x64Props 'size'
        if ($null -eq $sizeProp) { throw 'нет поля files.x64.size' }
        $oldSizeToken = $raw.Substring($sizeProp.ValueStart, $sizeProp.ValueEnd - $sizeProp.ValueStart)
        if ($oldSizeToken -notmatch '^[0-9]+$') { throw 'поле files.x64.size не является целым числом JSON' }

        # Published 0.1.0 and 0.1.1 do not understand --uninstall.
        $undo = Get-JsonPropertySpan $entryProps 'uninstall'
        if ([version]$Version -gt [version]'0.1.1') {
            if ($null -eq $undo) {
                if (-not $LegacyRemovalReviewed) {
                    throw 'Review legacy removal with the maintainer first: older hosts pass new catalog arguments to old installations. See docs/INTEGRATION.md.'
                }
                $indent = [regex]::Match($raw.Substring(0, $versionProp.NameStart), '(?:\r?\n)?[ \t]*\z').Value
                $tail = $entryProps[-1].ValueEnd
                $insert = ',' + $indent + '"uninstall": "--uninstall"' + $raw.Substring($tail, $entryEnd - $tail)
                [void]$replacements.Add([pscustomobject]@{ Start = $tail; End = $entryEnd; Text = $insert })
                $expectedEntry | Add-Member -NotePropertyName uninstall -NotePropertyValue '--uninstall'
            } elseif ($oldEntryObj.uninstall -cne '--uninstall') {
                throw 'Unexpected uninstall argument in the upstream entry.'
            }
        } elseif ($null -ne $undo) {
            throw 'Cannot give a legacy version an uninstall argument.'
        }

        # Update the version-dependent value tokens in place.
        $newVersionToken = ConvertTo-JsonStringToken $Version
        $oldVersionToken = $raw.Substring($versionProp.ValueStart, $versionProp.ValueEnd - $versionProp.ValueStart)
        if ($oldVersionToken -cne $newVersionToken) {
            [void]$replacements.Add([pscustomobject]@{ Start = $versionProp.ValueStart; End = $versionProp.ValueEnd; Text = $newVersionToken })
        }
        $expectedEntry.version = $Version

        $newUrlToken = ConvertTo-JsonStringToken $verifiedZipUrl
        $oldUrlToken = $raw.Substring($urlProp.ValueStart, $urlProp.ValueEnd - $urlProp.ValueStart)
        if ($oldUrlToken -cne $newUrlToken) {
            [void]$replacements.Add([pscustomobject]@{ Start = $urlProp.ValueStart; End = $urlProp.ValueEnd; Text = $newUrlToken })
        }
        $expectedEntry.files.x64.url = $verifiedZipUrl

        $newShaToken = ConvertTo-JsonStringToken $actualHash
        $oldShaToken = $raw.Substring($shaProp.ValueStart, $shaProp.ValueEnd - $shaProp.ValueStart)
        if ($oldShaToken -cne $newShaToken) {
            [void]$replacements.Add([pscustomobject]@{ Start = $shaProp.ValueStart; End = $shaProp.ValueEnd; Text = $newShaToken })
        }
        $expectedEntry.files.x64.sha256 = $actualHash

        $newSizeToken = [string]$actualSize
        if ($oldSizeToken -cne $newSizeToken) {
            [void]$replacements.Add([pscustomobject]@{ Start = $sizeProp.ValueStart; End = $sizeProp.ValueEnd; Text = $newSizeToken })
        }
        $expectedEntry.files.x64.size = $actualSize

        $iconProp = Get-JsonPropertySpan $entryProps 'icon'
        if ($null -ne $iconProp) {
            if ($raw[$iconProp.ValueStart] -ne '"') {
                Write-WarnLine 'Поле icon в записи rustypad не является строкой; поле icon не изменено.'
            } else {
                $oldIcon = ConvertFrom-JsonStringSpan $raw $iconProp.ValueStart $iconProp.ValueEnd
                $iconPattern = '^https://github\.com/' + [regex]::Escape($Repository) + '/releases/download/v[^/]+/rustypad-256\.png$'
                if ($oldIcon -cmatch $iconPattern) {
                    $newIconToken = ConvertTo-JsonStringToken $verifiedIconUrl
                    $oldIconToken = $raw.Substring($iconProp.ValueStart, $iconProp.ValueEnd - $iconProp.ValueStart)
                    if ($oldIconToken -cne $newIconToken) {
                        [void]$replacements.Add([pscustomobject]@{ Start = $iconProp.ValueStart; End = $iconProp.ValueEnd; Text = $newIconToken })
                    }
                    $expectedEntry.icon = $verifiedIconUrl
                    $iconUpdated = $true
                } else {
                    Write-WarnLine "Ссылка icon не указывает на релиз этого репозитория (releases/download/v.../rustypad-256.png); поле icon оставлено без изменений."
                }
            }
        }

        $screenshotsProp = Get-JsonPropertySpan $entryProps 'screenshots'
        if ($null -ne $screenshotsProp) {
            if ($raw[$screenshotsProp.ValueStart] -ne '[') {
                Write-WarnLine 'Поле screenshots в записи rustypad не является массивом; поле screenshots не изменено.'
            } else {
                $shotSpans = @(Get-JsonArrayElementSpans $raw $screenshotsProp.ValueStart $screenshotsProp.ValueEnd)
                $shotPattern = '^https://raw\.githubusercontent\.com/' + [regex]::Escape($Repository) + '/v' + [regex]::Escape($oldVersion) + '/(.+)$'
                for ($si = 0; $si -lt $shotSpans.Count; $si++) {
                    $ss = $shotSpans[$si]
                    if ($raw[$ss.Start] -ne '"') { $preservedScreenshots++; continue }
                    $shotUrl = ConvertFrom-JsonStringSpan $raw $ss.Start $ss.End
                    if ($shotUrl -cmatch $shotPattern) {
                        $suffix = $Matches[1]
                        $newShotUrl = "https://raw.githubusercontent.com/$Repository/v$Version/$suffix"
                        $newShotToken = ConvertTo-JsonStringToken $newShotUrl
                        $oldShotToken = $raw.Substring($ss.Start, $ss.End - $ss.Start)
                        if ($oldShotToken -cne $newShotToken) {
                            [void]$replacements.Add([pscustomobject]@{ Start = $ss.Start; End = $ss.End; Text = $newShotToken })
                        }
                        $expectedEntry.screenshots[$si] = $newShotUrl
                        $screenshotUpdates[$si] = $newShotUrl
                    } else {
                        $preservedScreenshots++
                    }
                }
            }
        }
    } catch {
        Fail "Не удалось подготовить обновление существующей записи rustypad: $($_.Exception.Message)"
    }

    if ($replacements.Count -eq 0) {
        Fail 'Запись rustypad в addons.json уже совпадает с проверенным релизом; изменения не требуются.'
    }

    $ordered = @($replacements | Sort-Object -Property Start -Descending)
    $newEntryRaw = $oldEntryRaw
    $previousStart = [int]::MaxValue
    foreach ($r in $ordered) {
        if ($r.Start -lt $entryStart -or $r.End -gt $entryEnd -or $r.End -le $r.Start) {
            Fail 'Внутренняя ошибка: замена оказалась вне записи rustypad.'
        }
        if ($r.End -gt $previousStart) {
            Fail 'Внутренняя ошибка: пересекающиеся замены в записи rustypad.'
        }
        $previousStart = $r.Start
        $relStart = $r.Start - $entryStart
        $relEnd = $r.End - $entryStart
        $newEntryRaw = $newEntryRaw.Substring(0, $relStart) + $r.Text + $newEntryRaw.Substring($relEnd)
    }
    if ($newEntryRaw -ceq $oldEntryRaw) {
        Fail 'Запись rustypad уже совпадает с проверенным релизом; изменения не требуются.'
    }

    $prefix = $raw.Substring(0, $entryStart)
    $suffix = $raw.Substring($entryEnd)
    $newRaw = $prefix + $newEntryRaw + $suffix
    $newEntryEnd = $entryStart + $newEntryRaw.Length

    # Only the rustypad entry object span may differ; everything around it must
    # stay byte-identical.
    if (-not [string]::Equals($newRaw.Substring(0, $entryStart), $prefix, [System.StringComparison]::Ordinal)) {
        Fail 'Текст addons.json вне записи rustypad изменился (недопустимо).'
    }
    if (-not [string]::Equals($newRaw.Substring($newEntryEnd), $suffix, [System.StringComparison]::Ordinal)) {
        Fail 'Текст addons.json вне записи rustypad изменился (недопустимо).'
    }
    if (-not [string]::Equals($prefix + $newEntryRaw + $suffix, $newRaw, [System.StringComparison]::Ordinal)) {
        Fail 'Внутренняя ошибка сборки обновлённого addons.json.'
    }

    try {
        $newObj = ConvertFrom-Json -InputObject $newRaw
    } catch {
        Fail "Новый addons.json не является корректным JSON: $($_.Exception.Message)"
    }
    $newCount = @($newObj.addons).Count
    if ($newCount -ne $oldCount) {
        Fail "Количество записей каталога изменилось ($oldCount -> $newCount); ожидается то же количество."
    }
    $newRustyIndexes = @()
    for ($i = 0; $i -lt $newCount; $i++) {
        $idPropNew = $newObj.addons[$i].PSObject.Properties['id']
        if ($null -ne $idPropNew -and $idPropNew.Value -ceq 'rustypad') { $newRustyIndexes += $i }
    }
    if ($newRustyIndexes.Count -ne 1) {
        Fail 'В новом addons.json должна быть ровно одна запись с id rustypad.'
    }
    if ($newRustyIndexes[0] -ne $rustyIndex) {
        Fail 'Позиция записи rustypad в каталоге изменилась (недопустимо).'
    }
    for ($i = 0; $i -lt $oldCount; $i++) {
        if ($i -eq $rustyIndex) { continue }
        if ((ConvertTo-ComparableJson -Value $upstreamObj.addons[$i]) -cne (ConvertTo-ComparableJson -Value $newObj.addons[$i])) {
            Fail "Запись каталога №$($i + 1) (кроме rustypad) изменилась после обновления — это недопустимо."
        }
    }

    try {
        $newEntryObj = $newEntryRaw | ConvertFrom-Json
    } catch {
        Fail "Обновлённая запись rustypad не является корректным JSON: $($_.Exception.Message)"
    }
    if ($newEntryObj.id -cne 'rustypad') {
        Fail 'Обновлённая запись не является записью rustypad.'
    }
    foreach ($field in @('id', 'name', 'license', 'by', 'author', 'experimental', 'source')) {
        $oldField = $oldEntryObj.PSObject.Properties[$field]
        $newField = $newEntryObj.PSObject.Properties[$field]
        if (($null -eq $oldField) -ne ($null -eq $newField)) {
            Fail "Поле $field в записи rustypad было добавлено или удалено (недопустимо)."
        }
        if ($null -ne $oldField) {
            if ((ConvertTo-ComparableJson -Value $oldField.Value) -cne (ConvertTo-ComparableJson -Value $newField.Value)) {
                Fail "Поле $field в записи rustypad изменилось (недопустимо)."
            }
        }
    }
    if ($newEntryObj.version -cne $Version) {
        Fail "Поле version в записи не совпадает с проверенной версией $Version."
    }
    $newSizeProp = $newEntryObj.files.x64.PSObject.Properties['size']
    if ($null -eq $newSizeProp -or $newSizeProp.Value -is [string]) {
        Fail 'Поле files.x64.size должно быть числом JSON.'
    }
    if ([int64]$newSizeProp.Value -ne [int64]$zipSize) {
        Fail 'Размер в записи не совпадает с проверенным архивом.'
    }
    if ($newEntryObj.files.x64.url -cne $verifiedZipUrl) {
        Fail 'URL архива в записи не совпадает с проверенным релизом.'
    }
    if ($newEntryObj.files.x64.sha256 -cne $actualHash) {
        Fail 'SHA-256 в записи не совпадает с проверенным архивом.'
    }
    if ($iconUpdated -and $newEntryObj.icon -cne $verifiedIconUrl) {
        Fail 'Ссылка icon в записи не совпадает с проверенным релизом.'
    }
    foreach ($si in @($screenshotUpdates.Keys)) {
        if ($newEntryObj.screenshots[$si] -cne $screenshotUpdates[$si]) {
            Fail 'Ссылки screenshots в записи не совпадают с ожидаемыми.'
        }
    }
    if ((ConvertTo-ComparableJson -Value $expectedEntry) -cne (ConvertTo-ComparableJson -Value $newEntryObj)) {
        Fail 'Обновлённая запись rustypad отличается от ожидаемой (изменены лишние поля).'
    }

    # Minimal unified patch against upstream addons.json.
    $patchDir = Join-Path $tmp 'patch'
    New-Item -ItemType Directory -Path (Join-Path $patchDir 'a') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $patchDir 'b') -Force | Out-Null
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText((Join-Path $patchDir 'a\addons.json'), $raw, $utf8NoBom)
    [System.IO.File]::WriteAllText((Join-Path $patchDir 'b\addons.json'), $newRaw, $utf8NoBom)
    $patchText = ''
    $gitDiffExit = -1
    $previousEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $patchText = (& git -c core.autocrlf=false -C $patchDir diff --no-index --no-prefix --unified=3 -- a/addons.json b/addons.json 2>$null) -join "`n"
        $gitDiffExit = $LASTEXITCODE
    } catch {
        $patchText = ''
        $gitDiffExit = -1
    } finally {
        $ErrorActionPreference = $previousEap
    }
    if ($gitDiffExit -ne 1 -or -not $patchText.Trim()) {
        Fail 'Не удалось сформировать унифицированный патч addons.json через git diff (изменений нет?).'
    }

    # Every changed line must be inside the rustypad entry (context lines from
    # neighbours are fine and stay unchanged).
    $oldEntryStartLine = Get-LineNumberAt $raw $entryStart
    $oldEntryEndLine = Get-LineNumberAt $raw ($entryEnd - 1)
    $newEntryStartLine = Get-LineNumberAt $newRaw $entryStart
    $newEntryEndLine = Get-LineNumberAt $newRaw ($newEntryEnd - 1)
    $oldLineNum = 0
    $newLineNum = 0
    foreach ($line in ($patchText -split "`n")) {
        if ($line -match '^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@') {
            $oldLineNum = [int]$Matches[1]
            $newLineNum = [int]$Matches[2]
            continue
        }
        if ($line.StartsWith('--- ') -or $line.StartsWith('+++ ') -or $line.StartsWith('diff --git ') -or $line.StartsWith('index ')) {
            continue
        }
        if ($line.StartsWith('-')) {
            if ($oldLineNum -lt $oldEntryStartLine -or $oldLineNum -gt $oldEntryEndLine) {
                Fail "Патч изменяет строку $oldLineNum вне записи rustypad; это недопустимо."
            }
            $oldLineNum++
        } elseif ($line.StartsWith('+')) {
            if ($newLineNum -lt $newEntryStartLine -or $newLineNum -gt $newEntryEndLine) {
                Fail "Патч изменяет строку $newLineNum вне записи rustypad; это недопустимо."
            }
            $newLineNum++
        } elseif ($line.StartsWith(' ')) {
            $oldLineNum++
            $newLineNum++
        }
    }

    # Verify the patch applies cleanly to the upstream bytes and reproduces
    # addons.json.new exactly. Initialize a throwaway Git repository inside
    # $verifyDir, which lives under the project tree: otherwise git apply
    # discovers the enclosing project repository, resolves the patch paths
    # against that repository's root and silently skips the patch.
    $verifyDir = Join-Path $tmp 'verify'
    New-Item -ItemType Directory -Path $verifyDir -Force | Out-Null
    [System.IO.File]::WriteAllBytes((Join-Path $verifyDir 'addons.json'), $rawBytes)
    $gitInitExit = -1
    $gitInitMessages = @()
    $previousEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $gitInitMessages = @(& git -C $verifyDir init --quiet 2>&1 | ForEach-Object { "$_" })
        $gitInitExit = $LASTEXITCODE
    } catch {
        $gitInitMessages += $_.Exception.Message
    } finally {
        $ErrorActionPreference = $previousEap
    }
    if ($gitInitExit -ne 0) {
        Fail ('Не удалось создать временный Git-репозиторий для проверки патча: ' + ($gitInitMessages -join ' '))
    }
    $tmpPatch = Join-Path $tmp 'addons.patch'
    [System.IO.File]::WriteAllText($tmpPatch, $patchText + "`n", $utf8NoBom)
    $applyCheckExit = -1
    $applyExit = -1
    $applyCheckMessages = @()
    $applyMessages = @()
    $previousEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $applyCheckMessages = @(& git -C $verifyDir -c core.autocrlf=false apply --check $tmpPatch 2>&1 | ForEach-Object { "$_" })
        $applyCheckExit = $LASTEXITCODE
        if ($applyCheckExit -eq 0) {
            $applyMessages = @(& git -C $verifyDir -c core.autocrlf=false apply $tmpPatch 2>&1 | ForEach-Object { "$_" })
            $applyExit = $LASTEXITCODE
        }
    } catch {
        $applyCheckMessages += $_.Exception.Message
    } finally {
        $ErrorActionPreference = $previousEap
    }
    if ($applyCheckExit -ne 0) {
        Fail ('Патч не проходит проверку git apply --check: ' + (($applyCheckMessages + $applyMessages) -join ' '))
    }
    if ((($applyCheckMessages + $applyMessages) -join "`n") -match 'Skipped patch') {
        Fail 'Патч пропущен git apply (Skipped patch) вместо применения.'
    }
    if ($applyExit -ne 0) {
        Fail ('Патч не применяется через git apply: ' + ($applyMessages -join ' '))
    }
    $appliedBytes = [System.IO.File]::ReadAllBytes((Join-Path $verifyDir 'addons.json'))
    $appliedText = [System.Text.Encoding]::UTF8.GetString($appliedBytes)
    if (-not [string]::Equals($appliedText, $newRaw, [System.StringComparison]::Ordinal)) {
        Fail 'Результат применения патча не совпадает с addons.json.new байт-в-байт.'
    }

    $dist = Join-Path $ProjectRoot 'dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    $entryPath = Join-Path $dist 'addons-entry.json'
    $newPath = Join-Path $dist 'addons.json.new'
    $patchPath = Join-Path $dist 'addons.patch'
    [System.IO.File]::WriteAllText($entryPath, $newEntryRaw + "`n", $utf8NoBom)
    [System.IO.File]::WriteAllText($newPath, $newRaw, $utf8NoBom)
    [System.IO.File]::WriteAllText($patchPath, $patchText + "`n", $utf8NoBom)

    Write-Host ''
    Write-Host 'Готово. Запись каталога обновлена только из публичного релиза GitHub Actions.' -ForegroundColor Green
    Write-Host "  Запись:  $entryPath"
    Write-Host "  Патч:    $patchPath"
    Write-Host "  Каталог: $newPath"
    Write-Host "  Версия:  $Version (тег $tag)"
    Write-Host "  Архив:   $zipName ($zipSize байт)"
    Write-Host "  SHA-256: $actualHash"
    Write-Host "  CI run:  $($meta.run_url)"
    if (-not $iconUpdated) {
        Write-Host '  Icon:    ссылка оставлена без изменений (не указывала на релиз этого репозитория).' -ForegroundColor Yellow
    }
    if ($preservedScreenshots -gt 0) {
        Write-Host "  Скриншоты: $preservedScreenshots оставлены без изменений (не наш формат raw.githubusercontent.com/$Repository/v.../...)." -ForegroundColor Yellow
    }
    Write-Host ''
    Write-Host 'Дальше: проверьте тестовую установку через настоящий RustyFiles (ручной чек-лист),' -ForegroundColor Yellow
    Write-Host "загрузите $zipName на VirusTotal и укажите новую ссылку в PR." -ForegroundColor Yellow
    Write-Host "Заголовок PR: rustypad in the add-on list is $Version" -ForegroundColor Yellow
    Write-Host 'В PR меняйте только addons.json и следуйте docs\ADDON_SUBMISSION.md.' -ForegroundColor Yellow
} finally {
    if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force }
}
exit 0
