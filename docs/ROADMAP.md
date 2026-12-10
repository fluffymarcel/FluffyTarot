# Project roadmap

Last verified source-register baseline on GitHub main was `61fc97dd0c92baa37bacaf7b94e550816b6e74e6`. The preceding [implementation workflow passed](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48496526817).

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun Tarot and Rider–Waite–Smith (1909) are separate local visual decks with 78 cards each. Both previews rendered in the Phase F Windows Portable check. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Update checks | Settings offers manual checks and an opt-out startup check for published stable GitHub releases. Users open the official release page to obtain updates. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. Model qualification and the AI Manager redesign are postponed. The current model failed experimental grounding. |
| Cyberpunk Tarot | Phase F.2 is blocked on written permission and approved files. All 38 file sources are identified. Acquired originals and visually verified files both total zero. Public installations show 0/38. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | The owner authorized `0.1.0 Preview` on the public stable update channel after CI packaging and integrity verification. Full desktop runtime acceptance remains open. |

## Current milestone

The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records file-page metadata for all 38 cards. The published evidence verifies the collection-level publisher credit for the 22 Major Arcana and artist credit for the four Kings. The 12 Update 2.5 artist credits are pending. The final [permission request](CYBERPUNK_ART_PERMISSION_REQUEST.md) is ready for user approval and remains unsent. The inventory tracks personal builds, private testing, and public packages as separate permission scopes.

The 38-file Vite fixture verifies private asset emission and an empty public build. A disposable Windows Portable debug build verified 0/38 in all three locales, installed deck previews, Cabinet rendering and Journal restoration with outbound access blocked.

## Next milestone

Once authorized originals are available, verify their identity and hashes, create the 38-card contact sheet, and test a 38/38 Windows Portable build in Settings, Cabinet, ReadingFlow and Journal while offline. Public distribution rights and final platform acceptance are separate release gates.
