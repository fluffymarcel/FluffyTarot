# Wallpaper Attribution and Bundle Audit

**Scope:** the three bundled nature photographs present in the current source
tree. No furry artwork or optional wallpaper pack is included.

| Wallpaper | Creator | Source page | License | Source dimensions / bytes | Runtime dimensions / bytes |
|---|---|---|---|---:|---:|
| In the enchanted forest | Anna.Massini | [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:In_the_enchanted_forest.jpg) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | 4624 × 1942 / 3,317,569 | 1920 × 806 / 790,225 |
| Waterfall in forest | Martin Eklund | [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Waterfall_in_forest.jpg) | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | 3801 × 2455 / 2,800,552 | 1920 × 1240 / 502,152 |
| Lavender field in bloom | Robert Brink | [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Lavender_field_in_bloom.jpg) | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | 3264 × 2448 / 1,447,859 | 1920 × 1440 / 511,934 |

All three original JPEGs are retained unchanged in `assets/wallpapers/source/`.
The app uses aspect-preserving JPEG quality 86 derivatives in
`assets/wallpapers/exports/`; no crop or compositional edit was made. Source
and derivative SHA-256 values and modification notices are recorded in
`assets/wallpapers/manifest.json` and checked by
`python tools/validate-wallpapers.py`.

The human-reviewed contact sheet is
[`assets/wallpapers/review/contact-sheet.jpg`](../assets/wallpapers/review/contact-sheet.jpg).
The first image is a cool-toned bare-tree forest panorama, the second a green
forest waterfall, and the third a purple lavender field. No AI-generated or
AI-modified art is used.

## Attribution surfaces

- Settings → Wallpapers renders an individual expandable `Credits to:` row
  beneath each bundled wallpaper tile and beneath the active large preview.
- Settings → Credits renders the same manifest-backed disclosure for every
  bundled wallpaper, with the details expanded.
- The disclosure includes title, creator, Commons source, original file,
  license, derivative notice, and a courtesy note for CC0 works. External URLs
  use the existing safe external-link component. The lavender creator's
  metadata profile is HTTP-only, so the clickable creator name uses the HTTPS
  Commons source page instead.
- `CREDITS.md` includes all three attribution/license notices for distribution.

## Import and selection

The source now accepts PNG, JPEG, and WebP personal images up to 12 MB, checks
file signatures, browser-decodes and checks dimensions, stores bytes as blobs
in IndexedDB, restores saved selection from the appearance preference, and
supports preview, apply, remove, fit, position, overlay, opacity, blur, and
restore-default controls. User images display `Credits to: User-provided
image` unless optional creator metadata is supplied. Source inspection and
static checks do not establish restart persistence or UI behavior at runtime.

## Outstanding qualification

Only three wallpapers are bundled; seven researched candidate files were not
acquired after Wikimedia Commons returned HTTP 429. No furry illustration is
cleared. The three JPEG derivatives contribute 1,804,311 bytes to the built
frontend. The current Windows release executable is 28,920,320 bytes; a local
portable ZIP with that executable, `PORTABLE_README.txt`, and `CREDITS.md` is
18,640,327 bytes, below the 200,000,000-byte limit. The extracted executable
hash matched the build output. A Linux AppImage is not available from this
Windows workspace, so its package size is unverified. The three-image set is
below the requested 10–15 image curation target. No owner runtime acceptance
was performed.
