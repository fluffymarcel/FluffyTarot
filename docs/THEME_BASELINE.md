# Existing theme baseline

Source snapshot at `d33c49ffab97780ed3a8b8b63863db9f8c3066bc` on `codex/phase-c-release-blockers`, with the existing Cyberpunk Neon worktree edits included in the audit. This is a source-derived visual reference. Rendered screenshots, WebView font resolution, and desktop contrast behavior were outside this inspection.

## Stage 3.2 palette variants

This table describes the current authored roles. The historical snapshot below records the original single-palette treatment. Each cell lists background, primary surface, and primary accent. The app shell and the two Settings samples use the same palette resolver and semantic tokens. [Palette source](../src/lib/appearance.ts)

| Theme | Light | Dark |
| --- | --- | --- |
| Lavender Sky | `#eeebf8` · `#ffffff` · `#596fc1` | `#201a32` · `#302746` · `#aabaff` |
| Moonlit Ink | `#dde7f4` · `#f3f7fc` · `#345f9c` | `#171c2b` · `#222a3c` · `#a8c4f2` |
| Rose Quartz | `#f5e9ed` · `#fffafc` · `#a84f75` | `#2d1c27` · `#432a3b` · `#f0a4c6` |
| Forest Oracle | `#e9eee7` · `#f9fbf7` · `#3b795e` | `#14241d` · `#233a2e` · `#91d8b4` |
| High Contrast | White surfaces, black text and borders, yellow controls | Black and near-black surfaces, white text and borders, yellow controls |
| Custom | The saved background and surface are tinted toward white as needed | The saved background and surface are tinted toward deep neutral as needed |
| Cyberpunk Neon | `#dbe5eb` · `#f1f7fa` · `#006c79`, with graphite text and magenta details | Main’s dark burgundy surfaces with red controls and cyan text accents |

Custom keeps its saved accent as the control fill in both modes. The color picker edits the original inputs, and both samples update from them. The integrated Neon preset uses main’s registration and limits its dark-specific gradients to Dark mode. The earlier graphite worktree experiments are recorded in the historical baseline below.

Before integration, Stage 3.2 source calculations covered the 14 local theme and mode combinations and eight extra Custom combinations. The minimum ratios were 4.50:1 for checked text and status roles across the solid surfaces and hover/active fills, 3.03:1 for focus and control outlines, and 4.62:1 for text on the primary fill. Wallpaper composition, component-specific effects, and native WebView rendering need separate visual verification.

## Shared activation and visual treatment

Settings presents localized radio choices with a fixed swatch per choice. Selecting a radio passes its stable ID to `App.svelte` through `onAppearanceChange`. The app merges the preference, applies the new CSS custom properties inline to `.app-shell`, and saves JSON in WebView local storage under `fluffytarrot.appearance.v1`. It restores the preference during mount, defaults missing or invalid theme IDs to `lavender-sky`, and keeps the current session choice when storage writes fail. The preview inherits the active shell palette. The swatches describe their choices and can differ from the colors actually applied. [Settings](../src/lib/components/Settings.svelte) · [App shell](../src/App.svelte) · [Preferences](../src/lib/appearance.ts) · [EN/RU/UK labels](../src/lib/i18n.ts)

Unless listed as an exception below, each choice uses these shared treatments from [global CSS](../src/styles.css) and [Settings styles](../src/lib/components/Settings.svelte):

- The sidebar blends `--surface` at 82% with transparency and uses a 14 px backdrop blur. The main panel has a radial tint from `--accent`. The welcome panel uses a 24 px radius, `--line` border, a translucent surface, a fixed dark-purple shadow (`0 22px 65px rgb(39 36 58 / 8%)`), and a .25 s entrance animation. Settings fieldsets have their own fixed shadow and 18 px radius.
- Focus uses a 3 px `--accent` outline with a 3 px offset. Active navigation uses an accent-tinted background and border. The selected theme tile uses an accent border and 1 px accent ring. Primary actions use `--accent` with `--accent-ink`, an accent-tinted shadow, and a brightness lift on hover. Disabled primary buttons use .58 opacity. Error styles generally use `--danger`, with component exceptions below.
- Body text and many controls use `Inter, "Segoe UI", system-ui, sans-serif`. Headings and the wordmark prefer `"Cinzel Decorative", Georgia, serif`. Card labels and reading details also use `Georgia, "Times New Roman", serif`, and palette values use `ui-monospace, monospace`. These stacks are shared by all seven choices. The source declares no webfont loading and tracks no font binaries. Installed fonts and per-glyph fallback determine the rendered faces, including Cyrillic. The root disables font synthesis. [HTML entry](../index.html) · [Global CSS](../src/styles.css) · [Card typography](../src/lib/components/CardPosition.svelte)

## Theme references

