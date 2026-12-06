# Architecture decisions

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
