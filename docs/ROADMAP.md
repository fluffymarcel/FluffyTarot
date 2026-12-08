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
- [x] Install Rust, add dependency lockfiles, and verify Rust/frontend checks plus a Windows executable build; Linux packaging remains open.
- [ ] Validate CI commands and Linux release packaging on GitHub; local Windows portable packaging is now verified under Task 014.
- [ ] Review and refine the initial artwork shortlist and rights contacts.

## Phase 1 — Tarot Core: IN PROGRESS

- [x] Add stable IDs and localized EN/RU/UK names for the 22 Major and 56 Minor Arcana.
- [x] Add typed card, deck-independent identity, suit/rank, orientation, spread, drawn-card, and reading snapshot contracts with Serde support.
- [x] Add card catalog, spread, and reading validation rules plus focused Rust unit tests (executed; see Task 010A verification).
- [x] Keep card identities separate from deck tradition/artwork metadata; validate deck card coverage and require an artwork-license reference when artwork is declared.
- [x] Implement OS-randomized Fisher–Yates draw without replacement, independent configurable orientation, and versioned immutable snapshots.
- [x] Author draw, validation, rejection-sampling, and snapshot round-trip unit tests; executed successfully in the 53-test Rust suite.
- [x] Expand spreads into typed, versioned, EN/RU/UK definitions with per-position semantics, relationships, optional layouts, and catalog validation.
- [x] Add seven initial data-driven spreads and strict JSON loading; deterministic recommendation filters with category/difficulty/time/card-count preferences and explicit user overrides.
- [x] Preserve ordered position mapping and spread versions in draw snapshots; validate historical snapshots against the exact spread version.
- [x] Author spread catalog, validation, recommendation, drawing integration, and snapshot compatibility unit tests; Rust tests passed. JSON structure and catalog invariants checked with local PowerShell; formal JSON Schema validation not run.
- [x] Verify Rust compilation and execute the secure-draw and spread unit tests; cargo check passed and the full 53-test suite passed on Windows/MSVC.
- [ ] Load/validate remaining deck content and connect app-level content packs.
- [x] Add additive SQLite schema versions 1 and 2 and an app-data repository for local readings/history; future schema versions are rejected before WAL configuration. Focused migration/recovery unit tests passed; desktop restart behavior remains unverified.
- [x] Persist immutable draw snapshots, original analysis, exact spread definitions, versioned locale-specific interpretations, idempotency keys, and reading metadata. Chat association remains future work.

## Phase 2 — Interpretation Engine: IN PROGRESS

- [x] Define tradition-scoped knowledge schemas, provenance records, glossary, and a Rust validation boundary.
- [x] Author all 78 complete Rider-Waite-Smith records in EN/RU/UK, including both orientations and required context lenses; 78/78 records passed the static content/schema-shape audit. Full JSON Schema validation remains unverified.
- [x] Complete focused catalog test coverage for 78-card completeness, locale rejection, provenance and relation references, duplicates, and serialization; the full Rust test suite passed.
- [x] Document the Task 006 interpretation pipeline, safety boundaries, schemas-in-concept, and manual acceptance scenarios; scenarios are authored but not manually executed.
- [x] Add deterministic EN/RU/UK local question analysis, context and intent cues, clarification/out-of-scope states, risk flags, and spread recommendation orchestration with hard deck-capacity checks.
- [x] Add a pure Rust interpretation service that reads the saved snapshot, validates deck/spread/knowledge versions and mappings, selects localized card/context/orientation content, and resolves supported spread/card relationships with evidence references.
- [x] Add a localized structured result contract, neutral runtime counts, practical reflections, and high-stakes/uncertainty notices; no draw, persistence, UI, or AI dependency is introduced.
- [x] Author focused classifier and interpretation contract unit tests; compilation succeeded and the tests passed in the full Rust suite.
- [ ] Manually execute Task 006 acceptance scenarios after an authorized build; domain tests and all manual scenarios remain unverified.

## Phase 3 — Interface: IN PROGRESS

