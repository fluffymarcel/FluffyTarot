# Cyberpunk 2077 Tarot artwork

The third Card Artwork option, `cyberpunk_2077_game` version 1, refers to the in-game collection. The legacy `heartspun_cyberpunk` preference still resolves to the Heartspun artwork with its neon frame.

| Collection | Scope |
|---|---|
| Cyberpunk 2077 base game | 22 Major Arcana, including two associated with endings. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Phantom Liberty | Four Kings from Dogtown. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Game update 2.5 | Twelve more Minor Arcana, comprising the Pages, Knights and Queens of all four suits. [Publisher’s patch notes](https://www.cyberpunk.net/en/news/52120/check-out-whats-coming-to-night-city-in-the-edgerunners-2-update-for-cyberpunk-2077/) · [Individual card reference](https://holdtoreset.com/cyberpunk-2077-all-minor-arcana-tarot-card-locations-update-2-5/) |
| Cyberpunk 2077 Tarot Deck & Guidebook | Separate 78-card physical edition with new artwork by Jakub Rebelka. [Publisher’s edition](https://www.penguinrandomhouse.com/books/846088/cyberpunk-2077-tarot-deck-and-guidebook-by-various/9781506750071/) |

The repository contains **0 of 38** in-game images. The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records a dedicated file page, current PNG URL and dimensions for all 38 cards. It also records the largest listed file revision by pixel area. These are community catalog records. Local paths, dimensions, formats, and SHA-256 values are reserved for acquired files and remain blank. The file history lists larger older revisions for all 22 Major Arcana. The current revisions are the largest listed for the four Kings, and each Update 2.5 card has one listed 961 × 1949 PNG. The 40 pip cards remain outside the in-game collection. [Cyberpunk Wiki file metadata](https://cyberpunk.fandom.com/api.php?action=query&format=json&generator=categorymembers&gcmtitle=Category%3ACyberpunk_2077_images_-_Tarot_Cards&gcmlimit=50&prop=imageinfo&iiprop=url%7Csize%7Cmime%7Ctimestamp&iilimit=20)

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

## Rights and acquisition status

- The tabletop Night City Tarot supplement credits CD PROJEKT S.A. for the 22 original Major Arcana illustrations and identifies it in the art copyright notice. The supplied personal-use print instructions cover the supplement. FluffyTarrot still needs app-specific permission. [Night City Tarot copyright](https://rtalsoriangames.com/wp-content/uploads/2021/11/RTG-CPR-DLC-NightCityTarot-v1.2.pdf#page=1) · [Major Arcana origin](https://rtalsoriangames.com/wp-content/uploads/2021/11/RTG-CPR-DLC-NightCityTarot-v1.2.pdf#page=2)
- Game Maker’s Sketchbook and GDC credit Jakub Rebelka for the four Phantom Liberty Kings and identify CD PROJEKT RED as the game developer and publisher. The 12 Update 2.5 artist credits and the file-specific rights for both court-card groups await confirmation. [GDC selection](https://gdconf.com/article/check-out-this-year-s-game-maker-s-sketchbook-selections-at-gdc-2024/) · [Update 2.5 notes](https://www.cyberpunk.net/en/news/52120/check-out-whats-coming-to-night-city-in-the-edgerunners-2-update-for-cyberpunk-2077/)
- All 38 wiki file pages credit CD PROJEKT RED through a shared template and carry a generic copyright and permission label. The label omits the recipient and scope of permission. The inventory records independently supported credits separately from the wiki labels and tracks FluffyTarrot’s authorization independently. [Wiki permission template metadata](https://cyberpunk.fandom.com/api.php?action=query&format=json&formatversion=2&titles=Template%3APermission%7CTemplate%3ACDPR&prop=revisions&rvprop=content&rvslots=main)
- Steam installation metadata and the game directory identify 32 base archives and 25 expansion archives. The filesystem review found no standalone Tarot files in those directories. The archives remain untouched.
- Every row is at `source_identified`. Acquired and visually verified files both total zero. Written authorization totals zero for personal builds, private tester distribution, and public packages. The [permission request](CYBERPUNK_ART_PERMISSION_REQUEST.md) is ready for user approval and remains unsent. The build validator checks that each manifest entry records permission. The maintainer verifies the underlying grant and keeps confidential evidence private. [Published contact and fan-content terms](https://www.cdprojektred.com/en/fan-content)
