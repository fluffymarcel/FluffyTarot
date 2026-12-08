param(
    [Parameter(Mandatory = $true)]
    [string]$OutputDirectory,

    [string]$CwebpExecutable = 'cwebp'
)

$ErrorActionPreference = 'Stop'
$sourceDirectory = Join-Path $PSScriptRoot '..\assets\tarot\heartspun-tarot\source'
$manifestPath = Join-Path $sourceDirectory 'SOURCE_SHA256SUMS.txt'
$sourceFiles = @(Get-ChildItem -LiteralPath $sourceDirectory -Filter '*.jpeg' -File | Sort-Object Name)

if ($sourceFiles.Count -ne 78) {
    throw "Expected exactly 78 source JPEGs; found $($sourceFiles.Count)."
}
if (Test-Path -LiteralPath $OutputDirectory) {
    throw "Output directory already exists; choose a new path to preserve prior benchmark output: $OutputDirectory"
}
$encoder = Get-Command $CwebpExecutable -ErrorAction SilentlyContinue
if (-not $encoder) {
    throw "WebP encoder '$CwebpExecutable' was not found. Install or provide the path to the official libwebp cwebp executable; source files were not modified."
}

Add-Type -AssemblyName System.Drawing
$manifest = @{}
foreach ($line in Get-Content -LiteralPath $manifestPath) {
    if ($line -match '^([0-9A-Fa-f]{64})\s+(\d+)\s+(\d+)\s+(\d+)\s+(\S+)$') {
        $manifest[$Matches[5]] = @{ sha256 = $Matches[1].ToLowerInvariant(); bytes = [long]$Matches[2]; width = [int]$Matches[3]; height = [int]$Matches[4] }
    }
}
if ($manifest.Count -ne 78) { throw "Expected 78 manifest rows; found $($manifest.Count)." }

$versionOutput = (& $encoder.Source -version 2>&1 | Out-String).Trim()
$qualityValues = @(80, 84, 88)
$longSides = @(480, 1200, 2000)
$rows = [System.Collections.Generic.List[object]]::new()
New-Item -ItemType Directory -Path $OutputDirectory | Out-Null

foreach ($source in $sourceFiles) {
    $beforeHash = (Get-FileHash -LiteralPath $source.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    $expected = $manifest[$source.Name]
    if (-not $expected -or $beforeHash -ne $expected.sha256 -or $source.Length -ne $expected.bytes) {
        throw "Source integrity check failed before encoding: $($source.Name)"
    }

    $image = [System.Drawing.Image]::FromFile($source.FullName)
    $width = $image.Width
    $height = $image.Height
    $image.Dispose()
    if ($width -ne $expected.width -or $height -ne $expected.height) {
        throw "Source dimensions differ from the manifest: $($source.Name)"
    }

    foreach ($longSide in $longSides) {
        if ($width -ge $height) {
            $targetWidth = $longSide
            $targetHeight = [int][Math]::Round($height * ($longSide / [double]$width))
        } else {
            $targetHeight = $longSide
            $targetWidth = [int][Math]::Round($width * ($longSide / [double]$height))
        }
        $sizeDirectory = Join-Path $OutputDirectory "$longSide"
        New-Item -ItemType Directory -Path $sizeDirectory -Force | Out-Null

        foreach ($quality in $qualityValues) {
            $name = [IO.Path]::GetFileNameWithoutExtension($source.Name) + "-q$quality.webp"
            $outputPath = Join-Path $sizeDirectory $name
            & $encoder.Source -quiet -m 6 -metadata icc -q $quality -resize $targetWidth $targetHeight $source.FullName -o $outputPath
            if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $outputPath)) {
                throw "cwebp failed for $($source.Name), $longSide px, quality $quality (exit $LASTEXITCODE)."
            }
            $rows.Add([pscustomobject]@{
                card = [IO.Path]::GetFileNameWithoutExtension($source.Name)
                sourceBytes = $source.Length
                longSide = $longSide
                width = $targetWidth
                height = $targetHeight
                quality = $quality
                webpBytes = (Get-Item -LiteralPath $outputPath).Length
                relativePath = "$longSide/$name"
            })
        }
    }

    $afterHash = (Get-FileHash -LiteralPath $source.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($afterHash -ne $beforeHash) { throw "Source changed during the run: $($source.Name)" }
}

$rows | Export-Csv -LiteralPath (Join-Path $OutputDirectory 'results.csv') -NoTypeInformation -Encoding utf8
[pscustomobject]@{
    sourceCount = $sourceFiles.Count
    encoderPath = $encoder.Source
    encoderVersion = $versionOutput
    generatedVariantCount = $rows.Count
    sizes = $longSides
    qualities = $qualityValues
    results = $rows
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $OutputDirectory 'results.json') -Encoding utf8

$contactSheets = @()
foreach ($longSide in $longSides) {
    $html = [System.Text.StringBuilder]::new()
    [void]$html.AppendLine('<!doctype html><html><head><meta charset="utf-8"><title>Heartspun WebP visual comparison</title>')
    [void]$html.AppendLine('<style>body{font:14px Segoe UI,sans-serif;background:#151817;color:#eee;margin:24px}h1{font-size:22px}.card{display:grid;grid-template-columns:repeat(4,minmax(120px,1fr));gap:8px;padding:12px;margin:12px 0;border:1px solid #444}.item{text-align:center}.item img{height:260px;max-width:100%;object-fit:contain}.label{display:block;color:#d7c697;margin:5px}</style></head><body>')
    [void]$html.AppendLine("<h1>${longSide}px WebP comparison — source vs Q80/Q84/Q88</h1><p>Inspect faces, thin lines, gradients, text and symbols at the application card display size. No quality choice is made automatically.</p>")
    foreach ($source in $sourceFiles) {
        $stem = [IO.Path]::GetFileNameWithoutExtension($source.Name)
        $sourceUri = ([Uri]$source.FullName).AbsoluteUri
        [void]$html.AppendLine("<section class='card'><div class='item'><img src='$sourceUri' loading='lazy'><span class='label'>Original</span></div>")
        foreach ($quality in $qualityValues) {
            $relative = "$longSide/$stem-q$quality.webp"
            $variantUri = ([Uri](Join-Path $OutputDirectory $relative)).AbsoluteUri
            [void]$html.AppendLine("<div class='item'><img src='$variantUri' loading='lazy'><span class='label'>${longSide}px · Q$quality</span></div>")
        }
        [void]$html.AppendLine('</section>')
    }
    [void]$html.AppendLine('</body></html>')
    $sheetPath = Join-Path $OutputDirectory "contact-sheet-$longSide.html"
    $html.ToString() | Set-Content -LiteralPath $sheetPath -Encoding utf8
    $contactSheets += $sheetPath
}

Write-Output "Generated $($rows.Count) WebP variants from $($sourceFiles.Count) verified originals."
Write-Output "Encoder: $($encoder.Source) ($versionOutput)"
Write-Output "Contact sheets: $($contactSheets -join ', ')"
