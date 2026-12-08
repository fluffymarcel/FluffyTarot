# Product

FluffyTarrot is an offline-first tarot desktop companion for Windows and Linux. Yumiko, a calm anthropomorphic silver fox, guides users from a question through a considered reading and practical reflection. She/her pronouns and feminine grammatical forms are used for Yumiko in English, Russian, and Ukrainian.

## Product commitments

- The deterministic tarot path works without AI, an account, or an internet connection.
- Tarot is symbolic reflection, not a guarantee, probability estimate, or substitute for professional medical, legal, or financial advice.
- Readings explain the question understanding, spread, cards and positions, relationships, and combined interpretation.
- A reading is a structured event; a chat is a separate conversation that may contain multiple readings.
- User context stays isolated within its chat. Optional external AI requires explicit consent and receives only relevant, bounded context.
- Shipped artwork is human-created, local, and used within the recorded rights scope. No AI-generated tarot art is used.

## Current state

The repository includes a 78-card Rider-Waite-Smith knowledge catalog, local reading flow and history, secure drawing, a local Heartspun visual deck, EN/RU/UK localization, and a first Task 011 appearance redesign. The app shell offers six local themes and one default-off artwork-author label preference. Reading snapshots remain separate from appearance preferences. Runtime behavior for the Task 011 changes has not been built or manually verified; see [ROADMAP.md](ROADMAP.md).

The 78 production JPEGs currently match the original source files byte-for-byte. Artwork source links and creator details remain available in the root [CREDITS.md](../CREDITS.md) and through the expandable card information. Private wallpapers and mascot art are not installed. Font files were not bundled because the official source could not be reached from the authoring environment.
