param(
  [Parameter(Mandatory)]
  [string]$OutputDirectory,
  [string]$Executable = 'src-tauri/target/release/furry-arcana.exe'
)

$ErrorActionPreference = 'Stop'
$version = (Get-Content -Raw package.json | ConvertFrom-Json).version
$commit = git rev-parse HEAD
if ($LASTEXITCODE -ne 0) { throw 'Could not determine candidate source commit' }
$exe = Get-Item -LiteralPath $Executable
if ($exe.VersionInfo.ProductVersion -cne $version) { throw 'Unexpected executable version' }
$reader = [IO.BinaryReader]::new([IO.File]::OpenRead($exe.FullName))
try {
  if ($reader.ReadUInt16() -ne 0x5A4D) { throw 'Missing DOS header' }
  $reader.BaseStream.Position = 0x3C
  $reader.BaseStream.Position = $reader.ReadUInt32()
  if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) { throw 'Expected Windows PE x64' }
} finally { $reader.Dispose() }

New-Item -ItemType Directory -Path $OutputDirectory | Out-Null
$stage = New-Item -ItemType Directory -Path (Join-Path $OutputDirectory 'stage')
$file = 'FluffyTarrot-Windows-x64.zip'
$zip = Join-Path $OutputDirectory $file
Copy-Item -LiteralPath $exe.FullName -Destination (Join-Path $stage.FullName 'FluffyTarrot.exe')
Copy-Item -LiteralPath 'PORTABLE_README.txt','CREDITS.md','THIRD_PARTY_NOTICES.md','LICENSE','src-tauri/resources/THIRD_PARTY_LICENSES.txt' -Destination $stage
Compress-Archive -LiteralPath @(Get-ChildItem -LiteralPath $stage.FullName -File | ForEach-Object FullName) -DestinationPath $zip
$archive = [IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $zip).ProviderPath)
try {
  $expected = 'FluffyTarrot.exe','PORTABLE_README.txt','CREDITS.md','THIRD_PARTY_NOTICES.md','LICENSE','THIRD_PARTY_LICENSES.txt'
  if (Compare-Object $expected @($archive.Entries.FullName)) { throw 'Unexpected portable ZIP contents' }
  $entry = $archive.GetEntry('FluffyTarrot.exe').Open()
  try {
    $actual = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($entry))
    if ($actual -ne (Get-FileHash -LiteralPath $exe.FullName).Hash) { throw 'Archived executable differs from the build' }
  } finally { $entry.Dispose() }
} finally { $archive.Dispose() }
Get-ChildItem -LiteralPath $stage.FullName -File | Remove-Item
Remove-Item -LiteralPath $stage.FullName

$manifest = [ordered]@{
  schemaVersion = 1
  version = $version
  builtAt = (Get-Date).ToUniversalTime().ToString('o')
  sourceCommit = $commit
  notes = "Windows x64 Portable refresh for FluffyTarrot 0.1.1 Preview. Yumiko is visible on Archive and A Reading, retains her drag position, and supports all four styles. Cyberpunk 2077 has an opaque dark backdrop and distinct panels. Classic readings work offline, and local Yumiko Chat remains experimental. Linux files attached to the existing Preview are older builds from b780d92ec6a3532db784a1ef551c7c7bfef2694a and were not accepted for this refresh."
  releaseUrl = 'https://github.com/fluffymarcel/FluffyTarrot/releases/tag/v0.1.1'
  packages = @(@{
    file = $file
    format = 'windows-zip'
    version = $version
    bytes = (Get-Item -LiteralPath $zip).Length
    platform = 'windows-x64'
    sha256 = (Get-FileHash -LiteralPath $zip).Hash.ToLowerInvariant()
  })
}
$manifest | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $OutputDirectory 'FluffyTarrot-release-manifest.json') -Encoding utf8NoBOM
