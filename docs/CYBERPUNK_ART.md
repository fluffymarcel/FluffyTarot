# Cyberpunk 2077 Tarot artwork

The third Card Artwork option, `cyberpunk_2077_game` version 1, refers to the in-game collection. The legacy `heartspun_cyberpunk` preference still resolves to the Heartspun artwork with its neon frame.

| Collection | Scope |
|---|---|
| Cyberpunk 2077 base game | 22 Major Arcana, including two associated with endings. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Phantom Liberty | Four Kings from Dogtown. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Game update 2.5 | Twelve more Minor Arcana, comprising the Pages, Knights and Queens of all four suits. [Publisher’s patch notes](https://www.cyberpunk.net/en/news/52120/check-out-whats-coming-to-night-city-in-the-edgerunners-2-update-for-cyberpunk-2077/) · [Individual card reference](https://holdtoreset.com/cyberpunk-2077-all-minor-arcana-tarot-card-locations-update-2-5/) |
| Cyberpunk 2077 Tarot Deck & Guidebook | Separate 78-card physical edition with new artwork by Jakub Rebelka. [Publisher’s edition](https://www.penguinrandomhouse.com/books/846088/cyberpunk-2077-tarot-deck-and-guidebook-by-various/9781506750071/) |

## Acquired game artwork

The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records the original file-page references, creator or publisher credits, and both source and export SHA-256 values. The [production manifest](../assets/tarot/cyberpunk-2077/manifest.json) records the exact game resource paths, named parts, and pixel rectangles. The [38-card contact sheet](../assets/tarot/cyberpunk-2077/CONTACT_SHEET.jpg) shows the reviewed collection in canonical inventory order.

The recorded image host did not serve the original PNGs to this environment. The verified source instead is the installed Cyberpunk 2077 v2.5 UI atlas set, Steam build 26161058. WolvenKit Console 9.1.1 decoded the highest-resolution texture slot, and each card was cropped to the game's own named rectangle. The standard Fool uses the atlas part tarot_fool01BIG. The two other Fool variants and the 40 pip illustrations remain outside this collection. The lossless source PNGs are retained in the maintainer's ignored local artwork directory. The public project keeps the WebP exports, provenance and review contact sheet. The author artwork pixels have no application-added overlays.

The owner confirmed direct permission with CD PROJEKT RED for agreed project use and free public application distribution. The source register records this as owner-confirmed. Confidential correspondence remains outside Git. The 22 base-game cards carry the collection-level CD PROJEKT S.A. credit. The four Phantom Liberty Kings credit Jakub Rebelka (artist) and CD PROJEKT RED (publisher). The Update 2.5 entries retain the publisher reference and indicate that individual artists remain unverified.

The production build validates all 38 WebPs against the manifest and bundles them locally. Settings makes this visual deck selectable after validation. The Card Cabinet shows those 38 cards when this deck is selected. Tarot draws still use the full 78-card interpretation deck, with a named illustration fallback for the 40 cards outside the in-game collection. The Journal restores the saved visual deck ID and version.


## Private Windows Portable build

Place the 38 authorized, individually reviewed PNGs and their `manifest.json` in `private-artwork/cyberpunk/`. The directory, generated frontend and executable are excluded from Git. The manifest has `version: 1` and a `cards` array. Each entry contains `id`, `file` (`<canonical-id>.png`), `width`, `height`, lowercase `sha256`, `source`, `attribution`, `permission` and `verifiedOriginal: true`. Art identity and permission require human verification. The build checks the manifest against the entire inventory and validates each PNG's structure, dimensions and hash. It rejects incomplete sets and duplicate IDs or image bytes.

Run the private build in a dedicated PowerShell session from the repository root.

```powershell
$env:FLUFFYTARROT_PRIVATE_CYBERPUNK = '1'
$env:CARGO_TARGET_DIR = Join-Path (Get-Location) 'private-artwork/cyberpunk-target'
pnpm tauri build --no-bundle --config src-tauri/tauri.windows-private-artwork.conf.json
```

The private executable is written to `private-artwork/cyberpunk-target/release/furry-arcana.exe`. Public builds emit the verified production WebPs. Private mode fails in CI or if directed to a public frontend output directory. Keep the private executable and its assets out of public packages.

The [permission request](CYBERPUNK_ART_PERMISSION_REQUEST.md) remains in the repository as a historical record of the earlier research phase.
