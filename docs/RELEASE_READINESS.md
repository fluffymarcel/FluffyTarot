# Release readiness

## Stabilization 02.2 — Rust and SQLite

Verification ran on Windows on `integration/beta-0.1.2` after `f27a430f086abe7887d40a242be7503f197c3c84`. Cargo reused the existing project target directory. SQLite tests used disposable files. The optional inference fixture used a pre-existing, hash-verified model and runtime as read-only inputs for disposable profiles.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Failed on the existing formatting baseline. Both runs reported 491 hunks across 22 files. No repository-wide reformat was applied. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml` | Passed. Existing `DrawService` warnings cover two private bounds and an unused non-test constructor. |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml` | Passed with 116 tests passed, zero failed, and one intentionally ignored test that requires the public GitHub release asset. |

### Data integrity

- Yumiko v1 fixtures cover migration of the original conversation ID, message IDs, roles, text, timestamps, reply links, and insertion order. Tests exercise create, list, save, loading a different conversation, reopen, deletion and cascade, and checks for cross-conversation references and late replies. An orphaned v1 reply fixture checks rollback of migration DDL and preservation of the original row and schema version.
- The Tarot fixture restores a saved reading from a v1 database and snapshot JSON without `visualDeck`, using the legacy Heartspun fallback. The saved draw and snapshot metadata are checked after v2 opens. Existing tests cover history reservations, duplicate prevention, and invalid or future-schema data.
- The two stores use separate database files. Native dialog and real-profile upgrade checks remain part of desktop acceptance.

### AI lifecycle

- Source review checked the default-off preference and Rust authorization, explicit startup and model/runtime verification, ready-service checks for chat, and invalidation of authorization on disable.
- Chat scopes the request and completed reply by conversation and request IDs. Switching or closing cancels active generation and discards stale UI responses. Closing the dialog leaves persisted history and the shared service available. The assistant save path accepts only a completed reply, so failed or cancelled generation cannot write partial model output.
- The real Windows smoke test used the pinned Qwen3-0.6B Q2_K model and llama.cpp b13043 runtime. It verified startup from installed assets after explicit opt-in, three English diagnostic cases with at least one substantive response, ready-service authorization, cancellation and service shutdown on disable, storage relocation, and rejection of a corrupted disposable model copy. The model remains unqualified for normal readings. Classic deterministic and multilingual corpus tests passed independently. The desktop chat interactions above were reviewed in source.

Desktop playback and UI behavior, Linux runtime, and release-package acceptance remain open.