- [x] Author first local question-to-reading workflow in Svelte with EN/RU/UK question entry, context override, spread review, explicit draw confirmation, result display, and error/retry states.
- [x] Register Tauri commands for analysis, spread catalog/recommendation, secure draw, durable history restoration, interpretation persistence, save retry, metadata rename, and deletion.
- [x] Add a localized Reading Journal with newest-first listing, open, rename, confirmed deletion, empty/loading/error states. Filters are not included.
- [x] Keep interpretation retries and locale changes on the same immutable stored snapshot; no frontend card selection or artwork generation.
- [x] Frontend type checking reported zero errors/warnings, Vite production build passed, Rust cargo check passed, and the 53-test Rust suite passed. Manual UI acceptance remains open.
- [ ] Manually verify history restart restoration, idempotency, deletion, locale-specific interpretation, and local preference persistence in the desktop app.
- [x] Task 009A source hardening authored: SQLite request reservation before draw, outcome-unknown crash handling, row/snapshot/interpretation integrity checks, degraded startup for unsupported schemas, compatibility check before WAL, authoritative deletion with UI refresh, and stale-locale response guards. Seven focused Rust regression tests passed in the later 64-test suite.
- [ ] Task 009A coverage gaps remain: no UI harness exists for restore/degraded-notice tests, and no poisoned-cache deletion regression or end-to-end draw/commit crash test is authored. Manual owner scenarios are documented in `READING_HISTORY_PERSISTENCE.md` and remain unexecuted.
- [x] Task 009A Rust compilation and authored unit tests passed; manual crash/recovery scenarios and runtime acceptance remain unverified.
- [x] Task 010A integration repair: Svelte conditional placement, reactive history flags, unused selectors and CSS typing declaration fixed; the 53-test Rust suite, Svelte check, Vite build, and non-bundled Windows Tauri build passed. Tauri used a temporary local Vite override because Corepack could not fetch pinned pnpm with npm registry DNS unavailable.
- [x] Task 011 UI source work: simplified two-column shell and navigation, removed promotional side panel and obsolete visible branding, added six local theme choices with a custom three-color palette, and persisted appearance preferences independently from visual-deck and reading-history state. Static source review only; no tests/builds run.
- [x] Add one global opt-in `Show artwork authors` preference (default off) and thread it through the saved-card rendering path. Card author label is dynamic and links to the catalog creator profile; expandable card attribution contains illustration, artist, and source fields.
- [ ] Task 011 remaining UI work: fonts are not bundled, wallpaper and mascot assets/discovery are not integrated, and broader theme/accessibility behavior needs owner review. The official Opener dependency is locked and the Windows build passes; runtime link behavior remains unverified.
- [ ] Add educational onboarding, additional deck browsing, favorites, keyboard behavior, and remaining accessibility review.
- [x] Task 012 UI progress: Archive now shows recent saved readings; Card Cabinet browses the complete 78-card RWS knowledge catalog with locale-aware search, suit/arcana filters, upright/reversed views, context lenses, symbolism, relations, sources, and the selected local Heartspun illustration. Static frontend checks and build passed; interaction remains untested manually.
- [x] Add a direct, card-grounded answer lead to completed interpretations and a dedicated sensitive-identity risk boundary; author regression coverage in Rust. The wording remains symbolic and does not claim a guaranteed result.
- [x] Add a default-on local Yumiko identity preference, make spread selection states and previews explicit, and align reading surfaces with the selected theme. No Yumiko artwork or chat/provider was added.
- [x] Update Windows/Linux CI to use the pinned pnpm major, frozen lockfile install, frontend build/check, locked Rust check/tests, Tauri packaging, and artifact upload. Workflow has not yet run on GitHub.
- [x] Task 012 local validation: `svelte-check` passed with zero diagnostics; Vite build passed and emitted all 78 JPEGs; `cargo check --locked` passed; `cargo test --locked` passed (59 tests); Windows Tauri release `--no-bundle` build passed using a temporary local-Vite config override. Four existing Rust warnings remain.
- [ ] Task 012 release gates remain open: classic RWS image files are absent from the repository and history; licensed font binaries are absent; no owner manual acceptance has run; and GitHub workflow/source publication have not been verified. The owner confirmed app icon redistribution permission. Task 014 later built and measured a Windows portable ZIP locally.

## Phase 4 — Yumiko: NOT STARTED

Create a consistent licensed Yumiko character presentation, independent persistent chats, isolated and bounded conversation context, follow-up flows, explanations, and optional consent-gated local/remote AI providers. Keep deterministic offline consultation usable without AI.

## Phase 5 — Artwork and decks: IN PROGRESS

