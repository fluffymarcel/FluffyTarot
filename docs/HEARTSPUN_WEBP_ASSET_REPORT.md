# Heartspun WebP Asset Report

Status: Q84/1200 WebP assets are integrated into the application registry. The
source JPEGs remain unchanged. The local Vite bundle and Windows portable
package were rebuilt and measured; Linux AppImage packaging remains pending.

## Asset totals

| Measure | Value |
| --- | ---: |
| Canonical cards | 78 |
| Original source JPEG total | 120,608,045 bytes |
| Production WebP total | 11,163,230 bytes |
| Image data saved | 109,444,815 bytes |
| Image data reduction | 90.7442% |

The saving is the difference between source JPEG bytes and production WebP
bytes. It is separate from the measured package-size change, which also
includes build and application contents.

## Verified local package results

| Artifact | Exact bytes |
| --- | ---: |
| Vite `dist` | 13,636,198 |
| Windows release executable | 27,109,376 |
| Extracted portable directory | 27,129,380 |
| Windows portable ZIP | 16,828,075 |
| Linux AppImage | Not built |

The Vite output contains exactly 78 WebP card assets and no JPEG card copies.
The portable executable hash is
`3E1566610AA454FB38BB323EF33B9D1A6AF070C493C3516D4659B4B7989AD4AD`; the ZIP
hash is `129C36E9007E92B593A533C4B5D5BB06AFDB83B16BEB0F3E2C79D3E9E3E1AA01`.
The ZIP was extracted to a clean temporary acceptance directory, verified,
started through PowerShell `Start-Process`, and left running for owner review.
Owner visual acceptance and Linux packaging remain outstanding.

## Reproducible conversion

- Encoder: official libwebp `cwebp` 1.6.0.
- libsharpyuv: 0.4.2.
- Windows official archive SHA-256: `48886f506b21f62e4661f0f4cbfca19800897c385128e8902542d29a950c93f1`.
- Encoder executable SHA-256: `6a2f5cb5dce71366353ab1d9caf9c636e039f25703acfce1c148eed346f2f72a`.
- Parameters: `-m 6 -metadata icc -q 84 -resize <targetWidth> <targetHeight>`, preserving aspect ratio and limiting the long side to 1200 px.
- Source SHA-256 manifest: `assets/tarot/heartspun-tarot/source/SOURCE_SHA256SUMS.txt`.
- Source manifest SHA-256: `f32f31f1efdbfed43afc85951b566bb040ea147fae8d228c36289bb1cabe59eb`.
- Output manifest: `assets/tarot/heartspun-tarot/exports/WEBP_MANIFEST.json`.
- Output manifest SHA-256: `e4059474a7a03976f92ab415d95f2538f4f99c7de228cca86f1a2f62126124ef`.

The manifest records every card ID, source and output filename, source/output
SHA-256, byte count, output dimensions and quality. The CI workflow downloads
the pinned official encoder, verifies the archive hash, reruns the 702-case
benchmark, and compares all 78 regenerated Q84/1200 hashes with the production
manifest. The local verifier also checks canonical catalog/deck IDs,
permission and attribution fields, source hashes, output hashes, dimensions,
aspect ratios and Vite bundle file formats.

## Rights and attribution scope

The project owner reports oral confirmation from Erin Haldane for FluffyTarrot
app display and technical resizing/recompression, provided artwork content,
composition and colors remain unchanged. The app Credits section names Erin
Haldane and links to her official profile/gallery. The expandable card
disclosure identifies the artist and source. No permission date or written
instrument is claimed. The record does not extend to merchandise,
sublicensing, unrelated reuse or other unconfirmed rights.

## Validation status

- 78 source JPEG hashes match the existing source manifest.
- 78 output WebP hashes and byte sizes match the WebP manifest.
- All 78 selected outputs decoded for the visual comparisons; contact sheets
  were reviewed at display size and enlarged detail examples were inspected.
- Local clean rerun of the pinned encoder reproduced all 78 production Q84
  hashes.
- The dependency-free local source, manifest and distribution verifier passed,
  including a clean encoder rerun that reproduced all 78 production hashes.
- Svelte check passed with zero diagnostics; Vite build passed with an existing
  large JavaScript chunk advisory. Cargo check and all 76 Rust tests passed
  with four existing warnings. The no-bundle Windows Tauri build and portable
  ZIP extraction/hash check passed.
- The Windows package is below the 200,000,000-byte CI gate. CI itself has not
  run; Linux AppImage size is unavailable.
