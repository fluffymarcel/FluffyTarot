# Project roadmap

- **Major Fix 08.** Guarded newly generated Yumiko replies against links, verified the five same-source packages and an Arch X11 GUI run of the exact Pacman candidate, and retained verified Windows rollback inputs. Native Arch graphics and the file dialog remain unverified. Existing Preview publication is blocked by the stale tag guard. [Stabilization](RELEASE_READINESS.md#major-fix-08--preview-stabilization)

- **Major Fix 07.** Added independent ornament size, intensity, and visibility controls, responsive ornament cards, and bounded decoration. Verified live rendering and restart persistence in Windows at 100% and 125%. [Appearance acceptance](RELEASE_READINESS.md#major-fix-07--appearance-and-ornament-controls)

- **Major Fix 06.** Evaluated two pinned Q4_K_M models against the installed baseline. Neither passed the multilingual chat gate. Yumiko's pinned Q2_K remains experimental. [Model evaluation](LOCAL_MODEL_EVALUATION.md)

- **Major Fix 05B.** Repaired the canonical GitHub update check and verified it from Windows Settings. New release builds share an embedded identity with their manifests. Same-version refresh and matching-build behavior are covered by focused tests. [Verification details](RELEASE_READINESS.md#major-fix-05b--github-update-checks)

- **Major Fix 05A.** Recovered and reopened the legacy Tarot reading in the Windows Preview and preserved all three Portable Yumiko Chat messages. Stable per-user storage and explicit legacy profile selection are covered in [Release readiness](RELEASE_READINESS.md).

The 38-card Cyberpunk integration passed [main CI](https://github.com/fluffymarcel/FluffyTarot/actions/runs/48598481678) and [Windows and Linux package verification](https://github.com/fluffymarcel/FluffyTarot/actions/runs/48598592902).

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun Tarot and Rider–Waite–Smith (1909) are separate local visual decks with 78 cards each. Both previews rendered in the Phase F Windows Portable check. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Update checks | Settings offers manual checks and an opt-out startup check for published stable GitHub releases. Users open the official release page to obtain updates. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. The optional model remains experimental. The three localized diagnostics returned weak or empty answers, and the model did not reliably redirect unrelated coding requests. Classic remains the default. |
| Cyberpunk Tarot | All 38 original game illustrations are integrated and verified. The 40 remaining cards retain the named illustration fallback. |
| Visual sprint | Complete on `main` after the 0.1.1 Preview. Two Cyberpunk card skins, the Cyberpunk Neon theme, and five hand-drawn ornament styles. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | [0.1.1 Preview](https://github.com/fluffymarcel/FluffyTarot/releases/tag/v0.1.1) is the current public release on the stable update channel. Windows Portable and all four Linux package builds passed. Linux desktop runtime acceptance remains open. |

## Temporary milestone — Release stabilization

Pause feature work until the stabilization gates below have evidence. The feature roadmap follows this milestone. The [0.1.1 Preview](https://github.com/fluffymarcel/FluffyTarot/releases/tag/v0.1.1) is the current public release, with [0.1.0 Preview](https://github.com/fluffymarcel/FluffyTarot/releases/tag/v0.1.0) available as a rollback reference. The local Task017 candidates in `release-output/` are separate artifacts with their own manifests.

| Gate | Verification required |
| --- | --- |
| Repository cleanup and checkpoint | Keep release evidence, local profiles, artwork sources and licenses, and model/runtime data. Remove only inspected disposable outputs. Keep the existing local Neon changes and the original checkout isolated from `main`. |
| Svelte and Rust checks | Frontend checks and build passed in 02.1. Locked Rust check and test suite passed in 02.2. The existing repository-wide Rust formatting gate remains open. [Results](RELEASE_READINESS.md) |
| Yumiko correctness | Windows verified all four atlas styles, drag, keyboard, reset, narrow viewport containment, reduced motion, and restart persistence. Linux desktop checks remain open. [Results](RELEASE_READINESS.md) |
| Local AI lifecycle | Windows loopback diagnostic inference, asset verification, explicit startup, and opt-out cancellation passed in 02.2. Classic tests passed independently. Windows chat controls and history passed in 02.3. Finalization 03 reproduced delimiter-only greedy output and verified a usable local reply after the chat fix, including cancellation, switching and restart. Quality remains experimental. [Results](RELEASE_READINESS.md) |
| SQLite migration and persistence | Disposable SQLite fixtures passed for chat v1 to v2 migration, rollback, reopen, deletion and foreign keys, and for Tarot v1 migration with a legacy snapshot. Native desktop profile and interrupted-write acceptance remain open. [Results](RELEASE_READINESS.md) |
| Windows runtime | Local x64 Portable extraction, WebView2 startup, offline Classic and Journal restore, and persisted Settings passed in 02.3. Finalization 03 also verified offline startup, chat and Journal restore, and graceful exit after the full workflow. Portable profile relocation and the legacy Tarot recovery passed in Major Fix 05A. [Results](RELEASE_READINESS.md) |
| Linux runtime | The integrated DEB declares WebKitGTK 4.1 and GTK 3. Startup, resize, basic navigation, theme switching, and theme restart persistence passed in isolated Ubuntu 24.04.5 WSL2 with WebKitGTK 2.52.6. The AppImage also started after supplying the host GLES library. Native installation and broader Linux desktop acceptance remain open. [Results](RELEASE_READINESS.md) |
| Release preparation | The Finalization 03 workflow built all five packages and verified the release set. Local downloads matched the manifest. Use the exact verified main candidate set and historical Windows rollback inputs for any approved replacement. Keep Linux package integrity and desktop acceptance separate. |

### Repository workflow

`main` contains both published histories and is the sole permanent development branch. Commit and push each focused change directly to `origin/main`. The prior dirty checkout is retained locally to preserve its uncommitted appearance work and local release inputs. The release verification workflow runs on every push, and public asset replacement requires owner approval in the `public-release` environment.

## Current milestone

The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records canonical mappings, sources, credits, and both sets of hashes. A Windows desktop test verified Settings previews, all 38 Cabinet faces, reading fallbacks, and Journal restoration with outbound access blocked.

## Next milestone

Open work includes completing Linux desktop acceptance and beginner lessons. Windows verified Yumiko on Archive and A Reading, including drag, resize, and restart persistence. Persistent Yumiko conversations are implemented in separate local storage. Model quality remains open. A visible Yumiko chat depends on explicit AI opt-in and a manually started local model.

## Theme and visual compatibility roadmap

### Existing appearance inventory

Source audited at `0ee99fdf1df7d550c0c37f7e9d60e98448719d7d` with the local Cyberpunk Neon changes present.

| Choice | Stable ID | Source status and visual characteristics |
| --- | --- | --- |
| Lavender Sky | `lavender-sky` | Committed default. Light lavender background, white surfaces, and blue accents. |
| Moonlit Ink | `moonlit-ink` | Committed. Midnight-blue background, slate panels, and cool silver-blue accents. |
| Rose Quartz | `rose-quartz` | Committed. Warm blush background, off-white panels, and rose-plum accents. |
| Forest Oracle | `forest-oracle` | Committed. Pale green background, ivory surfaces, and muted jade accents. |
| High Contrast | `high-contrast` | Committed. Black background, near-black panels, white text and borders, and vivid yellow controls. |
| Cyberpunk Neon | `cyberpunk-neon` | Main’s red and cyan Dark palette and the authored Light variant with graphite text, teal controls, and magenta details. |
| Custom Palette | `custom` | Committed editable choice. Background, surface, and accent colors use a picker or HEX/RGB input. Foreground and border choices are derived. |

Settings uses localized theme radio choices and live Light and Dark samples, with a separate System, Light, and Dark selector. The app persists the selected theme ID, custom colors, and mode in WebView local storage under `fluffytarrot.appearance.v1`. System follows the WebView color-scheme preference and reports the resolved mode. The app shell applies that scheme to native controls. [Palette variant decision](DECISIONS.md#adr-021--a-light-and-a-dark-palette-for-each-theme)

`appearance.ts` emits shell-level color and contrast custom properties. Global CSS and Svelte components consume those properties, with additional literal typography, spacing, radii, shadows, and interaction styles. Cyberpunk Neon adds scheme-aware selector-level overrides, and wallpaper settings have separate CSS variables. The current Custom Palette edits three values and has no stylesheet importer. Preserve every named preset, its ID, its visual identity, and compatibility with saved preferences when expanding this system. [Appearance data](../src/lib/appearance.ts) · [Theme controls](../src/lib/components/Settings.svelte) · [Application styles](../src/styles.css)

### Linux compatibility evidence

A Linux layout problem was reported with a screenshot reference. The screenshot was unavailable during this audit, so the affected screen, visible symptoms, build, window geometry, scale, and platform details still need confirmation. Current source shows a shared UI for Windows WebView2 and Linux WebKitGTK. Tauri opens a resizable 1280 × 820 window, with an 800 × 600 minimum and no configured maximum. The shell caps its content width at 1720 px and uses a 218 px sticky rail above the 760 px breakpoint. That breakpoint is below the configured native minimum in an unscaled viewport. Additional content changes at 560 px and component-specific breakpoints may behave differently under WebView zoom or desktop scaling. These are reproduction leads. [Tauri configuration](../src-tauri/tauri.conf.json) · [Shared layout](../src/styles.css)

### Ordered backlog

Stages are planned unless progress is recorded.

| Order | Scope and dependencies | Acceptance criteria |
| --- | --- | --- |
| 1. Preserve and baseline existing themes | Use this inventory and the current worktree. Record reference views for each preset, Custom Palette, wallpaper on/off, and default and upgraded preferences. Keep Cyberpunk Neon as a distinct worktree baseline. | Each theme has a stable ID and a visual reference on representative screens. The baseline distinguishes committed behavior from worktree-only changes. |
| 2. Unify semantic tokens | Depends on 1. **In progress.** Stage 2.1 added the app-shell color contract. Stage 2.2 migrated shared global and shell color rules. Stage 2.3 migrated matching scoped component colors and retained legacy aliases. Stage 2.4 added shared typography, spacing, dimension, shape, elevation, focus, and motion tokens and adopted them in global and shell primitives. Scoped non-color migration and cross-WebView visual verification remain open. | Existing selections, custom colors, wallpaper behavior, component functionality, visual identities, readable contrast, keyboard focus, and reduced-motion behavior survive the change. |
| 3. Add System, Light, and Dark choices | Depends on 2. **Stages 3.1 and 3.2 implemented at source level.** System resolves with `prefers-color-scheme` at startup and on change. Named palettes have matching variants, and Custom derives both modes from its three saved colors. Settings shows a live pair of samples. Manual Windows and Linux verification remains open. | System updates without restart on both platforms. Explicit Light and Dark stay fixed when the OS changes. Existing profiles retain their stored theme and custom colors across upgrade and restart. Native controls follow the resolved scheme. |
| 4. Correct Linux layout and WebView compatibility | Depends on 1. Reproduction can run in parallel with 2 and 3. Obtain the screenshot and capture distro, desktop session, package and build, WebKitGTK version, window and CSS viewport, zoom, scale, and installed fonts. Compare Windows WebView2. Check minimum and maximum usable sizes, overflow, clipping, rail/content proportions, font fallback, dialogs, and dropdown positioning. | Reproduce the reported issue before choosing a fix. At the supported minimum and at larger sizes and scale factors, navigation stays reachable, content and dialogs remain operable, and labels and dropdowns fit or scroll correctly. Record before/after Linux evidence and a Windows regression check. |
| 5. Add a controlled custom CSS manager | Depends on 2. Import, preview, enable, disable, export, and delete `.css` themes in a dedicated persistent application-data directory. Parse CSS as data and allow only approved semantic tokens and bounded values. Apply validated tokens to an isolated preview first, then the theme scope. Reject arbitrary selectors, script or HTML injection, remote imports, resource URLs, and indirect resource-loading syntax. Keep the existing CSP and a known-good fallback theme. | A valid theme round-trips through export and import, survives restart, and can be disabled or deleted safely. Invalid or malicious input cannot execute code, load external resources, hide controls, or change the active theme. |
| 6. Add built-in Cyberpunk 2077 | Implemented and exercised in Windows during Finalization 03. Uses local system font fallbacks. The new labels passed desktop checks in EN, RU, and UK. The Linux DEB rendered System Light and restored the theme after restart. App-native styles draw on Patryk Bielanin’s supplied `cyberpunk2077.theme.css` v2.0.2. Cyberpunk Neon remains separately selectable. Wider cross-theme acceptance is tracked below. | Both cyberpunk presets retain distinct palettes and independently persist. The new theme renders offline in EN, RU, and UK with readable labels, status states, and focus across all target views. |
| 7. Cross-theme regression and manual acceptance | Depends on 2–6. Review both WebViews with every built-in theme, Custom Palette, representative imported themes, each scheme mode, and wallpaper variations. Include keyboard-only navigation, reduced motion, restart, and upgrade checks. | Results cover the intended window sizes and all three locales. Record remaining differences explicitly before marking compatibility complete. |

### Stage 2.3 color exceptions

- Reading components retain the fixed legacy error tints, incomplete-reading border, prompt placeholder, and gold or dark fills. The current roles have no exact equivalents for those status, placeholder, and surface treatments.
- Cabinet keeps its original viewer scrim and artwork-well colors, and credits retain their artwork-label colors and scrims. The existing modal overlay role matches Yumiko Chat's backdrop. Native confirmation prompts use the WebView's own styling.
- Card artwork and frame treatments, Yumiko sprites, theme swatches, ornament colors, and all shadow declarations preserve their original styling. Cyberpunk Neon’s scoped effects still use the compatibility aliases.

### Major Fix 09 — Preview publication guard

The in-place Preview workflow now checks the exact verified package artifact, current release and rollback digests before requesting protected owner approval. Asset replacement preserves the existing tag. A tag alignment remains a separate owner decision. Publication and post-publication verification remain pending.

### Major Fix 10A — Local AI runtime

Process supervision, sanitized request evidence and diagnostic screening have been verified on Windows with the pinned runtime. The Ukrainian sample still exceeded its output budget. Local AI remains experimental and normal readings remain Classic until language and grounding quality are approved.
