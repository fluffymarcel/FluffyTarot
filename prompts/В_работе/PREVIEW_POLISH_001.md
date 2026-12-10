# FluffyTarrot - Preview Polish 001

**Reasoning: High. Maximum context budget: 25%. Continue existing work. No broad audits, no unrelated refactoring.**

Repository: `fluffymarcel/FluffyTarrot`

Expected GitHub main HEAD: `97f58a9f39e6a19283bdf4818028ddabb8e677e3`

The public `v0.1.0` release is complete. The owner now wants to polish the actual product, not rebuild its foundation.

## Workflow rules

- Inspect actual Git status, branch, HEAD and active processes before editing.
- Preserve every user change and untracked file.
- Follow `AGENTS.md` and `prompts/README.md`.
- Keep one canonical active task in `prompts/В_работе/`; archive completed prompts in `prompts/Старые_промпты/`. Do not duplicate prompts or delete history.
- Use context efficiently. Do not re-read the whole repository.
- Reuse the canonical build environment.
- No AI-generated images, remote UI images or new dependencies without a demonstrated need.

**Mandatory Git rule:** Every independently completed work unit must have its own diff review, focused verification, descriptive Git commit and normal push to `main`. Verify the remote SHA and GitHub Actions result before starting the next work unit. Never accumulate one large uncommitted batch. If a pushed change fails CI, fix it in a separate commit and push again.

## Work unit A - Fix update checking

The Settings screenshot shows a GitHub rate-limit error.

The current implementation queries the unauthenticated paginated REST Releases API. Replace desktop update discovery with the official direct latest-release asset URL:

`https://github.com/fluffymarcel/FluffyTarrot/releases/latest/download/FluffyTarrot-release-manifest.json`

GitHub officially supports this URL pattern for downloading manually uploaded assets from the latest release.

Requirements:
- Do not call the GitHub REST Releases API from the desktop application.
- No embedded tokens or authentication.
- Follow redirects safely with HTTPS and a strict host allowlist for the expected GitHub asset/CDN domains.
- Preserve timeouts, response size limits, version validation and safe URL validation.
- Extend the canonical release manifest generator to include schema version, release version, publication/build timestamp, release notes and canonical release URL.
- Source notes from the matching CHANGELOG entry; never invent them.
- Keep backward compatibility with the existing v0.1.0 manifest, which contains version and package integrity data but does not yet contain all new metadata fields.
- Compare semantic versions correctly.
- Show release notes as escaped plain text. Never inject HTML.
- Handle missing assets, malformed metadata, offline access, timeouts, HTTP errors and server retry information.
- Respect `Retry-After` and rate-limit reset information if a server provides them.
- Remove unnecessary `.no_proxy()` behavior if it prevents normal system proxy configuration.
- Keep manual checks independent from the 24-hour automatic interval.
- Do not change stable/prerelease channel semantics.

Test the existing v0.1.0 latest manifest against the installed application version. It must report the correct current-version state without using the REST API.

Commit, push, verify remote SHA and wait for CI before proceeding.

Commit message: `fix(updates): use latest release manifest`

## Work unit B - Add a complete Cyberpunk-inspired application theme

The existing `neon-cyberpunk` is only a card frame, not an application theme.

Add a separate `cyberpunk-neon` theme to the existing appearance system.

Visual direction:
- Deep graphite and near-black background.
- Distinct dark panels and readable text.
- Neon cyan primary accent.
- Magenta secondary decorative highlights.
- Restrained glow and illuminated borders.
- Consistent buttons, inputs, selection states, previews and focus indicators.
- Proper contrast and readable disabled/error states.

Localize the theme name and description in EN/RU/UK.

Preserve all existing themes and saved preferences. Add the new theme to preference validation and persistence without breaking existing saved settings.

This is an original cyberpunk-inspired UI theme. Do not add Cyberpunk 2077 logos, copyrighted game artwork or remote assets.

Verify the theme in the main app, Settings, navigation, cards and reading flow.

Commit, push and verify CI before proceeding.

Commit message: `feat(appearance): add cyberpunk neon theme`

## Work unit C - Add five original ornamental styles

The current five styles are Floral, Celestial, Lightning, Neon and Minimal. A small paw detail inside Floral is not a substitute for independent ornamental styles.

Add five selectable styles:

1. `paw-trails` - repeated pawprints following a curved decorative path.
2. `paws-and-hearts` - a visibly different pawprint composition with hearts.
3. `kitten-garden` - original kitten silhouettes, ears, tails, whiskers, yarn and delicate flowers.
4. `unicorn-dreams` - original unicorn profiles or horns, flowing manes, stars and hearts.
5. `pastel-magic` - rainbows, clouds, moons, sparkles and small decorative details.

Use hand-authored inline SVG paths and CSS, consistent with the existing `AppOrnament.svelte` architecture.

Do not generate raster artwork, download third-party images or use AI-generated assets.

Requirements:
- Each style must be immediately distinguishable, not merely a changed label or swatch.
- Implement the artwork for all existing placements: sidebar, header and Settings preview.
- Four-corner compositions must remain balanced when mirrored.
- Sidebar patterns must remain decorative and subtle, not obstruct navigation.
- Add distinct Settings swatches for every style.
- Add localized names in EN/RU/UK.
- Extend `OrnamentStyle` and `loadAppearance` validation.
- Persist selections and restore them after restart.
- Preserve all existing appearance preferences and legacy values.
- Maintain reduced-motion behavior, accessibility and small-screen rendering.

Commit, push and verify CI separately from Work unit B.

Commit message: `feat(appearance): add paw kitten unicorn ornaments`

## Explicit exclusions

Do not try to include the 38 Cyberpunk 2077 game illustrations in this task.

The existing rights inventory reports 0/38 acquired originals and 0/38 authorized for redistribution. Do not scrape community image pages, copy game archive textures, invent credits or change the permission status.

Keep the deck honestly unavailable until approved originals and written distribution rights exist.

Do not modify AI inference, Tarot interpretation logic, saved-reading data, databases or the existing release tag.

Do not publish a new release in this task.

## Final report

For each work unit provide:
- Exact changes.
- Commit SHA and GitHub main verification.
- CI run URL and final conclusion.
- Focused checks performed.
- Any known issue.

Also report the final worktree size and confirm no model files, protected data, generated packages or temporary environments entered Git.

The result should be three independently reviewed and pushed improvements, not one large mixed commit.
