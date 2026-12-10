# Project roadmap

Last verified roadmap milestone on GitHub main was `0e75d03240db82d1fc313c6c06f653f471978493`.

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun and Rider–Waite–Smith previews both rendered in the Phase F Windows Portable check. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. Model qualification and the AI Manager redesign are postponed. The current model failed experimental grounding. |
| Cyberpunk Tarot | Phase F in progress. The private build pipeline validates and embeds a complete set. The inventory contains 38 IDs and no verified original files. Public installations show 0/38. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | Pending final platform verification and owner acceptance. |

## Current milestone

Verify all 38 original Cyberpunk illustrations individually in a private, build-time asset set. The repository contains research references and no game images. The Steam installation and its archives were located, but no permission or authorized image set for reuse in FluffyTarrot has been established. See the [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) and [artwork record](CYBERPUNK_ART.md).

The 38-file Vite fixture verifies private asset emission and an empty public build. A disposable Windows Portable debug build verified 0/38 in all three locales, installed deck previews, Cabinet rendering and Journal restoration with outbound access blocked.

## Next milestone

Once authorized originals are available, verify a 38/38 Windows Portable build in Settings, Cabinet, ReadingFlow and Journal while offline. Public distribution rights and final platform acceptance are separate release gates.