Values below are the configured shell tokens, before wallpaper, transparency, gradients, and component overrides. In each row, primary text is `--ink`, secondary text is `--muted`, and the border is `--line`. Names are the displayed English labels. RU and UK names come from the same Settings records via localization. [Palette source](../src/lib/appearance.ts) · [Swatch definitions](../src/lib/components/Settings.svelte)

### Lavender Sky · `lavender-sky`

Light lavender `--background: #EEEBF8` and white `--surface: #FFFFFF`. Primary `#27243A`, secondary `#5C5870`, accent `#596FC1`, border `#D6D1E4`, danger `#A12D46`. The Settings swatch is `#B7ADDD`. Blue tints the shared panel gradient, primary actions, selections, and focus. This preset is the default and supplies the global CSS bootstrap colors.

### Moonlit Ink · `moonlit-ink`

Midnight blue `#171C2B` and slate `#222A3C`. Primary `#F0F3FA`, secondary `#C0C9DC`, accent `#A8C4F2`, border `#48566E`, danger `#FF9BA8`. The swatch is `#26334C`. The shared gradient and selection treatments use pale blue, and primary buttons have dark text. This is a named dark palette with the shared typography and shadows.

### Rose Quartz · `rose-quartz`

Blush `#F5E9ED` and warm off-white `#FFFAFC`. Primary `#382733`, secondary `#685360`, accent `#A84F75`, border `#E4CBD6`, danger `#9E283B`. The swatch is `#D8AAB9`. The shared glow, focus, and active treatments use muted rose, with white primary-action text.

### Forest Oracle · `forest-oracle`

Pale green `#E9EEE7` and ivory `#F9FBF7`. Primary `#20352D`, secondary `#526A5C`, accent `#3B795E`, border `#CBD8CD`, danger `#9C3033`. The swatch is `#6E9D83`. Muted jade colors the shared panel gradient and controls, with white primary-action text.

### High Contrast · `high-contrast`

Black `#000000` and near-black `#111111`. Primary and border `#FFFFFF`, secondary `#F1F1F1`, accent `#FFE600`, danger `#FF8080`. The swatch is `#000000`. The shared interaction rules yield yellow focus and dark text on yellow primary actions. This is a manually selected palette. OS forced-colors behavior has no dedicated app styling.

### Custom · `custom`

The English selector says **Custom**, and the palette editor legend is **Your custom palette**. The picker and six-digit HEX or three-octet RGB inputs update `appearance.custom.background`, `surface`, and `accent` in the same preference record. Reset restores `#EEEBF8`, `#FFFFFF`, and `#7489D8` respectively. Values persist when another palette is selected. The fixed rainbow swatch represents the editable choice. Loading falls back to the default triple if any saved member fails HEX validation. [Palette editor](../src/lib/components/Settings.svelte) · [Validation and defaults](../src/lib/appearance.ts)

The surface determines whether primary text is `#211D2D` or white by relative contrast. Secondary text equals primary text. Surface luminance above 0.38 gives a `#B5AEC5` border, otherwise `#5B5668`. Danger is fixed at `#C23852`. The default custom colors resolve to dark primary and secondary text and the lighter border. The shared effects and states consume the resulting properties, and the preference contains color values only.

### Cyberpunk Neon · `cyberpunk-neon`

Present only in the **uncommitted worktree** changes to `App.svelte`, `appearance.ts`, `Settings.svelte`, `i18n.ts`, and `styles.css`. Graphite `#101319` and `#1B2330`. Primary `#F1F6FF`, secondary `#BCCBDE`, cyan accent `#70F6FF`, border `#66778E`, danger `#FFA3B6`. The swatch blends graphite, cyan, and magenta `#F383D7`, which the shell also exposes as `--neon-secondary`.

The scoped rules select a dark native color scheme and cyan native accent, replace the main panel gradient with cyan and magenta tints, and give the welcome and Settings preview panels a cyan-mixed border and glow. Active navigation and selected theme, deck, and frame tiles get cyan borders and a magenta inset underline. A focused theme radio outlines the entire tile. Disabled buttons are opaque with muted text, a surface fill, and a plain border. Flow errors and error headings use the danger color. With no resolved wallpaper, the shell forces the overlay opacity to 1. The shared typography remains in use. This app preset is separate from the proposed Cyberpunk 2077 theme. [Neon selectors](../src/styles.css) · [Shell wallpaper handling](../src/App.svelte)

## CSS and token coverage