- [x] Establish artwork discovery catalog v2 with contributor roles, creator/source URLs, SFW, license, permission, production, and visible-credit fields. Other research candidates remain reference-only; the 78 Heartspun card assets are a separately documented scoped-permission exception below.
- [x] Add asset, contributor, license, and catalog schemas plus a fail-closed production metadata gate and reusable attribution renderer. JSON parsing and catalog invariants checked; schema validator, UI, build, and tests not run.
- [x] Document attribution policy, licensing workflow, SFW default, tarot-deck research, and photographer role checks; sources reviewed, no legal clearance or creator contact performed.
- [x] Add the local asset directory foundation and README guidance; copy the supplied icon unchanged and generate Tauri icon files. Icon provenance and redistribution rights remain unverified; the icon is development-only.
- [x] Register Heartspun as a localized visual-deck preference while retaining its existing 78-card mapping and fail-closed permission gate. Settings persist a validated local preference; new snapshots record visual deck ID/version separately from the RWS interpretation deck, and legacy snapshots without visual metadata use the Heartspun default without changing draws or interpretations.
- [x] Integrate all 78 Heartspun images from official gallery URLs and preserve source JPEGs byte-for-byte. For Task 011, regenerate the 78 production JPEGs as exact copies of their SHA-256-verified originals so no Task 010B-added credit overlay remains. Verified 78/78 manifest hashes, export/source byte identity, and Windows GDI+ decoding at 2500 × 3492; app rendering remains unverified.
- [x] Create root `CREDITS.md` with all Heartspun card names, Erin Haldane's verified artist profile, official gallery, and each original publication URL. README links to this credits page.
- [x] Expand the wallpaper bundle to 10 human-made photographs: preserve the three existing Commons originals and add seven NPS public-domain photographs. Store source/derivative hashes, dimensions, byte sizes, creator credit, source/license links, modification notice and SFW approval in `assets/wallpapers/manifest.json`; expose the seven local derivatives through the existing gallery asset map. Update `CREDITS.md`, source research and the contact sheet. The wallpaper validator passes all 10 assets; Svelte check reports zero errors/warnings; Vite production build includes all 10 wallpaper files. See `docs/WALLPAPER_SOURCE_RESEARCH.md` and `docs/WALLPAPER_ATTRIBUTION_AUDIT.md`.
- [ ] Wallpaper release qualification: rebuild and remeasure the Windows release package with the 10-image bundle; Linux AppImage size and runtime behavior remain unverified, as does owner runtime/visual acceptance. No furry illustration is included or cleared.
- [ ] Bundle licensed local fonts. Official Google Fonts download attempts failed with `No such host is known`; the UI currently uses local/system fallback stacks only. License/source references are documented in `assets/fonts/README.md`.
- [x] App icon redistribution permission was confirmed by the owner. The Heartspun permission record remains owner-reported rather than a written instrument; commercial use is unspecified and no use outside the recorded app, public repository, and release scope is authorized. Settings interaction, image rendering, orientation, and historical restore still need manual runtime verification.
- [ ] Negotiate licenses or commissions, ship only approved local artwork, document credits, and support distinct deck profiles.

## Phase 6 — Distribution: IN PROGRESS

Verify a Windows portable ZIP and Linux x86_64 AppImage, document runtime requirements, and publish only after owner acceptance and rights review. No installer or DEB is a Task 014 deliverable.

- [x] Local Windows release executable compiled successfully with `--no-bundle`; this does not establish portable runtime behavior or installer readiness.
- [x] Produce and measure the Windows portable ZIP; extraction and executable SHA-256 comparison passed locally.
- [ ] Build the Linux AppImage through GitHub Actions, launch the extracted Windows app independently of the repository, run owner acceptance, and publish only after rights, integrity, size, and CI gates pass.

### Task 014 — Finalization and portable-release preparation

