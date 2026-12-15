# Architecture decisions

## Store profiles independently of the executable

Use the platform's Tauri app-data directory for a versioned profile registry. Each selected profile has its own Tarot history, Yumiko Chat database, and WebView data directory. Keep executable-relative `app-data` as a legacy recovery source and apply each repository's existing SQLite migrations to the recovered copy. Profile recovery changes the active selection only after verified backups and checksums. Local AI retains its existing storage and configuration mechanisms.

## ADR-001: Tauri 2 and a Rust core

**Status:** Accepted for Phase 0.  
**Decision:** Use Tauri 2, Rust stable, Svelte 5, strict TypeScript, Vite and pnpm.  
**Reason:** Matches the cross-platform desktop target and keeps domain and persistence code out of the frontend runtime. It avoids Electron and a Node backend.  
**Trade-offs:** Windows needs the MSVC C++ build tools and WebView2 for development; Linux needs WebKitGTK development packages. Rust is not installed in the current environment, so the desktop app has not been compiled.

## ADR-002: Local SQLite via bundled rusqlite

**Status:** Accepted for implementation in Phase 1.  
**Decision:** Use rusqlite with bundled SQLite behind a Rust persistence boundary.  
**Reason:** Predictable local persistence without relying on system SQLite versions.  
**Trade-offs:** Adds SQLite C compilation to builds; no persistence behavior or migration exists yet.

## ADR-003: Artwork stays permission-gated

**Status:** Accepted.  
**Decision:** Research references are catalogued without copying artwork. Only verified public-domain or expressly licensed assets can ship.  
**Reason:** Public visibility and physical deck purchase do not convey digital redistribution rights.  
**Trade-offs:** The shell has no card or Yumiko art until licenses or commissions are secured.

## ADR-004: The tarot engine owns reading facts

**Status:** Accepted.  
**Decision:** Keep card identity, spread positions, orientation, secure card selection, and structured meanings in the deterministic tarot domain. Optional AI can assist with question understanding or narrative, but cannot choose or modify a drawn card or invent a supported meaning.  
**Reason:** Offline readings remain reliable and reproducible while AI providers stay replaceable.  
**Trade-offs:** Contextual natural-language understanding without a configured provider starts with a narrower deterministic fallback; provider calls need explicit consent and bounded context.

## ADR-005: Chats and readings are separate persisted entities

**Status:** Accepted for the conversation system.  
**Decision:** A chat owns messages and conversation summary; each reading is a distinct structured event that references one chat and may contain immutable question, spread, deck, draw, and interpretation snapshots.  
**Reason:** One conversation can contain multiple readings, historical readings remain reproducible, and context does not leak across chats.  
**Trade-offs:** Persistence needs separate tables/IDs and explicit associations; neither chat nor reading storage is implemented yet.

## ADR-006: Card identity is separate from deck artwork

**Status:** Accepted.  
**Decision:** Canonical card identities contain stable IDs, arcana, suit/rank/order, and localized names. Deck definitions own tradition metadata and card-to-artwork references.  
**Reason:** The same tarot archetype can appear in different decks without coupling its core identity to an image or creator.  
**Trade-offs:** Deck validation must verify a complete 78-card mapping and require a recorded license reference when it declares artwork.

## ADR-007: Spread definitions are versioned content

**Status:** Accepted for Phase 1.  
**Decision:** Keep spread semantics, ordered positions, relationships, selection metadata, and optional layout in a validated, localized content catalog. The deterministic domain selector consumes structured criteria supplied by an upper layer; it does not classify natural-language questions. Explicit user choice overrides recommendations.  
**Reason:** Meaningful reading structure must be inspectable and reproducible while remaining independent from card identities, UI, and AI.  
**Trade-offs:** Historical content versions must be retained so a saved spread ID/version can recover the same position semantics; the catalog and current snapshots do not replace future persistence work.

## ADR-008: Interpretations are tradition-scoped knowledge

**Status:** Accepted for the tarot knowledge foundation.  
**Decision:** Keep researched meanings in versioned tradition profiles, beginning with `rider_waite_smith`, and link each content record to stable card IDs and explicit source metadata. Keep the canonical card model independent of meanings, deck artwork, and later deck overlays.  
**Reason:** A stable card identity can appear in traditions whose imagery and interpretive conventions differ. Provenance must distinguish historical evidence from later conventions and original FURRY ARCANA explanations.  
**Trade-offs:** Content completeness, localization, and tradition-specific validation require a separate knowledge catalog and cannot be inferred from card identity alone.

