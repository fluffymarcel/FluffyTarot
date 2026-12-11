# Project roadmap

The 38-card Cyberpunk integration passed [main CI](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48598481678) and [Windows and Linux package verification](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48598592902).

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun Tarot and Rider–Waite–Smith (1909) are separate local visual decks with 78 cards each. Both previews rendered in the Phase F Windows Portable check. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Update checks | Settings offers manual checks and an opt-out startup check for published stable GitHub releases. Users open the official release page to obtain updates. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. Model qualification and the AI Manager redesign are postponed. The current model failed experimental grounding. |
| Cyberpunk Tarot | All 38 original game illustrations are integrated and verified. The 40 remaining cards retain the named illustration fallback. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | The `0.1.1 Preview` carries the 38-card deck to the stable update channel after packaging and integrity verification. Full desktop runtime acceptance remains open. |

## Current milestone

The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records canonical mappings, sources, credits, and both sets of hashes. A Windows desktop test verified Settings previews, all 38 Cabinet faces, reading fallbacks, and Journal restoration with outbound access blocked.

## Next milestone

Phase F.4 has added the Cyberpunk Neon application theme and two selectable Cyberpunk Tarot card skins alongside the generic frame. Five hand-drawn ornament sets are available alongside the original styles. Settings now runs three fixed, localized Tarot diagnostics. The installed model returned empty or weak answers and did not reliably redirect the unrelated coding request. It remains experimental.
