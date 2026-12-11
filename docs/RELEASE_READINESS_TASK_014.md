# Task 014 Release Readiness

## Product behavior

- Classic interpretation is deterministic and local. The base package ships
  without model weights. The optional Local AI Manager can run a separately
  installed model on the device and remains experimental. Question
  classification and spread synthesis use the user's saved question, saved
  card snapshot, localized knowledge catalog, spread positions, and curated
  card/spread relations. A rebuilt interpretation keeps the saved draw.
- Competitive and rank questions ask for missing current progress, target, or
  timeframe in English, Russian, and Ukrainian, including informal gaming
  language. A rank-goal question cannot be drawn until clarified or explicitly
  continued with limited context. The limited-context result states that the
  app does not infer rank, MMR, win rate, playtime, or timeline.
- Goal-progress questions use the dedicated Goal Progress spread as the first
  recommendation when available; choosing a one-card spread remains the user's
  choice. Competitive interpretations use the saved Goals and Competition
  meaning and position-specific reflection. They do not calculate or guarantee
  rank outcomes.
- A single-card synthesis now adds the card's context-specific reflection and
  practical step instead of repeating its contextual meaning. The interpretation
  cache version is advanced so stale generic results are not reused.
- Regression case: “Апну ли титана в доте?” now maps to Goals and Competition
  and asks for current rank/MMR and timeframe. The Five of Swords interpretation
  addresses team coordination and costly competitive choices rather than
  relationship trust. Relationship questions remain relationship-focused.
- Safety notices remain active for medical, legal, consequential financial,
  sensitive identity, third-party private-thought, certainty, and future
  prediction questions.

## Distribution

- Windows distribution is a ZIP containing one portable executable, this
  runtime/readme guidance, and `CREDITS.md`. It is not an installer. Its
  database is kept in the writable `app-data` directory beside the executable;
  keep and back up that folder. Appearance preferences remain in the Windows
  user profile. Windows requires the Microsoft Edge WebView2 Evergreen Runtime;
  it is not bundled.
- Linux x86_64 packages are AppImage, DEB, RPM and Pacman. WebKitGTK 4.1
  compatibility and runtime dependencies still require acceptance on real hosts.
- The owner authorized `v0.1.0` and `v0.1.1` Preview publication after
  frontend, Rust, artwork, packaging and integrity gates pass. The workflow
  checks the five uploaded packages against the integrity manifest before making
  the release public on the stable update channel. Other tags retain the separate
  manual acceptance gate.

## Desktop runtime acceptance

Windows Portable passed launch, save and restore, executable replacement, and
folder relocation checks. The Linux packages passed CI. Linux desktop runtime
acceptance remains open. Use this checklist for further runtime validation.

1. Run the extracted Windows ZIP from outside the repository and confirm the
   app opens, saves a reading, restarts, and restores the same cards/order/
   orientations/positions.
2. Check EN/RU/UK, retry interpretation without redrawing, settings persistence,
   card cabinet/archive navigation, external links, and deletion/history
   consistency.
3. Check a disposable profile with interrupted-save and historical-data error
   scenarios. Do not use the owner's real database for fault injection.
4. Test the AppImage on the oldest intended supported Linux distribution.
5. Confirm the AppImage launches and that history remains usable offline.

## Known artwork and font limits

Heartspun Tarot and Rider–Waite–Smith (1909) are included as separate local visual
decks with 78 cards each. Cyberpunk 2077 ships with 38 authorized in-game
illustrations. The other 40 cards use the illustration fallback. Yumiko artwork
remains pending authorized originals and attribution. The UI uses system font
fallbacks for Cinzel Decorative and Inter. The owner confirmed the app icon's redistribution permission.

## Update check release gate

In Settings, confirm the app shows its packaged version and preserves the
automatic-check preference after restarting. A startup check runs in the
background at most once per 24 hours. A manual check can run earlier. Verify
offline startup and check the status in EN, RU, and UK. When a newer stable
release exists, verify its version, publication date, plain-text notes, and
official GitHub link. The Windows Portable ZIP remains a manual download.
