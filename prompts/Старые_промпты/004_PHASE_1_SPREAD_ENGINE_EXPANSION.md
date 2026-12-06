# FURRY ARCANA — TASK 004: EXPAND THE TAROT SPREAD ENGINE

Continue the existing FURRY ARCANA project. Complete the artwork research foundation task first; do not revisit the secure draw implementation except for a demonstrated spread integration incompatibility.

## Objective

Expand the existing validated `SpreadDefinition` foundation into a maintainable, data-driven spread catalog and selection-ready domain service. Preserve the existing stable position IDs and the reading snapshot contract so each drawn card remains bound to the exact position and spread version used for that reading.

## Inspect first

Read `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `src-tauri/src/domain/spreads.rs`, related reading/drawing modules, `content/schemas/spread.schema.json`, and any existing spread data. Inspect current dependency choices before proposing changes. Do not recreate the card/deck model or rewrite working draw behavior.

## Scope

- Define a small, thoughtful initial set of versioned spreads: one-card reflection, three-card timeline or situation, relationship, decision, and a larger classic spread where appropriate.
- Keep all spread identities and position IDs stable, unique, localized, and independent of card identities and interpretation text.
- Add structured selection metadata only where it supports clear user choice (for example card count, complexity, time/attention, topic fit, and short guidance). Avoid pretending a spread diagnoses or predicts outcomes.
- Implement an application/domain service that validates spread definitions and supports deterministic eligibility/filtering from explicit user-selected criteria. Do not add AI-based question interpretation.
- Preserve ordered position assignment and version metadata in snapshots. A reopened reading must retain its original spread and positions.
- Extend JSON Schemas and content examples as needed. Add focused unit tests for valid catalog loading, malformed definitions, duplicate IDs, missing localization, eligibility selection, and snapshot-position compatibility.
- Keep Rust tarot/domain logic independent of Tauri, Svelte, and AI dependencies. Do not add dependencies without a concrete need.

## Constraints

- Do not modify card identity, secure randomness, orientation policy, or reading persistence beyond a demonstrated compatibility need.
- Do not implement AI providers, chat persistence, interpretations, animations, or unrelated UI features.
- Do not run tests or builds without explicit user authorization. Tests may be authored and reported as unexecuted.
- Do not claim compilation or verification without evidence.
- Write all new documentation and prompts in English.

## Completion

Update `docs/ROADMAP.md` to reflect actual code, authored tests, and validation separately. Record any significant architecture decision. Archive this prompt only when the task is complete, then create the next focused prompt for spread presentation and accessible selection UI.

Report files changed, spread definitions and service behavior, validation/error handling, tests authored/executed, environment limitations, and remaining work.
