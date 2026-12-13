# Project roadmap

Last verified source-register baseline on GitHub main was `61fc97dd0c92baa37bacaf7b94e550816b6e74e6`. The preceding [implementation workflow passed](https://github.com/fluffymarcel/FluffyTarrot/actions/runs/48496526817).

| Phase | Status |
| --- | --- |
| Foundation | Complete. Tauri 2, Rust Tarot domain, Svelte, and deterministic Classic readings. |
| Product foundation | Complete. Card Cabinet, saved readings and Journal, EN/RU/UK, themes, frames, and wallpapers. Heartspun Tarot and Rider–Waite–Smith (1909) are separate local visual decks with 78 cards each. Both previews rendered in the Phase F Windows Portable check. |
| Portable | Implemented and verified on Windows. EXE replacement and folder relocation preserved readings, preferences, and existing AI assets. |
| Update checks | Settings offers manual checks and an opt-out startup check for published stable GitHub releases. Users open the official release page to obtain updates. |
| Local AI | Pinned CPU runtime, loopback service, and per-user storage verified. Model qualification and the AI Manager redesign are postponed. The current model failed experimental grounding. |
| Cyberpunk Tarot | Phase F.2 is blocked on written permission and approved files. All 38 file sources are identified. Acquired originals and visually verified files both total zero. Public installations show 0/38. |
| Performance | Partially complete. Cold/warm Archive startup measured 2.471/1.477 s, model readiness 3.524 s, optimized Rust build 9 min 39 s, and Svelte HMR 190 ms. The startup targets remain open. The historical 30-minute delay remains unreproduced. |
| Release readiness | The owner authorized `0.1.0 Preview` on the public stable update channel after CI packaging and integrity verification. Full desktop runtime acceptance remains open. |

## Current milestone

The [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv) records file-page metadata for all 38 cards. The published evidence verifies the collection-level publisher credit for the 22 Major Arcana and artist credit for the four Kings. The 12 Update 2.5 artist credits are pending. The final [permission request](CYBERPUNK_ART_PERMISSION_REQUEST.md) is ready for user approval and remains unsent. The inventory tracks personal builds, private testing, and public packages as separate permission scopes.

The 38-file Vite fixture verifies private asset emission and an empty public build. A disposable Windows Portable debug build verified 0/38 in all three locales, installed deck previews, Cabinet rendering and Journal restoration with outbound access blocked.

## Next milestone

Once authorized originals are available, verify their identity and hashes, create the 38-card contact sheet, and test a 38/38 Windows Portable build in Settings, Cabinet, ReadingFlow and Journal while offline. Public distribution rights and final platform acceptance are separate release gates.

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
| Cyberpunk Neon | `cyberpunk-neon` | Implemented in the current uncommitted worktree. Dark graphite, cyan controls, and soft magenta highlights. Includes distinct selection, focus, disabled, and error styling. |
| Custom Palette | `custom` | Committed editable choice. Background, surface, and accent colors use a picker or HEX/RGB input. Foreground and border choices are derived. |

Settings uses localized theme radio choices and previews, with a separate System, Light, and Dark selector. The app persists the selected theme ID, custom colors, and mode in WebView local storage under `fluffytarrot.appearance.v1`. System follows the WebView color-scheme preference and reports the resolved mode. The document advertises that scheme to native controls, and the worktree's Cyberpunk Neon retains its scoped dark scheme. [Appearance mode decision](DECISIONS.md#adr-020--resolve-appearance-mode-separately-from-the-theme-preference)

`appearance.ts` emits shell-level color and contrast custom properties. Global CSS and Svelte components consume those properties, with additional literal typography, spacing, radii, shadows, and interaction styles. The worktree's Cyberpunk Neon adds selector-level overrides, and wallpaper settings have separate CSS variables. The current Custom Palette edits three values and has no stylesheet importer. Preserve every named preset, its ID, its visual identity, and compatibility with saved preferences when expanding this system. [Appearance data](../src/lib/appearance.ts) · [Theme controls](../src/lib/components/Settings.svelte) · [Application styles](../src/styles.css)

### Linux compatibility evidence

A Linux layout problem was reported with a screenshot reference. The screenshot was unavailable during this audit, so the affected screen, visible symptoms, build, window geometry, scale, and platform details still need confirmation. Current source shows a shared UI for Windows WebView2 and Linux WebKitGTK. Tauri opens a resizable 1280 × 820 window, with an 800 × 600 minimum and no configured maximum. The shell caps its content width at 1720 px and uses a 218 px sticky rail above the 760 px breakpoint. That breakpoint is below the configured native minimum in an unscaled viewport. Additional content changes at 560 px and component-specific breakpoints may behave differently under WebView zoom or desktop scaling. These are reproduction leads. [Tauri configuration](../src-tauri/tauri.conf.json) · [Shared layout](../src/styles.css)

### Ordered backlog

Stages are planned unless progress is recorded.

| Order | Scope and dependencies | Acceptance criteria |
| --- | --- | --- |
| 1. Preserve and baseline existing themes | Use this inventory and the current worktree. Record reference views for each preset, Custom Palette, wallpaper on/off, and default and upgraded preferences. Keep Cyberpunk Neon as a distinct worktree baseline. | Each theme has a stable ID and a visual reference on representative screens. The baseline distinguishes committed behavior from worktree-only changes. |
| 2. Unify semantic tokens | Depends on 1. **In progress.** Stage 2.1 added the app-shell color contract. Stage 2.2 migrated shared global and shell color rules. Stage 2.3 migrated matching scoped component colors and retained legacy aliases. Stage 2.4 added shared typography, spacing, dimension, shape, elevation, focus, and motion tokens and adopted them in global and shell primitives. Scoped non-color migration and cross-WebView visual verification remain open. | Existing selections, custom colors, wallpaper behavior, component functionality, visual identities, readable contrast, keyboard focus, and reduced-motion behavior survive the change. |
| 3. Add System, Light, and Dark choices | Depends on 2. **Stage 3.1 implemented.** System resolves with `prefers-color-scheme` at startup and on change. The saved theme and mode are independent. Lavender Sky and Moonlit Ink provide the light/dark pair, and the other palettes keep their authored colors. Manual Windows and Linux verification remains open. | System updates without restart on both platforms. Explicit Light and Dark stay fixed when the OS changes. Existing profiles retain their stored theme and custom colors across upgrade and restart. Native controls follow the resolved scheme subject to existing theme overrides. |
| 4. Correct Linux layout and WebView compatibility | Depends on 1. Reproduction can run in parallel with 2 and 3. Obtain the screenshot and capture distro, desktop session, package and build, WebKitGTK version, window and CSS viewport, zoom, scale, and installed fonts. Compare Windows WebView2. Check minimum and maximum usable sizes, overflow, clipping, rail/content proportions, font fallback, dialogs, and dropdown positioning. | Reproduce the reported issue before choosing a fix. At the supported minimum and at larger sizes and scale factors, navigation stays reachable, content and dialogs remain operable, and labels and dropdowns fit or scroll correctly. Record before/after Linux evidence and a Windows regression check. |
| 5. Add a controlled custom CSS manager | Depends on 2. Import, preview, enable, disable, export, and delete `.css` themes in a dedicated persistent application-data directory. Parse CSS as data and allow only approved semantic tokens and bounded values. Apply validated tokens to an isolated preview first, then the theme scope. Reject arbitrary selectors, script or HTML injection, remote imports, resource URLs, and indirect resource-loading syntax. Keep the existing CSP and a known-good fallback theme. | A valid theme round-trips through export and import, survives restart, and can be disabled or deleted safely. Invalid or malicious input cannot execute code, load external resources, hide controls, or change the active theme. |
| 6. Add built-in Cyberpunk 2077 | Depends on 2 and local font distribution review. Use Patryk Bielanin’s supplied `cyberpunk2077.theme.css` v2.0.2 as visual reference for Rajdhani, burgundy and black surfaces, neon red, electric cyan, and yellow and green status colors. Adapt the tokens to FluffyTarrot navigation, cards, readings, Journal, Settings, dialogs, and Yumiko. Use locally licensed typography with Cyrillic fallbacks. Implement app-native styles without BetterDiscord selectors, variables, scripts, or remote imports. Give the theme a new stable ID and keep Cyberpunk Neon selectable separately. Tarot artwork permissions remain a separate task. | Both cyberpunk presets retain distinct palettes and independently persist. The new theme renders offline in EN, RU, and UK with readable labels, status states, and focus across all target views. |
| 7. Cross-theme regression and manual acceptance | Depends on 2–6. Review both WebViews with every built-in theme, Custom Palette, representative imported themes, each scheme mode, and wallpaper variations. Include keyboard-only navigation, reduced motion, restart, and upgrade checks. | Results cover the intended window sizes and all three locales. Record remaining differences explicitly before marking compatibility complete. |

### Stage 2.3 color exceptions

- Reading components retain the fixed legacy error tints, incomplete-reading border, prompt placeholder, and gold or dark fills. The current roles have no exact equivalents for those status, placeholder, and surface treatments.
- Cabinet keeps its original viewer scrim and artwork-well colors, and credits retain their artwork-label colors and scrims. The existing modal overlay role matches Yumiko Chat's backdrop. Native confirmation prompts use the WebView's own styling.
- Card artwork and frame treatments, Yumiko sprites, theme swatches, ornament colors, and all shadow declarations preserve their original styling. Cyberpunk Neon’s worktree overrides still use the compatibility aliases.
