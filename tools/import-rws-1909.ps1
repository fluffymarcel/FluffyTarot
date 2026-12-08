param(
  [Parameter(Mandatory = $true)][string]$ArchivePath,
  [string]$RepositoryRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem

$archivePath = (Resolve-Path -LiteralPath $ArchivePath).Path
$base = Join-Path $RepositoryRoot 'assets/tarot/rider-waite-smith'
$sourceRoot = Join-Path $base 'source'
$exportRoot = Join-Path $base 'exports'
$stageRoot = Join-Path (Join-Path $RepositoryRoot 'tmp') ('rws-import-' + [guid]::NewGuid().ToString('N'))
$archiveRoot = Join-Path $stageRoot 'archive/tarot-card-images-1909'
$knowledgePath = Join-Path $RepositoryRoot 'content/knowledge/rider_waite_smith.json'
$catalogPath = Join-Path $RepositoryRoot 'content/asset-catalog.json'

if ((Test-Path -LiteralPath $sourceRoot) -or (Test-Path -LiteralPath $exportRoot)) {
  throw "Refusing to replace existing RWS files: $sourceRoot or $exportRoot already exists."
}

$majorFiles = @(
  '00-TheFool','01-TheMagician','02-TheHighPriestess','03-TheEmpress','04-TheEmperor','05-TheHierophant',
  '06-TheLovers','07-TheChariot','08-Strength','09-TheHermit','10-WheelOfFortune','11-Justice',
  '12-TheHangedMan','13-Death','14-Temperance','15-TheDevil','16-TheTower','17-TheStar','18-TheMoon',
  '19-TheSun','20-Judgement','21-TheWorld'
)
$minorRanks = @('ace','two','three','four','five','six','seven','eight','nine','ten','page','knight','queen','king')
$sourcePage = 'https://tarostarot.com/tarot-card-data'
$artistSource = 'https://www.themorgan.org/exhibitions/online/tarot/13'
$publicDomainMark = 'https://creativecommons.org/publicdomain/mark/1.0/'

function Get-WebPSize([string]$Path) {
  $bytes = [IO.File]::ReadAllBytes($Path)
  if ($bytes.Length -lt 30 -or [Text.Encoding]::ASCII.GetString($bytes, 0, 4) -ne 'RIFF' -or [Text.Encoding]::ASCII.GetString($bytes, 8, 4) -ne 'WEBP') {
    throw "Not a valid WebP file: $Path"
  }
  $offset = 12
  while ($offset + 8 -le $bytes.Length) {
    $chunk = [Text.Encoding]::ASCII.GetString($bytes, $offset, 4)
    $length = [BitConverter]::ToUInt32($bytes, $offset + 4)
    $data = $offset + 8
    if ($chunk -eq 'VP8X' -and $data + 10 -le $bytes.Length) {
      $widthMinusOne = [uint32]$bytes[$data + 4] + ([uint32]$bytes[$data + 5] * 256) + ([uint32]$bytes[$data + 6] * 65536)
      $heightMinusOne = [uint32]$bytes[$data + 7] + ([uint32]$bytes[$data + 8] * 256) + ([uint32]$bytes[$data + 9] * 65536)
      return @{ width = 1 + $widthMinusOne; height = 1 + $heightMinusOne }
    }
    if ($chunk -eq 'VP8L' -and $data + 5 -le $bytes.Length -and $bytes[$data] -eq 0x2f) {
      return @{ width = 1 + $bytes[$data + 1] + (($bytes[$data + 2] -band 0x3f) -shl 8); height = 1 + (($bytes[$data + 2] -shr 6) -band 0x03) + ($bytes[$data + 3] -shl 2) + (($bytes[$data + 4] -band 0x0f) -shl 10) }
    }
    if ($chunk -eq 'VP8 ' -and $data + 10 -le $bytes.Length -and $bytes[$data + 3] -eq 0x9d -and $bytes[$data + 4] -eq 0x01 -and $bytes[$data + 5] -eq 0x2a) {
      return @{ width = ([BitConverter]::ToUInt16($bytes, $data + 6) -band 0x3fff); height = ([BitConverter]::ToUInt16($bytes, $data + 8) -band 0x3fff) }
    }
    $offset = $data + $length + ($length % 2)
  }
  throw "WebP dimensions could not be parsed: $Path"
}

try {
  New-Item -ItemType Directory -Force -Path $stageRoot | Out-Null
  [IO.Compression.ZipFile]::ExtractToDirectory($archivePath, (Join-Path $stageRoot 'archive'))
  $zip = [IO.Compression.ZipFile]::OpenRead($archivePath)
  try {
    $images = @($zip.Entries | Where-Object { $_.FullName -match '^tarot-card-images-1909/[^/]+\.webp$' })
    if ($images.Count -ne 78 -or @($images.FullName | Sort-Object -Unique).Count -ne 78) {
      throw "Archive must contain exactly 78 unique WebP files; found $($images.Count)."
    }
    $licenseEntry = $zip.GetEntry('tarot-card-images-1909/LICENSE.txt')
    if (-not $licenseEntry) { throw 'Archive is missing its image rights and source notice.' }
  } finally { $zip.Dispose() }

  $knowledge = Get-Content -LiteralPath $knowledgePath -Raw | ConvertFrom-Json
  $records = @($knowledge.records)
  $idByName = @{}
  foreach ($record in $records) { $idByName[$record.identity.en] = $record.cardId }
  if ($records.Count -ne 78 -or @($records.cardId | Sort-Object -Unique).Count -ne 78) {
    throw "Canonical knowledge catalog must have 78 unique cards; found $($records.Count)."
  }

  $mapping = @{}
  foreach ($index in 0..21) {
    $filename = $majorFiles[$index] + '.webp'
    $name = switch ($index) {
      0 {'The Fool'} 1 {'The Magician'} 2 {'The High Priestess'} 3 {'The Empress'} 4 {'The Emperor'}
      5 {'The Hierophant'} 6 {'The Lovers'} 7 {'The Chariot'} 8 {'Strength'} 9 {'The Hermit'}
      10 {'Wheel of Fortune'} 11 {'Justice'} 12 {'The Hanged Man'} 13 {'Death'} 14 {'Temperance'}
      15 {'The Devil'} 16 {'The Tower'} 17 {'The Star'} 18 {'The Moon'} 19 {'The Sun'} 20 {'Judgment'} 21 {'The World'}
    }
    $mapping[$filename] = $idByName[$name]
  }
  foreach ($suit in @('Wands','Cups','Swords','Pentacles')) {
    for ($rank = 1; $rank -le 14; $rank++) {
      $rankName = $minorRanks[$rank - 1]
      $name = if ($rank -le 10) { "$(($rankName.Substring(0,1).ToUpperInvariant()) + $rankName.Substring(1)) of $suit" } else { "$(($rankName.Substring(0,1).ToUpperInvariant()) + $rankName.Substring(1)) of $suit" }
      $mapping[('{0}{1:D2}.webp' -f $suit, $rank)] = $idByName[$name]
    }
  }
  if ($mapping.Count -ne 78 -or $mapping.Values -contains $null -or @($mapping.Values | Sort-Object -Unique).Count -ne 78) {
    throw 'Filename to canonical card-ID mapping is incomplete or contains duplicate IDs.'
  }

  $oldCatalogText = Get-Content -LiteralPath $catalogPath -Raw
  $oldCatalog = $oldCatalogText | ConvertFrom-Json
  $oldIds = @($oldCatalog.assets | ForEach-Object id)
  $newAssets = [Collections.Generic.List[object]]::new()
  $manifestRows = [Collections.Generic.List[object]]::new()
  $contactRows = [Collections.Generic.List[string]]::new()
  New-Item -ItemType Directory -Force -Path (Join-Path $stageRoot 'exports') | Out-Null
  $imageIndex = 0

  foreach ($entry in ($images | Sort-Object FullName)) {
    $filename = [IO.Path]::GetFileName($entry.FullName)
    $cardId = $mapping[$filename]
    if (-not $cardId) { throw "No canonical mapping for $filename." }
    $record = $records | Where-Object cardId -eq $cardId | Select-Object -First 1
    $sourceFile = Join-Path $archiveRoot $filename
    $exportFile = Join-Path $stageRoot ("exports/$cardId.webp")
    Copy-Item -LiteralPath $sourceFile -Destination $exportFile
    $sourceHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $sourceFile).Hash.ToLowerInvariant()
    $exportHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $exportFile).Hash.ToLowerInvariant()
    $size = (Get-Item -LiteralPath $sourceFile).Length
    if ($sourceHash -ne $exportHash) { throw "Source/export hash mismatch for $cardId." }
    $dimensions = Get-WebPSize $sourceFile
    if ($dimensions.width -ne 300 -or $dimensions.height -ne 527) { throw "Unexpected dimensions for $cardId`: $($dimensions.width)x$($dimensions.height)." }

    $contributor = [ordered]@{
      role = 'artist'; publicName = 'Pamela Colman Smith'; handle = $null
      platform = '1909 Rider–Waite–Smith deck; Morgan Library & Museum attribution'
      profileUrl = $artistSource; identityStatus = 'verified_from_primary_source'
      notes = 'Illustration credit identified by the 1909 deck source and Morgan Library & Museum exhibition record.'
    }
    $assetId = "rws-1909-card-$cardId"
    $localPath = "assets/tarot/rider-waite-smith/exports/$cardId.webp"
    $sourceUrl = "https://cdn.tarostarot.com/cards/$filename"
    $newAssets.Add([ordered]@{
      id = $assetId; title = "Rider–Waite–Smith 1909 — $($record.identity.en)"; category = 'tarot_card_art'
      description = "1909 public-domain Rider–Waite–Smith illustration by Pamela Colman Smith. Archive scan credited to Holly Voley; Taro's Tarot ZIP adds a black frame. Source image is preserved byte-for-byte in the source directory."
      contributors = @($contributor); originalPublicationUrl = $sourceUrl; discoverySourceUrl = $sourcePage
      creatorProfileUrl = $artistSource; platform = "1909 publication scan archive; Taro's Tarot"
      publishedDate = '1909-12-01'; sfwStatus = 'reviewed_sfw'; humanAuthorshipStatus = 'verified_from_primary_source'
      license = [ordered]@{ status = 'public_domain_verified'; name = 'Public domain — original 1909 artwork'; url = $publicDomainMark; commercialRedistribution = $true; authorizedUses = @('in_app_display','public_github_repository','application_releases'); allowedModifications = @('No crop, recolouring, or image modification. The source WebP is copied byte-for-byte to the runtime export path.'); proofReference = "Archive LICENSE.txt and $sourcePage identify the scans as the original 1909 deck, distinguish the copyrighted 1971 recolouring, and provide the public-domain rationale." }
      permissionStatus = 'approved'; productionStatus = 'approved'; productionEligible = $true
      depictedPartyConsent = 'not_applicable'; potentialUses = @('Local tarot card display','Local Cabinet and reading views','Application release under public-domain status')
      recommendedNextAction = 'Preserve the original archive bytes and keep the source, artist, publication, and public-domain rationale in the manifest and Credits.'
      localAssetPath = $localPath; visibleCredit = 'Credits to: Pamela Colman Smith'
    })
    $manifestRows.Add([ordered]@{
      cardId = $cardId; sourceFilename = $filename; originalSourceUrl = $sourceUrl; archiveUrl = 'https://cdn.tarostarot.com/downloads/tarot-card-images-1909-v1.zip'; sourcePageUrl = $sourcePage
      artist = 'Pamela Colman Smith'; deckAuthor = 'Arthur Edward Waite'; originalPublisher = 'William Rider & Son, London, 1909'; scanAttribution = 'Holly Voley, Wikimedia Commons upload (2008)'
      licenseName = 'Public domain — original 1909 artwork'; licenseUrl = $publicDomainMark; rightsSourceUrl = $sourcePage
      dimensions = [ordered]@{ width = $dimensions.width; height = $dimensions.height }; sourceBytes = $size; sourceSha256 = $sourceHash
      runtimePath = $localPath; runtimeBytes = $size; runtimeSha256 = $exportHash
      derivative = $false; modificationDetails = 'Byte-identical copy only; no derivative, crop, or color change.'
    })
    $sourceEscaped = [Security.SecurityElement]::Escape("source/$filename")
    $nameEscaped = [Security.SecurityElement]::Escape($record.identity.en)
    $column = $imageIndex % 9
    $row = [math]::Floor($imageIndex / 9)
    $x = 12 + $column * 132
    $y = 24 + $row * 181
    $contactRows.Add("<g transform=`"translate($x $y)`"><rect width=`"126`" height=`"178`" rx=`"6`" fill=`"#f7f2ff`" stroke=`"#c6b6df`"/><image href=`"$sourceEscaped`" x=`"21`" y=`"6`" width=`"84`" height=`"148`" preserveAspectRatio=`"xMidYMid meet`"/><text x=`"63`" y=`"170`" text-anchor=`"middle`" font-size=`"8`" fill=`"#211d2d`">$nameEscaped</text></g>")
    $imageIndex++
  }

  if (@($newAssets | Where-Object { $oldIds -contains $_.id }).Count -gt 0) { throw 'RWS asset IDs collide with existing catalog entries.' }
  $allIds = @($oldIds) + @($newAssets | ForEach-Object id)
  if (@($allIds | Sort-Object -Unique).Count -ne $allIds.Count) { throw 'Asset IDs are not unique after merge.' }

  $newAssetLines = @($newAssets | ForEach-Object { '    ' + (ConvertTo-Json -InputObject $_ -Depth 30 -Compress) }) -join ",`r`n"
  $closeAt = $oldCatalogText.LastIndexOf('  ]', [StringComparison]::Ordinal)
  if ($closeAt -lt 0 -or $oldCatalogText.Substring($closeAt) -notmatch '^  \]\s*\}$') { throw 'Could not locate the existing asset array terminator for safe append.' }
  $prefix = $oldCatalogText.Substring(0, $closeAt)
  $lineEnding = if ($oldCatalogText.Contains("`r`n")) { "`r`n" } else { "`n" }
  $separator = if ($oldCatalog.assets.Count -gt 0) { ",$lineEnding" } else { $lineEnding }
  $newCatalogText = $prefix + $separator + $newAssetLines + $lineEnding + $oldCatalogText.Substring($closeAt)
  $validatedCatalog = $newCatalogText | ConvertFrom-Json
  if ($validatedCatalog.assets.Count -ne $oldCatalog.assets.Count + 78) { throw 'Merged asset catalog count is incorrect.' }

  $manifest = [ordered]@{ schemaVersion = 1; deckId = 'rider_waite_smith'; deckVersion = 1; sourceArchive = 'https://cdn.tarostarot.com/downloads/tarot-card-images-1909-v1.zip'; sourcePage = $sourcePage; creator = 'Pamela Colman Smith'; deckAuthor = 'Arthur Edward Waite'; publisher = 'William Rider & Son, London (1909)'; scannerAttribution = 'Holly Voley / Wikimedia Commons'; license = 'Public domain — original 1909 artwork'; sourceLicenseNotice = 'Archive LICENSE.txt'; cards = @($manifestRows) }
  $manifestJson = ConvertTo-Json -InputObject $manifest -Depth 30
  $contactSheet = "<svg xmlns=`"http://www.w3.org/2000/svg`" width=`"1200`" height=`"$(24 + 9 * 181)`" viewBox=`"0 0 1200 $(24 + 9 * 181)`"><rect width=`"1200`" height=`"100%`" fill=`"#eeeaf7`"/><text x=`"16`" y=`"17`" font-family=`"sans-serif`" font-size=`"13`" fill=`"#211d2d`">Rider–Waite–Smith 1909 — 78-card contact sheet</text>$($contactRows -join '')</svg>"

  New-Item -ItemType Directory -Path (Split-Path -Parent $sourceRoot) -Force | Out-Null
  Move-Item -LiteralPath $archiveRoot -Destination $sourceRoot
  Move-Item -LiteralPath (Join-Path $stageRoot 'exports') -Destination $exportRoot
  [IO.File]::WriteAllText((Join-Path $base 'visual-deck-manifest-v1.json'), $manifestJson, [Text.UTF8Encoding]::new($false))
  [IO.File]::WriteAllText((Join-Path $base 'contact-sheet.svg'), $contactSheet, [Text.UTF8Encoding]::new($false))

  $catalogTemp = Join-Path $stageRoot 'asset-catalog.json.tmp'
  [IO.File]::WriteAllText($catalogTemp, $newCatalogText, [Text.UTF8Encoding]::new($false))
  $catalogBackup = Join-Path $stageRoot 'asset-catalog.json.pre-rws'
  [IO.File]::Replace($catalogTemp, $catalogPath, $catalogBackup)
  Write-Output "Imported and registered $($manifestRows.Count) RWS cards; asset catalog now contains $($validatedCatalog.assets.Count) records."
} catch {
  Write-Error $_
  throw
}
