# Cyberpunk 2077 Tarot artwork

The third Card Artwork option, `cyberpunk_2077_game` version 1, refers to the in-game collection. The legacy `heartspun_cyberpunk` preference still resolves to the Heartspun artwork with its neon frame.

| Collection | Scope |
|---|---|
| Cyberpunk 2077 base game | 22 Major Arcana, including two associated with endings. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Phantom Liberty | Four Kings from Dogtown. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Game update 2.5 | Twelve more Minor Arcana, comprising the Pages, Knights and Queens of all four suits. [Publisher’s patch notes](https://www.cyberpunk.net/en/news/52120/check-out-whats-coming-to-night-city-in-the-edgerunners-2-update-for-cyberpunk-2077/) · [Individual card reference](https://holdtoreset.com/cyberpunk-2077-all-minor-arcana-tarot-card-locations-update-2-5/) |
| Cyberpunk 2077 Tarot Deck & Guidebook | Separate 78-card physical edition with new artwork by Jakub Rebelka. [Publisher’s edition](https://www.penguinrandomhouse.com/books/846088/cyberpunk-2077-tarot-deck-and-guidebook-by-various/9781506750071/) |

The repository contains **0 of 38** in-game images. All 38 are listed in the [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv), with a separate card reference for each update 2.5 entry. Asset paths, dimensions, formats, and SHA-256 values are blank because the game files have not been acquired for this project. CD PROJEKT RED owns the game content and the project has no documented permission to redistribute these illustrations. Artist credits for the individual files remain unverified. The 40 pip cards are outside the documented game collection and retain their Classic meanings. [CD PROJEKT RED fan content guidelines](https://www.cdprojektred.com/en/fan-content).

Settings has no Cyberpunk file picker. Existing images from older versions stay readable in the local WebView profile. Saved readings retain their deck IDs and use the named fallback when an illustration is absent. The public build shows 0/38 and Unavailable. Artwork is never fetched from the publisher.

## Private Windows Portable build

Place the 38 authorized, individually reviewed PNGs and their `manifest.json` in `private-artwork/cyberpunk/`. The directory, generated frontend and executable are excluded from Git. The manifest has `version: 1` and a `cards` array. Each entry contains `id`, `file` (`<canonical-id>.png`), `width`, `height`, lowercase `sha256`, `source`, `attribution`, `permission` and `verifiedOriginal: true`. Art identity and permission require human verification. The build checks the manifest against the entire inventory and validates each PNG's structure, dimensions and hash. It rejects incomplete sets and duplicate IDs or image bytes.

Run the private build in a dedicated PowerShell session from the repository root.

```powershell
$env:FLUFFYTARROT_PRIVATE_CYBERPUNK = '1'
$env:CARGO_TARGET_DIR = Join-Path (Get-Location) 'private-artwork/cyberpunk-target'
pnpm tauri build --no-bundle --config src-tauri/tauri.windows-private-artwork.conf.json
```

The private executable is written to `private-artwork/cyberpunk-target/release/furry-arcana.exe`. Public builds emit an empty Cyberpunk artwork module. Private mode fails in CI or if directed to a public frontend output directory. Keep the private executable and its assets out of public packages.

The tabletop Night City Tarot supplement credits the 22 original Major Arcana illustrations to CD PROJEKT S.A. Its copyright notice supplies attribution for that collection. The individual artist credits and redistribution permission for this application remain unverified. [Night City Tarot copyright and artwork credit](https://rtalsoriangames.com/wp-content/uploads/2021/11/RTG-CPR-DLC-NightCityTarot-v1.2.pdf#page=1)
