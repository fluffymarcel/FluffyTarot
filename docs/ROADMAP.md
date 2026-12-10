# Project roadmap

Last verified baseline on GitHub main was `f13da6eafeadc1df55a006960f324f85f9964484`. GitHub Actions run [48492888665](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48492888665) was still in progress when checked.

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun artwork is installed. The Rider–Waite–Smith domain catalog is complete and its artwork has a separate coverage gate. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. Model qualification and the AI Manager redesign are postponed. The current model failed experimental grounding. |
| Cyberpunk Tarot | Phase F in progress. The inventory contains 38 IDs and no verified original files. Fresh installations show 0/38. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | Pending final platform verification and owner acceptance. |

## Current milestone

Verify all 38 original Cyberpunk illustrations individually in a private, build-time asset set. The repository contains research references and no game images. The Steam installation and its archives were located, but no permission or authorized image set for reuse in FluffyTarrot has been established. See the [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) and [artwork record](CYBERPUNK_ART.md).

## Next milestone

Once authorized originals are available, verify a 38/38 Windows Portable build in Settings, Cabinet, ReadingFlow and Journal while offline. Public distribution rights and final platform acceptance are separate release gates.
