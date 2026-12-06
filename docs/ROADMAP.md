# Roadmap

Check marks mean the code or documentation is present; they do not imply an unrun test or build passed. For secure draw: implementation and test authorship are complete; tests have not been executed and compilation is not verified.

## Phase 0 — Foundation: IN PROGRESS

- [x] Inspect repository: empty workspace; no existing project, Git metadata, or assets found.
- [x] Establish product identity, concise project guidance, architecture/design/privacy docs, and prompt convention.
- [x] Add Tauri 2 / Rust and Svelte 5 / strict TypeScript / Vite / pnpm application shell.
- [x] Define initial schemas and example tarot content records.
- [x] Record targeted artwork research and licensing status; add asset catalog and request template.
- [x] Add README, contribution guide, software license, changelog, and Windows/Linux CI structure.
- [x] Establish initial interface foundation with a truthful unavailable-feature state.
- [ ] Install Rust, generate and commit dependency lockfiles, and perform first platform builds.
- [ ] Validate package/CI commands and review release packaging on Windows and Linux.
- [ ] Review and refine the initial artwork shortlist and rights contacts.

## Phase 1 — Tarot Core: IN PROGRESS

- [x] Add stable IDs and localized EN/RU/UK names for the 22 Major and 56 Minor Arcana.
- [x] Add typed card, deck-independent identity, suit/rank, orientation, spread, drawn-card, and reading snapshot contracts with Serde support.
- [x] Add card catalog, spread, and reading validation rules plus focused Rust unit tests (not run).
- [x] Keep card identities separate from deck tradition/artwork metadata; validate deck card coverage and require an artwork-license reference when artwork is declared.
- [x] Implement OS-randomized Fisher–Yates draw without replacement, independent configurable orientation, and versioned immutable snapshots.
- [x] Author draw, validation, rejection-sampling, and snapshot round-trip unit tests.
- [x] Expand spreads into typed, versioned, EN/RU/UK definitions with per-position semantics, relationships, optional layouts, and catalog validation.
- [x] Add seven initial data-driven spreads and strict JSON loading; deterministic recommendation filters with category/difficulty/time/card-count preferences and explicit user overrides.
- [x] Preserve ordered position mapping and spread versions in draw snapshots; validate historical snapshots against the exact spread version.
- [x] Author spread catalog, validation, recommendation, drawing integration, and snapshot compatibility unit tests (not run). JSON structure and catalog invariants checked with local PowerShell; formal JSON Schema validation not run.
- [ ] Execute secure-draw unit tests and verify Rust compilation when the Rust toolchain and registry are available.
- [ ] Load/validate remaining deck content and connect app-level content packs.
- [ ] Add SQLite repositories and non-destructive migrations for readings/history.
- [ ] Persist reproducible reading snapshots and associate them with chats.

## Phase 2 — Interpretation Engine: IN PROGRESS

- [x] Define tradition-scoped knowledge schemas, provenance records, glossary, and a Rust validation boundary.
- [x] Author all 78 complete Rider-Waite-Smith records in EN/RU/UK, including both orientations and required context lenses; 78/78 records authored and passed the static content/schema-shape audit. Full JSON Schema validation, tests, and builds remain unverified.
- [ ] Complete focused catalog tests; partial Rust validator tests for 78-card completeness, locale rejection, source and relation reference rejection, duplicate records, and serialization are authored but not executed. Run the complete test suite and build in an authorized Rust environment.
- [ ] Add open-ended question analysis, material clarification, position/orientation context, spread synthesis, and practical advice.

## Phase 3 — Interface: NOT STARTED

Implement skippable/reopenable educational onboarding, question setup, explained spread selection, dealing, reading details, card encyclopedia, decks, history, favorites, keyboard behavior, themes, and localization.

## Phase 4 — Yumiko: NOT STARTED

Create a consistent licensed Yumiko character presentation, independent persistent chats, isolated and bounded conversation context, follow-up flows, explanations, and optional consent-gated local/remote AI providers. Keep deterministic offline consultation usable without AI.

## Phase 5 — Artwork and decks: IN PROGRESS

- [x] Establish artwork discovery catalog v2 with contributor roles, creator/source URLs, SFW, license, permission, production, and visible-credit fields; research candidates remain reference-only and no art is approved.
- [x] Add asset, contributor, license, and catalog schemas plus a fail-closed production metadata gate and reusable attribution renderer. JSON parsing and catalog invariants checked; schema validator, UI, build, and tests not run.
- [x] Document attribution policy, licensing workflow, SFW default, tarot-deck research, and photographer role checks; sources reviewed, no legal clearance or creator contact performed.
- [ ] Negotiate licenses or commissions, ship only approved local artwork, document credits, and support distinct deck profiles.

## Phase 6 — Distribution: NOT STARTED

Verify Windows portable ZIP and installer plus Linux AppImage and DEB, document platform dependencies and writable portable data behavior, and publish honest release notes.

## Phase 7 — Polish: NOT STARTED

Complete accessibility and performance review, weak-hardware checks, manual QA, real screenshots, and portfolio presentation.
