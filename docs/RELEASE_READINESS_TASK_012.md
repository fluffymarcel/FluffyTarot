# Task 012 Release Readiness Handoff

## Verified locally

- Svelte/TypeScript diagnostics: passed with zero errors and warnings.
- Vite production build: passed; 78 Heartspun JPEG files were emitted.
- Rust compilation: `cargo check --locked` passed.
- Rust tests: `cargo test --locked` passed (58 tests).
- Windows Tauri release compilation: passed with `--no-bundle`, using a temporary local Vite command override. The override file was removed after the build.
- Heartspun source/export audit: 78 of 78 SHA-256 comparisons match. All 78 approved catalog entries have HTTPS creator/source URLs and visible-credit metadata.

These checks establish local compilation and static asset consistency. They do not establish UI behavior at runtime or successful outbound-link navigation.

## Owner acceptance checklist

1. Launch the Windows executable and verify the initial Archive screen, navigation, language selector, and theme.
2. Open the Card Cabinet, browse all 78 cards, search by localized name, filter by arcana and suit, and inspect upright/reversed meanings and context lenses.
3. Create a reading with a sufficiently specific question; verify spread preview, selected/hover/focus/disabled states, then draw and inspect position, orientation, imagery, attribution, direct answer, advice, and relationships.
4. Switch EN/RU/UK in the result and verify localized UI while saved card identities and positions remain unchanged.
5. Close and reopen the app; restore the same reading and confirm identical card order, orientation, positions, interpretation, and attribution.
6. Retry interpretation and verify it does not redraw. Delete a reading and verify the remaining history.
7. Exercise a sensitive-identity question, a third-party private-thought question, a high-stakes question, and a goal/rank question missing current rank and target timeframe; confirm respectful refusal or one focused clarification before drawing where required.
8. Test all six themes, the author-label preference, external links, keyboard use, focus visibility, and reduced-motion behavior.
9. Confirm the installed WebView runtime and offline startup on a clean Windows profile. Test Linux packages separately before claiming Linux support.

## Release blockers

- The repository and its local Git history contain no classic Rider-Waite-Smith card images. Heartspun is the current visual deck; RWS is the interpretation tradition. Do not describe RWS artwork as integrated until all 78 files, mapping, per-file rights, and attribution are verified.
- `assets/fonts/` has no font binaries. The UI uses system fallbacks; licensed Cinzel Decorative and Inter files remain outstanding.
- No authorized Yumiko artwork is available. The deterministic engine can identify Yumiko in copy without artwork; do not present generated or unlicensed character art as production art.
- App icon redistribution rights remain unverified.
- No manual owner acceptance, public URL availability check, portable ZIP measurement, clean-profile runtime test, or GitHub Actions run has been performed.
- This handoff does not authorize staging, committing, pushing, publishing, or releasing an artifact.