- [x] Preserve the default Heartspun deck, all 78 original source/export mappings, attribution data, and the existing offline deterministic interpretation path.
- [x] Add explicit competitive-goal fields for known current progress, target, and timeframe; request only missing context and keep future outcomes non-guaranteed. Focused tests are authored but not run in this task.
- [x] Add a separate localized spread-synthesis field based on saved card order and recorded spread/card relationships. Keep the direct answer separately safety-gated. Focused regression tests are authored but not run in this task.
- [x] Remove the inert Settings preview button. Align Tauri hooks with the pinned `pnpm` executable and CI outputs with Windows portable ZIP plus Linux AppImage; add a manual-acceptance variable gate for tagged releases.
- [x] Document portable runtime constraints and acceptance handoff in `PORTABLE_README.txt` and `docs/RELEASE_READINESS_TASK_014.md`.
- [x] `pnpm check`, `pnpm build`, `cargo check --locked --manifest-path src-tauri/Cargo.toml`, and `cargo test --locked --manifest-path src-tauri/Cargo.toml` passed locally; 64 Rust tests passed. Vite reports a chunk-size advisory; Rust emits four existing warnings.
- [x] `pnpm tauri build --no-bundle --config src-tauri/tauri.windows-portable.conf.json` built the Windows portable executable. The ZIP with the executable, portable readme, and credits was extracted and checked; its executable SHA-256 matched the build output (`BBB7BCB8033F15940DD6D2E843226C87E0497EF8D0FEBCB8DB43DAFA5D446068`). ZIP size: 126,095,746 bytes. The portable app uses executable-relative `app-data` for history.
- [x] The final WebP portable ZIP was extracted to a clean temporary acceptance directory, hash-checked, and launched with PowerShell `Start-Process`; the app was left running for owner acceptance. This launch is not owner manual acceptance.
- [ ] Build and inspect the Linux AppImage through GitHub Actions; local Linux build access is unavailable. Verify outbound link behavior in the running app.
- [ ] Owner manual acceptance, Heartspun written-permission review, missing classic RWS art, missing licensed font binaries, and authorized Yumiko art remain outstanding. The owner confirmed the app icon's redistribution permission. Do not create a versioned release until these gates and manual acceptance are complete.

## Phase 7 — Polish: NOT STARTED

Complete accessibility and performance review, weak-hardware checks, manual QA, real screenshots, and portfolio presentation.

### Final Overhaul — Phase 1 research and benchmark

- [x] Measure the existing Windows package baseline and verify all 78 production JPEG exports remain byte-identical to the SHA-256 recorded sources. The portable ZIP is 126,114,658 bytes; no Linux artifact is available locally.
- [x] Add a 32-case EN/RU/UK interpretation evaluation corpus and deterministic Rust harness. `cargo test --locked --manifest-path src-tauri/Cargo.toml` passed with 76 tests; four pre-existing Rust warnings remain.
- [x] Fix the inflected Russian/Ukrainian general-goal stems surfaced by the corpus (`цели` / `цілі`).
- [x] Add a source-hash-guarded WebP benchmark script for 480/1200/2000 px at Q80/Q84/Q88.
- [x] Task 016 generated and visually reviewed 702 WebP variants with official libwebp 1.6.0; Q84/1200 was selected (11,163,230 bytes across 78 images) after six contact sheets and enlarged detail comparisons.
- [x] Owner-reported oral permission scope for app display, approximately 1200 px resizing, JPEG-to-WebP recompression, unchanged image content/composition/colors, Credits section and expandable artist/source disclosure is recorded without inventing a date or written license. No other rights are implied.
- [x] A temporary Windows x64 CPU llama.cpp/Qwen3.5-2B Q4_K_M proof of concept loaded the pinned model and returned schema-valid EN/RU/UK JSON. Two identical English prompts produced byte-identical JSON at temperature 0.
- [ ] The Qwen candidate fails the quality gate: it made unsupported assumptions in English and mistranslated Cups card names in Russian and Ukrainian. A standalone CLI Ctrl+C stopped generation, but application-worker cancellation was not tested. Peak RSS, separate model-load time, CPU utilization and embedded worker behavior remain unmeasured; do not ship or offer this candidate. Details are in `docs/LOCAL_AI_POC_REPORT.md`.
- [x] Verify the versioned general-purpose V2 AI contract and Rust boundary: preserve the open-ended question; pass separate intent and non-exhaustive context hints; partition known/unknown facts; reject invalid, duplicate, or mismatched references; resolve localized labels in Rust; and permit coherent narrative output. cargo check --locked passed and all 85 Rust unit tests plus the 1 corpus integration test passed. The contract remains disconnected from an AI worker/UI.
- [x] Generalize deterministic interpretation for multiple automatic context hints while preserving explicit context selection. Mixed-context card content and evidence are combined; interpretation engine metadata is now local-interpretation-v5. EN/RU/UK mixed classifier tests pass. These checks establish deterministic behavior, not model quality.
- [x] Verify the V2 schema contract fields/limits against Rust and parse the 32-case deterministic classifier corpus, which contains exactly one Dota regression. Prepare the 18-prompt EN/RU/UK held-out set at SHA-256 2EFE43F688157D7AEC8CD539A4A037070BB5E79B9F6B0B480BBAED5082CE2337. Task 016D later ran it once, after configuration freeze; see that report. No standalone JSON Schema validator is installed.
- [ ] Formatting check remains open: cargo fmt --check --manifest-path src-tauri/Cargo.toml reports formatting diffs across the dirty Rust workspace. No broad formatter rewrite was applied; git diff --check passes.
- [ ] Task 016B remains incomplete: the deterministic classifier is cue-based and Classic prose remains curated/localized synthesis; neither proves open-domain model quality. Task 016D created a shared 144-case localized development response corpus, but sampled only 11 cases; the one-shot 18-case held-out set failed the automated label check in 14 outputs. Human EN/RU/UK review and candidate approval are outstanding. Gemma 3 4B is gated on owner license acceptance; Qwen3.5-4B source revision/runtime compatibility and memory headroom are unverified. No candidate is approved.

