# Local Reading Flow Integration

## Scope

The user-facing reading flow connects Rust card, deck, spread, drawing, question-analysis, interpretation, and history services to the Svelte shell through Tauri commands. Content is local. No AI provider, account, or network service is required. Reading history uses versioned SQLite migrations under Tauri app data.

## Command boundary

`src-tauri/src/application/reading_flow.rs` loads and validates the bundled foundation deck, spread catalog, source IDs, and RWS knowledge catalog. `lib.rs` manages that service and registers these commands:

| Command | Responsibility |
| --- | --- |
| `analyze_question` | Validate and classify the original question in the requested locale; return context, risk flags, confidence, and any clarification. |
| `get_card_catalog` | Return the canonical stable card identities and localized names used to display saved cards, including when meaning content is incomplete. |
| `get_spread_catalog` | Return the existing versioned seven-spread catalog with all localizations. |
| `recommend_spreads` | Reclassify on the Rust side and rank existing spreads from generated category tags and optional hard preferences. |
| `create_reading` | Revalidate input and reserve the durable request ID before drawing; persist the exact snapshot and mark the reservation complete atomically. |
| `restore_reading_state` | Load and validate persisted analysis, snapshot, canonical deck membership, and exact spread; pending in-memory draws exist only for same-snapshot save retry. |
| `interpret_snapshot` | Require equality with the stored snapshot and validate row metadata, deck membership, spread mapping, and interpretation metadata before reuse. |
| `list_reading_history`, `list_unknown_reading_reservations`, `rename_reading`, `delete_reading` | List newest first and expose outcome-unknown reservations; update display metadata and delete only the selected reading transactionally. |
| `get_history_storage_status` | Report localized storage-unavailable or unsupported-future-schema state without preventing the app shell from starting. |

The frontend uses Tauri's built-in invoke bridge. Request IDs are SQLite reservations, not RNG seeds and cannot select cards. Only the process that successfully reserves an ID may draw. A reservation without a committed snapshot has unknown outcome; that ID will never draw again. Starting a new reading creates a new request ID. A crash after drawing but before commit can lose the draw; exactly-once completion across that crash window is not claimed.

## Frontend flow

`App.svelte` keeps `ReadingFlow.svelte` mounted while navigation changes so its question and snapshot are not discarded by section navigation. Smaller components handle question entry, spread review, position cards, and the result. The result uses a neutral typographic card face because the bundled foundation deck has no production artwork. `AssetAttribution.svelte` and its production license gate remain unchanged.

The stages are question entry, analysis/clarification, spread choice, confirmation, drawing, interpretation, reading, incomplete content, restoration failure, reservation uncertainty, and operation failure. Restoration errors render without a reading session, retain the history ID and available question/spread context, and return to History without drawing. The frontend never generates card IDs or orientations. A draw result is stored in component state before interpretation begins. On interpretation failure, retry uses that same snapshot.

English, Russian, and Ukrainian strings cover the full reading flow. Spread and knowledge content are selected only in the chosen locale; missing localized knowledge becomes an explicit incomplete result rather than an English fallback. Safety notices come from the Rust result.

## Persistence and limitations

SQLite history is authoritative after persistence. The Reading Journal reopens the exact snapshot and current-version interpretation. Failed initial saves remain in memory for same-snapshot retry; after restart, a reservation left `reserved` is outcome-unknown and is never reclaimed or redrawn. The UI labels it as uncertain and offers a separate new-reading action; it does not offer same-ID replay. If drawing completed but its snapshot transaction did not commit, that draw may be lost and cannot be restored. A completed request returns its saved reading without drawing. Deletion commits transactionally and the UI refreshes from SQLite; stale success and error responses from older locale refreshes are discarded. If storage is unavailable or belongs to a newer app version, the shell remains available in degraded mode, displays a localized message, and disables history/drawing. Chat association is not implemented. Compilation and UI scenarios remain unverified.

The current task does not change the 78 knowledge records, spread definitions, or drawing algorithm. It adds no provider, network request, generated artwork, or dependency. Focused Rust repository regression tests are authored but not executed. UI regression tests were not added because no UI test harness is established. Builds and manual acceptance scenarios have not been run.
