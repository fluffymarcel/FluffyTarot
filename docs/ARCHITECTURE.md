# Architecture

## Selected stack

- Tauri 2 desktop host, Rust stable application layer, Svelte 5 and strict TypeScript UI, Vite, pnpm.
- SQLite persistence through `rusqlite` with the `bundled` feature, so users do not need a system SQLite library.
- Structured local content packs validated against JSON Schemas. Deck data and tarot-domain rules stay independent from interface components.
- Serde provides the Rust domain's JSON-friendly serialization contracts; card identity is separate from deck-specific artwork and tradition metadata.

Initial versions were checked against the official [Tauri 2 prerequisites and project guide](https://v2.tauri.app/start/prerequisites/), upstream release pages for [Tauri 2.13](https://github.com/tauri-apps/tauri/releases), [Vite 8](https://github.com/vitejs/vite/blob/main/packages/vite/package.json), [Svelte](https://github.com/sveltejs/svelte/releases), the official [Svelte Vite plugin 7](https://github.com/sveltejs/vite-plugin-svelte/releases), [Svelte language tools](https://github.com/sveltejs/language-tools/releases), and [TypeScript 6](https://github.com/microsoft/TypeScript/releases), plus [rusqlite 0.43 documentation](https://github.com/rusqlite/rusqlite). Exact direct dependencies are pinned in manifests; the Rust stable channel is intentionally updated by rustup.

## Boundaries

```text
Svelte UI
    -> small Tauri command boundary
        -> Rust application services
            -> question analysis and reading orchestration
            -> Tarot domain and interpretation (authoritative card data/draw)
            -> separate chat and reading session entities
            -> deck / spread content validation
            -> SQLite persistence and migrations
            -> optional replaceable AI adapters (consent-gated)
```

The domain layer does not depend on Svelte, Tauri UI state, or an AI provider. `SpreadCatalog::from_json` parses and validates versioned spread content; selection applies deck-capacity checks. The pure interpretation service consumes a saved snapshot and exact deck/spread inputs. SQLite history is implemented in the application layer with versioned migrations in Tauri app data. Creation request IDs are reserved transactionally before any draw; the snapshot and reservation completion commit together. An unfinished reservation is outcome-unknown and is never automatically redrawn. Cached interpretations are checked against row metadata, canonical deck membership, and the saved snapshot before reuse. Storage startup failure leaves the shell available in degraded mode. See [Reading history persistence](READING_HISTORY_PERSISTENCE.md) for crash, WAL, and recovery limits. AI cannot change a reading event. Database migrations must be additive and must not silently discard user data.

## Current implementation state

The repository has a Tauri entry point with reading and history commands, a localized Svelte reading workflow/history view, a Rust domain model, an OS-randomized draw service, a 78-card RWS knowledge catalog, and a deterministic local interpretation service. Reading history uses additive SQLite schema versions 1 and 2 in Tauri's app-data directory. The persisted draw, visual deck ID/version and exact spread definition are authoritative; visual appearance metadata is independent of the RWS interpretation deck and does not affect selection, orientation, positions, or interpretation. Legacy snapshots without visual metadata restore as the neutral local fallback. Interpretation rows are keyed and checked by locale, engine and knowledge catalog. GitHub Actions runs frontend checks and builds alongside Rust checks and tests. See [Reading history persistence](READING_HISTORY_PERSISTENCE.md) for recovery and backup limits.

General Yumiko chat uses the opt-in local model adapter and a separate `yumiko-chat.sqlite3` file in Tauri's application-data directory. Chat opens this database on demand and restores the selected conversation. The profile stores the selected ID, while SQLite stores conversation metadata and messages. History remains available with inference disabled.

The Local AI Manager requires opt-in and uses a verified CPU runtime on loopback. Explicit consent and completed user-initiated asset installations queue a serialized native start. Restoring saved consent follows the same path. Missing assets stay idle until installed by the user, and disabling consent invalidates queued and active work. Its fixed, localized diagnostics share the inference service and cancellation path with chat and the separate user-triggered experimental reading action. Diagnostic results do not qualify the model for normal readings. Classic works independently. Beginner lessons and runtime verification of the integrated code remain open.

The frontend uses system font stacks and contains no remote images or runtime network requests. Appearance preferences retain the existing storage key. Version 2 enables the mascot once for older profiles because they could not distinguish a default-off value from an explicit opt-out. Subsequent visibility choices are respected, and wheel scale is stored independently of position and AI authorization.