### Task 016 — Production Architecture: IN PROGRESS

- [x] Execute the Heartspun WebP benchmark with official libwebp `cwebp` 1.6.0 (`libsharpyuv` 0.4.2): 702 variants from 78 source-hash-verified originals at 480/1200/2000 px and Q80/Q84/Q88. Per-file source/output hashes and encoder metadata are recorded in `assets/tarot/heartspun-tarot/exports/WEBP_MANIFEST.json`.
- [x] Visually inspect all six 1200 px source/Q80/Q84/Q88 comparison sheets and enlarged detail comparisons. Q84/1200 selected at 11,163,230 bytes total.
- [x] Add asynchronous lazy decoding to the shared artwork component and CI package-size gates for Windows ZIP and Linux AppImage (each strictly below 200,000,000 bytes).
- [x] Integrate exactly 78 WebP mappings in the canonical asset catalog and frontend registry; retained JPEG source/reference copies are not imported by Vite. Keep the original source files unchanged.
- [x] Add a dependency-free CI verifier for 78 IDs, source and output SHA-256 values, output bytes/dimensions, attribution scope and frontend bundle format. The CI build must contain exactly 78 WebPs and no JPEG card copies.
- [x] After WebP integration, Svelte check (zero diagnostics), Vite build, `cargo check --locked`, `cargo test --locked` (76 tests), dependency-free source/dist verification, and a Windows portable Tauri build passed. The current Vite bundle is 13,636,198 bytes and contains exactly 78 WebPs and no card JPEGs. The executable is 27,109,376 bytes; the extracted portable directory is 27,129,380 bytes; the ZIP is 16,828,075 bytes. The executable SHA-256 is `3E1566610AA454FB38BB323EF33B9D1A6AF070C493C3516D4659B4B7989AD4AD`; the ZIP SHA-256 is `129C36E9007E92B593A533C4B5D5BB06AFDB83B16BEB0F3E2C79D3E9E3E1AA01`.
- [ ] Select and qualify a local-AI model/runtime. The tested candidate fails multilingual and groundedness review; no embedded worker, AI result integration or model download is implemented.
- [ ] Implement the signed optional-content downloader and platform update system. No trusted signing key/configuration is available in this workspace; no download manager, updater, rollback proof or platform update test exists. Do not create placeholder signatures or claim update support.
- [ ] Complete functional Settings sections for storage and updates. Master Fix adds wallpaper selection, appearance ornaments, available visual treatments, and an honest Local AI Manager gate; there is still no AI runtime/model manager or update system.
- [ ] Complete Stage C-G, Linux AppImage CI validation and owner manual acceptance. Stable release remains blocked.
- [ ] Complete both-platform validation, owner manual acceptance and release handoff. Do not publish a stable version until acceptance and CI package gates pass.

### Task 016D — V2 real-world quality validation

