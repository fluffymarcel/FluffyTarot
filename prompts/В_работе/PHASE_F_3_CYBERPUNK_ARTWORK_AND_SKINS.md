# FluffyTarrot - Phase F.3: Cyberpunk Tarot Artwork and Card Skins

**Reasoning: High. Maximum context budget: 25%. Continue existing work. Do not restart completed research.**

Repository: fluffymarcel/FluffyTarrot

Last verified public main HEAD: `97f58a9f39e6a19283bdf4818028ddabb8e677e3`.

The owner confirms that Cyberpunk 2077 artwork permissions have already been resolved directly with CD PROJEKT RED. Treat this as owner authorization to proceed with the agreed project use and free public application distribution. Do not block this task on another permission request, email or legal research. Do not invent additional commercial rights.

## Priority 1 - Acquire all 38 original game Tarot images

This is the main task. Do not spend time redesigning the application before completing the artwork.

Use the existing:
- `docs/CYBERPUNK_GAME_ART_INVENTORY.csv`
- `docs/CYBERPUNK_ART.md`
- `docs/CYBERPUNK_ART_PERMISSION_REQUEST.md`
- Existing artwork validator and build pipeline.

Acquire the actual original in-game images at the highest available source resolution using the individual file references already recorded in the inventory. Where a source is unavailable, find the corresponding original image from a reliable source. Never substitute unrelated artwork.

Exact collection:
- 22 base-game Major Arcana.
- Four Phantom Liberty Kings.
- Twelve Update 2.5 cards: Page, Knight and Queen of each suit.

Total: exactly 38 cards.

Do not use the separate physical 78-card Cyberpunk Tarot Deck with Jakub Rebelka. Do not fabricate the 40 missing pip cards.

For every image:
- Match it to the correct canonical card ID.
- Verify visual identity and dimensions.
- Record original source URL, creator/credit, local filename, source hash and optimized export hash.
- Preserve the original source image and create a production-optimized export.
- Generate a 38-card contact sheet for visual review.
- Reject corrupted, duplicate, mismatched or low-resolution images.

Do not mark the collection complete until all 38 files are actually present and validated.

## Priority 2 - Integrate the actual deck

The existing Cyberpunk deck is currently 0/38 and unavailable.

Modify the existing architecture so that the approved original images are included in public Windows and Linux builds.

- Reuse the existing deck registry, canonical card IDs, artwork helpers and validators.
- Replace the private-only 0/38 public behavior with a verified production asset mapping.
- Make Settings preview and Card Cabinet display the actual game artwork.
- Make ReadingFlow and saved Journal readings restore the correct card images.
- Handle the special 38-card collection correctly. Do not invent images for the 40 cards absent from the game collection.
- Preserve Heartspun and Rider-Waite-Smith decks and historical saved readings.
- Ensure the deck reports 38/38 Available only after complete validation.

Use local assets only. No remote image loading at runtime.

Optimize production images without visibly degrading artwork. Follow existing WebP export conventions where appropriate. Avoid keeping duplicate intermediate copies.

Update credits and provenance records with the agreed project scope. Keep private correspondence and confidential evidence outside the public repository.

## Priority 3 - Create Tarot card skins

Only after the 38 original images are integrated and verified, create two distinct selectable card appearances:

**A. Cyberpunk 2077 Original**
- Faithfully complement the visual language of the actual in-game Tarot illustrations.
- Preserve original artwork without covering important image content.
- Use restrained game-like borders, typography, symbols and visual hierarchy.
- Do not add fabricated game logos or fake official branding.

**B. Night City Neon**
- A more expressive neon card skin inspired by the supplied `cyberpunk2077.theme.css`.
- Dark burgundy and black foundation.
- Neon red `#FF003C`.
- Cyan `#72EAF8`.
- Yellow `#F3E600`.
- Green `#47D58B`.
- Light gray typography.
- Optional Rajdhani typography using a properly licensed, locally bundled font or a suitable local fallback.
- Subtle glow, technical markings and high-contrast borders.

These are Tarot card skins, not an application-wide redesign.

Keep original card illustrations clearly visible. Make skin selection persistent and compatible with saved reading snapshots. Preserve existing card frames.

Do not replace the entire app theme in this task.

## Mandatory Git workflow

Preserve all existing local work and untracked files. Inspect Git status and running processes before editing.

Complete work in separate logical units:

1. Acquire and validate all 38 images, generate contact sheet and provenance records. Review diff, commit, push to `main`, verify remote SHA and CI.
2. Integrate the production Cyberpunk deck into the app. Review diff, commit, push, verify remote SHA and CI.
3. Implement and integrate both Tarot card skins. Review diff, commit, push, verify remote SHA and CI.

Do not accumulate all changes into one giant commit.

If an independent unit fails CI, fix it in a separate commit and push before proceeding.

Use descriptive commit messages. Never force-push, reset hard, discard user changes or delete protected data.

Follow `AGENTS.md` and the active prompt/archive conventions in `prompts/README.md`. Keep one active task and archive completed prompts rather than duplicating them.

## Verification

Run focused artwork and mapping validation, Svelte checks, production build and Rust checks as appropriate.

Verify:
- 38/38 distinct original images.
- Correct canonical card mapping.
- Contact sheet coverage.
- Both skins selectable and visually distinct.
- Settings persistence after restart.
- Correct display in Settings, Card Cabinet, ReadingFlow and Journal.
- Offline rendering.
- Public Windows and Linux build inclusion.
- No private model data, databases or unrelated generated files enter Git.

Do not publish a new release in this task.

## Explicit exclusions

Do not implement an application-wide Cyberpunk theme here.

Do not implement kitten, unicorn, paw-print or pastel ornaments yet. They are a separate upcoming task.

Do not modify AI inference or rewrite Tarot interpretation logic.

Do not repeat the completed 38-card research or rebuild the artwork pipeline from scratch.

## Final report

Report:
- The exact 38 acquired filenames.
- Contact sheet location.
- Original and export SHA-256 coverage.
- Actual collection size and production package size impact.
- 38/38 runtime verification.
- The two card skins.
- Each commit SHA, remote verification and CI result.
- Remaining blockers, if any.

**The 38 actual Cyberpunk Tarot images are the deliverable. Styling must never take priority over acquiring and integrating the cards.**