# Project roadmap

The 38-card Cyberpunk integration passed [main CI](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48598481678) and [Windows and Linux package verification](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48598592902).

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun Tarot and Rider–Waite–Smith (1909) are separate local visual decks with 78 cards each. Both previews rendered in the Phase F Windows Portable check. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Update checks | Settings offers manual checks and an opt-out startup check for published stable GitHub releases. Users open the official release page to obtain updates. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. The optional model remains experimental. The three localized diagnostics returned weak or empty answers, and the model did not reliably redirect unrelated coding requests. Classic remains the default. |
| Cyberpunk Tarot | All 38 original game illustrations are integrated and verified. The 40 remaining cards retain the named illustration fallback. |
| Visual sprint | Complete on `main` after the 0.1.1 Preview. Two Cyberpunk card skins, the Cyberpunk Neon theme, and five hand-drawn ornament styles. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | [0.1.1 Preview](https://github.com/fluffymarcel/FluffyTarot/releases/tag/v0.1.1) is the current public release on the stable update channel. Windows Portable and all four Linux package builds passed. Linux desktop runtime acceptance remains open. |

## Current milestone

The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records canonical mappings, sources, credits, and both sets of hashes. A Windows desktop test verified Settings previews, all 38 Cabinet faces, reading fallbacks, and Journal restoration with outbound access blocked.

## Next milestone

Open work includes Linux desktop runtime acceptance, persistent Yumiko conversations, and beginner lessons. Model quality remains open.