## ADR-006: Card identity is separate from deck artwork

**Status:** Accepted.  
**Decision:** Canonical card identities contain stable IDs, arcana, suit/rank/order, and localized names. Deck definitions own tradition metadata and card-to-artwork references.  
**Reason:** The same tarot archetype can appear in different decks without coupling its core identity to an image or creator.  
**Trade-offs:** Deck validation must verify a complete 78-card mapping and require a recorded license reference when it declares artwork.

## ADR-009: Local interpretation consumes immutable draw snapshots

**Status:** Accepted for Task 007 implementation; compilation and tests remain unverified.
**Decision:** Keep question classification, spread capacity orchestration, knowledge retrieval, and structured interpretation in pure Rust domain services. Interpret only the saved card IDs, orientations, positions, and exact deck/spread versions; do not expose RNG, redraw, persistence, UI, or AI dependencies to this core.
**Reason:** Offline readings remain deterministic and reopenable, while missing content and uncertainty stay explicit and every interpretation can point to its knowledge and spread evidence.
**Trade-offs:** Phrase-based EN/RU/UK classification is intentionally limited and may ask for clarification. Task 008 connects the domain result to Tauri and Svelte, but it is not persisted and has not been compiled or manually verified.

## ADR-010: The first reading workflow is session-scoped

**Status:** Accepted for Task 008 implementation; verification remains pending.
**Decision:** Expose the local reading services through a small Tauri command boundary and keep the active draw in a bounded process-memory cache. The Svelte flow stores the authoritative snapshot before requesting interpretation; retries and locale changes use that same snapshot.
**Reason:** This delivers a complete offline reading path without inventing a second storage mechanism or changing the existing secure draw and interpretation contracts.
**Trade-offs:** This records the initial Task 008 boundary. Task 009 subsequently added durable reading history and Task 009A hardened recovery and idempotency; chats remain separate work. Commands and UI have not been compiled or manually verified.

## ADR-011: Visual deck choice is metadata separate from RWS interpretation

**Status:** Accepted; the Task 010A baseline compiled, while Task 010B artwork integration is statically checked but not compiled or manually verified.
**Decision:** Keep the canonical interpretation tradition fixed to Rider–Waite–Smith. Store a visual deck ID/version alongside each new reading snapshot, independently of the existing interpretation deck ID/version. Persist the current preference locally in the frontend and validate it against the supported visual-deck IDs. Older snapshots without visual-deck metadata migrate to the legacy Heartspun visual default, version 1, without changing their card draw or interpretation.
**Reason:** Card appearance must not change card identity, draw randomness, orientation, spread positions or interpretation. Saved readings retain their original appearance metadata while the current preference affects future readings only.
**Trade-offs:** No SQLite settings store existed, so the non-sensitive preference uses browser local storage. Heartspun remains the default 78-card image set. The original CSS cyberpunk frame is a separate saved visual style over the same unchanged Heartspun images; Classic RWS remains disabled until a complete verified local mapping is installed. Unknown or missing historical artwork falls back to neutral card presentation.

## ADR-012: Heartspun permission is recorded with explicit project scope

**Status:** Permission scope remains accepted from the project owner's report; the image-overlay implementation was superseded by ADR-013.
**Decision:** Record the 78 card assets as `permission_granted` only for in-app display, the public project repository, and application releases with attribution. Leave commercial redistribution unspecified and do not infer merchandise, sublicensing, standalone asset-pack or unrelated use rights.
**Reason:** The owner reports that Erin Haldane personally granted this project permission for all 78 illustrations and those distribution contexts. Separating authorized uses from commercial status prevents the asset gate from requiring or implying broader commercial rights.
**Trade-offs:** This is an owner-reported permission record, not a public license or a substitute for a written instrument. Any expanded use or commercial change requires new permission metadata and review. Task 011 replaced the credited-export overlay with source-identical images and dynamic, default-off author labels; expandable attribution and the public credits page remain. The app icon has separate unresolved rights.

## ADR-013: Appearance preferences remain local and separate from reading snapshots

**Status:** Accepted for the Task 011 source implementation; runtime persistence and visual behavior remain unverified.
**Decision:** Store theme, three custom palette colors, the global optional artwork-author label, and future wallpaper/mascot toggles in one versioned local-storage preference object. Keep this appearance state independent from the existing visual-deck preference and immutable reading snapshots. New installations default to Lavender Sky and author labels off. Render attribution dynamically from the existing verified asset metadata; production image files contain no added credit overlay.
**Reason:** Personal display preferences must not alter historical card identity or saved reading results. One author-label switch provides consistent opt-in behavior without changing artwork bytes.
**Trade-offs:** Browser local storage is not available when the webview storage is blocked, so the app retains the current-session value only. Wallpaper and mascot collection/discovery are not complete. The custom palette currently chooses foreground colors using a luminance heuristic and has not had contrast or accessibility verification.