| Layer | Reusable coverage | Limits and exceptions |
| --- | --- | --- |
| Palette contract | `--background`, `--surface`, `--ink`, `--muted`, `--accent`, `--line`, `--danger`, `--accent-ink`, `--accent-text`. Same generator for named and custom choices. | `--dim` aliases muted and `--brass` aliases accent text at the shell, with separate root defaults. Root `--panel` and `--panel-soft` alias surface and have no direct consumers in the audited frontend. |
| Derived accents | `--accent-ink` chooses between `#171426` and white against accent. `--accent-text` uses accent if its ratio against the base surface reaches 4.5, otherwise ink. | Lavender, Rose, and Forest resolve white action text. Moonlit, High Contrast, Neon, and default Custom resolve dark action text. All six named presets retain accent as accent text. Default Custom uses `#211D2D` for accent text. Raw accent still appears directly in other selectors. These rules do not measure composited wallpapers or all interaction states. |
| Global and scoped styles | [`main.ts`](../src/main.ts) loads global CSS. Svelte components own most local structures and inherit shell tokens. `.app-shell` uses `isolation: isolate` for stacking. Neon scopes overrides with `.app-shell[data-theme="cyberpunk-neon"]`. | Unscoped element/class rules and shell-level `!important` rules override some component surfaces, typography, and labels. Cabinet uses `:global()` to reach child artwork components. Stacking isolation does not isolate the CSS cascade. |
| Decorative properties | `--wallpaper-image`, `--wallpaper-opacity`, `--wallpaper-overlay`, `--wallpaper-blur`, `--wallpaper-fit`, and `--wallpaper-position` drive fixed layers. `--ornament-intensity` and `--swatch` are local component properties. | Layout and visual effects still have literal values. Default wallpaper is off with opacity .28 and overlay .72 saved for later use. Default ornament is Floral at .48. Celestial, Lightning, Neon, and Minimal are independent ornament choices. [App shell](../src/App.svelte) · [Ornaments](../src/lib/components/AppOrnament.svelte) |
| Missing shared roles | Color, text, accent and basic stroke roles are already suitable as starting points. | Typography scale, spacing, radius, elevation, scrims, distinct surface levels, success/warning, and semantic hover, focus, selected and disabled states are not centrally tokenized. |

Literal colors still serve different purposes. Preserve the authored palettes of [card frames](../src/lib/components/CardFrame.svelte), [card fallbacks](../src/lib/components/CardPosition.svelte), and [ornaments](../src/lib/components/AppOrnament.svelte). The `neon-cyberpunk` frame, related placeholder treatment, legacy `heartspun_cyberpunk` deck preference, and `cyberpunk_2077_game` artwork deck are separate from the shell theme. Wallpaper selection and Yumiko’s sprite styles also remain independent. [Visual asset registry](../src/lib/visual-assets.ts) · [Cyberpunk deck](../src/lib/cyberpunk-art.svelte.ts) · [Yumiko styles](../src/lib/yumiko-animation.ts)

For UI token cleanup, distinguish authored artwork from fixed control and surface colors. [Question Form](../src/lib/components/QuestionForm.svelte) declares `#171C17` inputs and gold-tinted panels. The shell applies stronger overrides to textareas and selects. [Reading Flow](../src/lib/components/ReadingFlow.svelte), [History](../src/lib/components/ReadingHistory.svelte), and [Reading Result](../src/lib/components/ReadingResult.svelte) include fixed translucent fills, error colors, or incomplete-state borders. [Cabinet](../src/lib/components/CardCabinet.svelte), [Yumiko Chat](../src/lib/components/YumikoChat.svelte), and [Artwork Attribution](../src/lib/components/AssetAttribution.svelte) have literal scrims or artwork label colors. [Settings](../src/lib/components/Settings.svelte), [Spread Chooser](../src/lib/components/SpreadChooser.svelte), and [Wallpaper Gallery](../src/lib/components/WallpaperGallery.svelte) use fixed shadow colors.

## Compatibility checks for a future refactor

- Compare Archive, the reading flow and result, Journal, Cabinet and its viewer, Settings, and Yumiko Chat in each choice. Capture default and upgraded preferences, wallpaper on/off, keyboard focus, selected and disabled controls, and reduced motion. Include all three locales and distinguish shell color changes from independent artwork and ornaments.
- Before mount and outside `.app-shell`, root/body colors and the static HTML theme color remain Lavender defaults. The head advertises `light dark` to the WebView. There is no explicit System/Light/Dark setting or OS color-scheme listener. Verify startup flashes and native control appearance on both WebViews, especially for Moonlit Ink, High Contrast, and dark custom colors. [HTML entry](../index.html) · [App shell](../src/App.svelte)
- Compare Windows WebView2 and Linux WebKitGTK for font and Cyrillic fallback, `color-mix()`, backdrop blur, `:has()` focus, native controls, dialogs, and dropdowns. The native minimum is 800 × 600 and the 218 px rail switches at 760 CSS px. Check scale and zoom when interpreting that gap. The reported Linux layout issue has no confirmed cause in this source baseline. [Tauri configuration](../src-tauri/tauri.conf.json) · [Roadmap](ROADMAP.md)