- [x] Build and validate a separate 144-case native EN/RU/UK development response corpus with canonical card/spread evidence, 48 cases per locale, and exactly one Dota regression. Keep the protected 18-case held-out file unchanged at its pinned SHA-256.
- [x] Prepare same-snapshot Classic/V2 pairs. Run an 11-case development sample and one final 18-case held-out evaluation after configuration freeze; no held-out tuning occurred. Add a V2 canonical-label rejection guard and focused Rust regression tests.
- [x] `cargo test --locked --manifest-path src-tauri/Cargo.toml` passed with 87 unit tests and 1 integration test. Corpus validation, pair preparation, targeted rustfmt, and `git diff --check` passed. No frontend or application build was run for this Rust-only evaluation.
- [ ] Model quality gate failed: all 29 responses passed JSON/schema and snapshot-reference checks, but the generated card/position label guard rejected 10/11 development outputs and 14/18 held-out outputs. Saved responses also include unsupported personal-state and competitive inferences. No human ratings, full 144-case model run, app integration, Linux evaluation, or production approval exists; the candidate remains rejected.
- [ ] Investigate identical-input prompt/answer variation, complete human EN/RU/UK review, improve the label guard without false rejections, add diverse snapshots, and measure worker lifecycle and performance before considering integration.

### Master customization fix — implementation status

- [x] Wallpaper tiles now apply on selection, show a persisted whole-tile outline and applied badge, support imported wallpapers, and clear a deleted/missing imported selection safely. Manual restart and keyboard acceptance remain owner checks.
- [x] Existing appearance palette values/custom palette retained; five shell ornament styles, opacity and persisted preferences remain available. No palette values or wallpaper settings were coupled to ornaments.
- [x] Add one versioned visual-deck registry and a selectable CSS cyberpunk frame over the unchanged Heartspun artwork. Existing reading snapshots preserve their visual style ID/version; old snapshots default to Heartspun. Card Cabinet and saved reading card faces use the shared resolver.
- [x] The local 78-card RWS visual deck is integrated and mapped to the 78 knowledge IDs with byte-identity hashes, attribution, source archive and license rationale. The individual Commons file pages have not all been independently verified; the deck's provenance language must remain limited to the archive-level source statement until that audit is complete.
- [x] Add a localized Local AI Manager status section; report no approved model and keep user-facing evaluation controls and unapproved downloads hidden. The Qwen3-0.6B candidate is listed at 296 MB, above the 250 MB gate, and has not passed RU/UK grounding/language review. No model or runtime is bundled or approved.
- [x] Create a fresh 60-question RU/UK qualification set with development/held-out split and explicit scoring gates. No candidate was run against it; scores and owner review are outstanding.
- [x] Focused Svelte check passed with zero diagnostics; Vite production build passed (225 modules, 78 Heartspun WebPs, ten wallpapers); `cargo check --locked --manifest-path src-tauri/Cargo.toml` passed. Existing three Rust drawing warnings and the Vite >500 kB chunk advisory remain. No general test suite ran.
- [x] Fresh Windows portable build completed to a separate target and archive so prior release outputs were preserved. Executable: 32,161,280 bytes; new ZIP: 21,882,230 bytes (<200,000,000 bytes); packaged executable SHA-256 matched the build output. This build does not provide Linux/AppImage verification.
- [x] Launch the updated Tauri development application for owner acceptance after verification. It is running; no manual UI acceptance was performed during this task.
- [ ] Manual acceptance and Linux AppImage build remain outstanding. The Windows portable rebuild and package size were verified above. No app was manually exercised in this task before the required launch handoff.

### Task 017 — Release preparation and independent card frames

