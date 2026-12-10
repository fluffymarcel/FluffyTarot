# Project roadmap

Last verified implementation baseline on GitHub main was `fe2d8921e6f4966960f7bc997936b1960c01d8f1`. [GitHub Actions passed](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48496526817).

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun and Rider–Waite–Smith previews both rendered in the Phase F Windows Portable check. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. Model qualification and the AI Manager redesign are postponed. The current model failed experimental grounding. |
| Cyberpunk Tarot | Phase F.1 in progress. All 38 file sources are identified. No original files have been acquired or visually verified for FluffyTarrot. Public installations show 0/38. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | Pending final platform verification and owner acceptance. |

## Current milestone

The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records file-page metadata for all 38 cards. The published evidence verifies the collection-level publisher credit for the 22 Major Arcana and artist credit for the four Kings. The 12 Update 2.5 artist credits are pending. The [permission request](CYBERPUNK_ART_PERMISSION_REQUEST.md) is drafted and unsent. Both local-build use and public distribution require written authorization.

The 38-file Vite fixture verifies private asset emission and an empty public build. A disposable Windows Portable debug build verified 0/38 in all three locales, installed deck previews, Cabinet rendering and Journal restoration with outbound access blocked.

## Next milestone

Once authorized originals are available, verify a 38/38 Windows Portable build in Settings, Cabinet, ReadingFlow and Journal while offline. Public distribution rights and final platform acceptance are separate release gates.
