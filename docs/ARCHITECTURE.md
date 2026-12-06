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

The domain layer will not depend on Svelte, Tauri UI state, or an AI provider. Card and spread content are structured data validated before use and identified by stable IDs. SpreadCatalog::from_json parses and validates versioned spread content; SpreadSelectionService ranks eligible spreads deterministically from explicit upper-layer criteria while allowing a user-selected override. Spread positions carry localized semantic guidance and relationships for future interpretation synthesis. Tarot meanings are scoped to explicit tradition profiles and reference source provenance; they remain separate from canonical card identity and deck artwork. The tarot draw uses getrandom OS entropy and rejection-sampled Fisher–Yates selection; orientation uses separate random samples. A saved reading snapshot records the result and version metadata, never an RNG seed. AI cannot change a reading event. A chat is not a reading: a chat may contain multiple persisted reading snapshots. Context is isolated per chat and bounded before any optional provider request. Database migrations must be additive and must not silently discard user data.

## Phase 0 state

The repository has a Tauri entry point, a Svelte desktop shell, a Rust domain model, and an OS-randomized draw service. Draw tests are authored but not executed; Rust compilation is unverified in this environment. SQLite is declared as a dependency but no repository or migration exists. Tradition-scoped knowledge schemas and a validation boundary are present, but the complete knowledge catalog, question analysis, chat persistence, and AI adapters are not implemented.

The frontend uses system font stacks and contains no remote images or runtime network requests.