## ADR-014: Available visual treatments and AI candidates fail closed

**Status:** Accepted for the Master Fix source implementation; manual UI acceptance remains open.
**Decision:** Register available visual deck/treatment IDs, versions, availability and card-to-image mapping in one frontend registry. Keep Heartspun as default, allow an original CSS cyberpunk frame over unchanged Heartspun card images, and disable Classic RWS until a complete local image set and per-file provenance are verified. Persist the selected style ID/version and snapshot it on new readings. Keep the Local AI Manager visible but offer no install/download/enable control until a model clears size, licensing, runtime, contract and RU/UK quality gates.
**Reason:** A decorative selector or unqualified model would misrepresent product capability. Visual style must not change card identity or interpretation, and Classic Tarot must remain functional without AI.
**Trade-offs:** Cyberpunk is a frame treatment, not 78 unique illustrations or an official game deck. The RWS discovery reference is not a local bundle or a legal conclusion for every jurisdiction. No model weights or inference runtime are shipped; quality evaluation and human owner review are still required before any model becomes available.

## ADR-014 — Local artwork for Cyberpunk 2077 Tarot

The game artwork is a separate visual deck with stable ID `cyberpunk_2077_game` and version 1. Its expected scope is the 38 canonical IDs present in the documented in-game collection. The original neon frame and legacy Heartspun snapshots retain their meaning. User-provided image bytes live in a dedicated IndexedDB store. Only validated filenames and raster files enter the store, and the artwork choice never modifies canonical card identities, Classic interpretation, or SQLite snapshots. Missing images use the existing named fallback. The source distribution includes the inventory and no Cyberpunk images. See [the artwork record](CYBERPUNK_ART.md).

## ADR-015 — Explicit local model service lifecycle

Classic Tarot remains the default. An explicit Start loads verified optional assets into one app-owned llama.cpp process for the profile. Rust owns the authenticated loopback connection, accepts experimental requests for a single immutable draw and validates each result before showing it. The location pointer remains in app data and changes only after a verified copy. Startup does not initialize model storage or load a model. See [the local model service record](LOCAL_AI_SERVICE.md).

The AI data directory now uses the platform's per-user local data path under the Tauri identifier. Windows Portable keeps readings and WebView preferences beside the executable. A versioned AI location record preserves custom roots. The manager verifies and copies an older Portable model and runtime on first access, only commits the new location after verification, and keeps the old assets. CPU remains the supported runtime.

Yumiko AI requires an explicit opt-in. The versioned WebView preference defaults to off for new and upgraded profiles and is independent of the visual companion. Rust starts each session disabled and checks the current authorization for model start and inference. Disabling cancels active inference, stops the owned process, and invalidates work authorized before the change. Asset management remains available through explicit actions. Enabling grants permission to use the existing experimental service after a separate Start.

Yumiko chat shares that service, with a dedicated prompt, bounded turns, and request-specific cancellation. Schema v2 of the separate `yumiko-chat.sqlite3` database assigns the original conversation and every message to the legacy revision ID in one transaction. It retains the message IDs, roles, text, UTC timestamps, reply links, and insertion order. New chat creates a separate conversation. SQLite scopes history and inference context to the conversation ID, and deletion cascades to its messages. The first user message supplies a local title. Switching or closing the panel cancels active generation while the service stays available.

## ADR-016 — Private build-time Cyberpunk artwork

An explicit local Vite build validates the complete canonical inventory and emits the reviewed PNG bytes as static assets in a Git-ignored frontend directory. The private Portable configuration uses an isolated Cargo target. Public builds and CI omit the private set. Older profiles can still render their locally stored artwork in saved readings. The public deck selector counts only verified built-in art. Starting in 0.1.1, public builds bundle the verified WebP exports from the authorized set. The private source PNGs stay outside Git. See [the artwork record](CYBERPUNK_ART.md).

## ADR-017 — Stable update discovery via the release manifest

Desktop clients read the integrity manifest from GitHub’s latest stable release asset URL. Bounded HTTPS requests allow only GitHub release hosts and honor server retry instructions. Manifest schema 1 adds the release build time, official release URL and notes from the matching changelog entry. The 0.1.0 manifest remains readable without a build time or notes.

## ADR-018 — App-shell semantic color tokens

