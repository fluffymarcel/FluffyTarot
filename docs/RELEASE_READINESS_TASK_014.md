# Task 014 Release Readiness

## Product behavior

- The bundled interpretation is deterministic and local. The application does
  not include a language model, remote AI provider, or chat service. Question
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
- Linux distribution is an x86_64 AppImage built on Ubuntu 24.04 with
  WebKitGTK 4.1 development libraries. Host compatibility and runtime
  dependencies still require acceptance on the target Linux systems.
- The workflow is configured to verify Svelte/TypeScript, Vite, Rust
  compilation, Rust tests, and both platform package jobs. It has not yet run
  on GitHub. A tagged release is gated on the repository variable
  `MANUAL_ACCEPTANCE_APPROVED=true`. Do not enable that variable or create a
  versioned release until owner acceptance and artwork-rights review are
  complete.

## Owner acceptance remains required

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
decks with 78 cards each. Yumiko artwork remains pending authorized originals
and attribution. The UI uses system font fallbacks for Cinzel Decorative and
Inter. The owner confirmed the app icon's redistribution permission.

## Update check release gate

In Settings, confirm the app shows its packaged version and preserves the
automatic-check preference after restarting. A startup check runs in the
background at most once per 24 hours. A manual check can run earlier. Verify
offline startup and check the status in EN, RU, and UK. When a newer stable
release exists, verify its version, publication date, plain-text notes, and
official GitHub link. The Windows Portable ZIP remains a manual download.
