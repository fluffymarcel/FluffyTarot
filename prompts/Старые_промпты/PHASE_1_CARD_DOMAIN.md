# Next task: Tarot card domain foundation

Implement the first focused Phase 1 slice in `src-tauri`: the Rust tarot card identity model and complete 78-card inventory.

## Scope

- Define stable card IDs, Major/Minor Arcana, four suits, rank/order, and localized canonical names.
- Represent the 22 Major Arcana and 56 Minor Arcana (14 per suit) using the Rider–Waite–Smith tradition as the initial naming convention.
- Validate uniqueness, count, suit distribution, and required fields before the inventory can be used.
- Keep domain code independent from Tauri commands, Svelte, SQLite, and AI.
- Add focused Rust unit tests for valid inventory and invalid counts, duplicate IDs, and suit/rank inconsistencies. Create tests but do not run them unless explicitly requested.
- Update architecture decisions and roadmap based on actual implementation.

## Out of scope

Do not implement readings, card drawing/randomization, interpretation prose, SQLite persistence, localization UI, artwork, or AI in this task. Do not claim the full tarot core is complete.

Read `AGENTS.md`, `docs/ARCHITECTURE.md`, and `docs/ROADMAP.md` first. Preserve the Phase 0 shell. Report changed files, actual checks performed, and the next narrow task.