`appearanceStyle` supplies palette-backed `--color-*` properties on `.app-shell`. Shared CSS derives surface, text, accent, border, interaction, status, control, and overlay roles there. Legacy names alias the same values at the shell, and document-root fallback colors remain in place. A role can share a color with another role until component styles migrate. The secondary accent uses the existing Neon override when present and the primary accent otherwise. The theme IDs, preference format, and Custom Palette formulas remain unchanged.

## ADR-019 — Shared typography and layout primitives

Document-root defaults in [the global stylesheet](../src/styles.css) cover font stacks, typography, spacing, control and content dimensions, shape, elevation, focus, and motion. The app shell and all appearance choices inherit these defaults, while palette and focus colors continue to resolve on the app shell. Preferences store the same appearance data as before.

Keep the existing font order to preserve text metrics. Windows can use Segoe UI for body text and Georgia for headings where available. The system UI and generic sans-serif, serif, and monospace families let Windows and Linux use installed faces and per-glyph fallbacks for English, Russian, and Ukrainian. Inter and Cinzel Decorative remain optional local fonts. Actual font selection depends on the WebView and installed fonts. No font is fetched or required.

Global styles and the shell use tokens where the values already match. Component-specific dimensions and effects retain their current values until a bounded migration can verify them. Reduced motion maps all duration tokens to the existing `.01ms` default and retains the global guard for older declarations that still use literal durations. Component-level reduced-motion handling still applies.

## ADR-020 — Resolve appearance mode separately from the theme preference

The existing `fluffytarrot.appearance.v1` record gains an optional-on-read `appearanceMode` field. New profiles and records with a missing or invalid mode use System. A mode change saves the preference through the existing settings path and keeps the selected theme ID and Custom Palette values. The effective scheme and palette are derived and stay out of storage.

The desktop frontend reads the appearance record and the WebView's `prefers-color-scheme: dark` media query before rendering the app shell. A change listener updates the System choice and is removed on unmount. Missing system preference support resolves to Light. Explicit Light and Dark use their chosen scheme. The document advertises the resolved scheme to native controls, with the existing Cyberpunk Neon worktree retaining its scoped dark override.

| Saved theme | Light | Dark |
| --- | --- | --- |
| Lavender Sky | Lavender Sky | Moonlit Ink |
| Moonlit Ink | Lavender Sky | Moonlit Ink |
| Rose Quartz | Rose Quartz | Rose Quartz |
| Forest Oracle | Forest Oracle | Forest Oracle |
| High Contrast | High Contrast | High Contrast |
| Custom | Saved Custom Palette | Saved Custom Palette |
| Cyberpunk Neon (worktree) | Cyberpunk Neon | Cyberpunk Neon |

Lavender Sky and Moonlit Ink are the existing default pair. A stored choice from that pair can display the other palette when System resolves to the opposite scheme. The other palettes have one authored version and keep their existing colors. The token contract and Custom Palette derivation still use the same palette values. Native appearance change events and the pre-mount WebView surface still need platform verification.

## ADR-021 — A light and a dark palette for each theme

Stage 3.2 supersedes the palette mapping in ADR-020. The saved theme ID selects the theme and the resolved scheme selects its variant. The original named palette remains the base for its native scheme. Each alternate is authored with the same color identity, including black and white surfaces with yellow controls for High Contrast. Invalid stored IDs fall back to Lavender Sky. The renderer uses the original palette if its alternate is absent. The resolver shares the existing 33 semantic roles and legacy aliases across the shell and Settings previews.

Custom stores the same three input colors. At render time the background and surface keep their hue as tints toward white or deep neutral when needed for the selected scheme. The accent remains the saved fill. The resolver selects readable label colors and adjusts accent text, focus, control borders, and status colors against the resulting solid surfaces. Borders for general separators can remain subtle. Settings shows both live variants. The underlying values, theme ID, and mode retain their existing storage format.

The integration preserves the registered Cyberpunk Neon preset from main, with its original red fill, cyan text accents, and dark gradients in Dark mode. Light uses the authored teal and magenta palette. The alternate local Neon worktree remains separate. The semantic token contract drives both schemes.

## Deterministic context for optional AI readings

The optional AI adapter builds bounded evidence from the immutable saved draw, its exact spread and the validated local knowledge catalog. It includes only drawn cards, their selected orientation and position evidence, and curated relationships whose endpoints are both drawn. The saved question and explicitly selected focus remain separate from card knowledge. Classic interpretation remains authoritative and independent. Oversized or mismatched evidence is rejected before inference.