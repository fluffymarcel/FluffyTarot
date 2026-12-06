# Next task: Secure tarot draw

Implement secure card selection for the Phase 1 domain model in `src-tauri`.

## Scope

- Accept a validated 78-card catalog, a complete 78-card deck definition, a validated spread, and an explicit orientation policy.
- Draw exactly the spread's positions without replacement using a cryptographically secure random source with unbiased selection.
- Assign upright/reversed orientation during the draw and preserve the result in a validated `ReadingSnapshot`.
- Keep animation and UI state outside the randomization code; do not let a renderer or AI modify the result.
- Select and exactly pin a maintained RNG dependency only after checking its official docs/release source.
- Add focused Rust unit tests for count, unique cards, position mapping, orientation, and invalid inputs. Create tests but do not run them unless explicitly requested.
- Update the roadmap and document any randomization decision.

## Out of scope

Do not implement SQLite persistence/migrations, chat storage, interpretations, question analysis, AI, or frontend reading screens. Do not claim the tarot core is complete.

Read `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and the relevant domain source first. Respect the existing Rust-unavailable and registry-network constraints; check whether those have changed before resolving/installing dependencies. Preserve the offline and deck-art licensing rules.