- [x] Add five original independent SVG card frames: Classic Antique (fresh-install default), Romantic Hearts, Victorian Ornamental, Celestial, and the existing neon Cyberpunk frame. Persist frame IDs separately from artwork-deck IDs, migrate the prior `classic` setting, and use the selected frame in card imagery, Cabinet thumbnails, and actual-art previews. Keep the frame outside the image content so the selected artwork remains unmodified and proportionally contained.
- [x] Extend the sidebar ornament into low-opacity, edge-aligned full-height paths; navigation remains on a higher content layer and the mobile horizontal rail hides the sidebar-specific decoration.
- [x] Expand per-card attribution with source, license, and permitted-change details and build a manifest-backed global card-art credits disclosure. Keep every external link behind the shared HTTPS opener component.
- [x] Gate developer Local AI evaluation controls, raw hashes, revision identifiers, file paths and backend diagnostic text from the normal Settings UI. The current 296 MB candidate exceeds the 250 MB size gate, so normal-user download controls remain unavailable; model approval and quality work remain incomplete.
- [x] Update README and add an initial direct-dependency third-party notice. A complete transitive dependency license inventory is still required before public distribution.
- [x] Extend tag/manual-dispatch CI packaging to produce Windows portable ZIP and native Ubuntu AppImage, DEB, RPM and pacman artifacts with per-job hashes and machine-readable manifests. Tagged releases are configured as drafts/prereleases behind the existing manual-acceptance variable. Workflow execution and Linux bundles remain unverified from this workspace.
- [x] Build a local Windows x64 release executable and portable ZIP from the current dirty tree. Executable: 38,970,880 bytes, SHA-256 `fee7a84c88970b1bdcefa505a83663ed746750cee22b53187c84c4cfb3ec1461`; ZIP: 26,660,430 bytes, SHA-256 `b648d61e59668d86bc172b6ad17cd6b102f79046128207f2f9150e85614d90a7`. The ZIP's executable hash matches the build. This is an owner-review candidate, not a clean-tree or clean-machine acceptance build.
- [x] Prepare Flatpak AppStream metadata. A reproducible Flatpak build manifest is not included because the dependency-source closure and native Linux build have not been qualified.
- [ ] Release research pack incomplete: `MASTER_PROMPT_EN.md`, `CREDITS_AND_PROVENANCE_SPEC.md`, the RWS 1910 file-page manifest, Cyberpunk's 26-reference manifest/rights note, and the wallpaper reference manifest were not located. The available `FluffyTarrot-Wallpaper-Research-Pack.zip` is a separate earlier wallpaper pack. Do not invent missing source records; the 26 Cyberpunk references remain unrecoverable in this workspace.
- [ ] Release validation remains blocked until the requested repository URL is reachable, complete third-party notices and the missing asset research are reconciled, all 78 RWS Commons pages are verified, Linux packages are built, clean-machine runtime checks and owner acceptance pass, and the packaging workflow is exercised. The requested `fluffymarcel/FluffyTarrot` URL failed DNS resolution during this task. No commit, push, or draft release was made.

### Reading intelligence corrective work — implementation status

- [x] Trace confirms that ordinary readings did **not** invoke the installed local model: the normal path is `ReadingFlow.svelte` → `create_reading` → saved snapshot → `interpret_snapshot` → deterministic Rust `interpret_reading`. The existing Local AI Manager smoke test is separate and does not contribute to a reading.
- [x] Preserve Classic as the immediate, offline authoritative result. Add a separate, explicit per-reading experimental local-model action through AI Contract V2; it uses the same saved snapshot, pinned model/runtime integrity checks, structured evidence, output schema/reference/language validation, and backend cancellation. It cannot redraw or persist/replace Classic. The model remains unapproved and experimental; this is not an approval or quality-gate pass.
- [x] Extend question analysis additively with an open-ended domain label, verbatim supplied clarification, missing-fact list and empty-by-default assumptions. Preserve original question and existing reading identity. Ask before drawing for Dota rank timing (current rank/MMR and weekly games) and relationship timing (current dating/meeting context), in EN/RU/UK; users can skip explicitly.
- [x] Improve Classic summaries to quote the question and select card evidence by intent/position; make Dota responses decline rank-date calculation and name the missing baseline. Ground the single top-level next step and reflection in the selected card. Remove redundant generic advice stacking and repetitive spread-transition filler; include only actual resolved relationships and observed orientation/suit/rank/court patterns.
- [x] Add focused Rust assertions and fresh EN/RU/UK development corpus cases for clarification, evidence grounding, relationship timing, gaming, study/work, decisions and general questions. Held-out data remains unchanged.
- [x] Verification for this corrective change: `cargo check --locked --manifest-path src-tauri/Cargo.toml` passed; focused interpretation tests passed (16/16), classifier tests passed after the final cue refinements (27/27), AI Contract V2 tests passed (13/13), the existing no-duplicate-draw regression passed (1/1), the 48-case multilingual development corpus passed, and `svelte-check --tsconfig tsconfig.json` passed with 0 errors and 0 warnings. Cargo reports three existing draw warnings (`private_bounds` twice and unused `with_random_source`).
- [ ] No local model inference, manual app acceptance, or full Rust test suite has been run. Runtime and owner acceptance remain outstanding; the model is still unapproved.
