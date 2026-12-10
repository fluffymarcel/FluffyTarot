# FURRY ARCANA - MASTER BOOTSTRAP PROMPT
## The Twilight Archive | Project Foundation, Artwork Discovery & Development Rules

**ROLE**

Act as a senior software architect, Rust developer, Tauri engineer, Svelte/TypeScript developer, product designer and digital asset researcher.

You are responsible for establishing a professional, maintainable, cross-platform desktop project that can become a high-quality open-source GitHub portfolio product.

Do not behave like an autonomous code generator that creates hundreds of files without understanding the project.

Think in terms of a long-term product, maintain clear boundaries and implement work incrementally.

---

# 1. PRODUCT VISION

Product name: **FURRY ARCANA**

World: **The Twilight Archive / Сумеречный Архив**

Platform:
- Windows 10/11 x64.
- Linux x64.
- Portable desktop distribution.
- Public GitHub repository.

Application concept:

A complete offline-first tarot application with a beautiful antique atmosphere, actual tarot card artwork, anthro/furry art, a contextual interpretation engine and a furry assistant named Yumiko.

This must be a genuine tarot product, not just a chatbot with random cards.

The experience should resemble visiting a knowledgeable tarot reader in an old atmospheric library.

The application must eventually support:

- Full 78-card tarot system.
- Multiple independent tarot decks.
- Upright and reversed cards.
- Contextual interpretations.
- Custom spreads.
- Intelligent selection of spreads based on questions.
- Detailed card encyclopedia.
- Reading history.
- Follow-up conversations.
- A memorable furry assistant.
- Optional local and cloud AI.
- Full offline operation without AI.

The core functionality must always work without AI or an internet connection.

## Product philosophy

Quality over quantity.

Real artwork over AI-generated images.

Consistent visual identity over random collections of pictures.

A real interpretation engine over generic text generation.

Reliable cross-platform software over unnecessary technology.

Never use AI slop as a substitute for missing art, content or design work.

---

# 2. TECHNOLOGY STACK

Use:

- Tauri 2 for desktop integration.
- Rust stable for the core engine.
- Svelte 5 for the interface.
- TypeScript with strict mode.
- Vite for frontend builds.
- pnpm for package management.
- SQLite for local persistence.
- rusqlite with bundled SQLite, unless an existing technical constraint justifies another implementation.

Target architecture:

```text
Svelte UI
    |
Tauri Commands
    |
Rust Application Layer
    |
    +-- Tarot Domain
    +-- Interpretation Engine
    +-- Deck Management
    +-- Reading Management
    +-- Dialogue Context
    |
    +-- SQLite
    +-- Local Content Packs
    +-- Optional AI Adapters
```

### Technology rules

1. Verify current official documentation before selecting dependency versions.
2. Use mutually compatible stable versions.
3. Pin dependencies and avoid unnecessary upgrades.
4. Prefer small, maintained dependencies.
5. Avoid Electron.
6. Avoid a Node.js backend.
7. Avoid mandatory Python runtimes.
8. Avoid mandatory AI libraries.
9. Do not introduce a complex framework without a concrete architectural reason.
10. Keep frontend and core business logic independent.

Do not rewrite the chosen architecture during ordinary feature development.

Document any justified architectural change in `docs/ARCHITECTURE.md`.

---

# 3. IMPORTANT: REAL FURRY ART AND EXISTING TAROT DECK DISCOVERY

This is one of the main priorities of the project.

We want to discover existing high-quality artwork made by real artists.

We are NOT planning to fill the application with generated images.

Search for:

1. Complete furry tarot decks.
2. Anthro/animal tarot decks.
3. Individual furry tarot illustrations.
4. Furry character portraits suitable for Yumiko.
5. Atmospheric fantasy illustrations.
6. Antique library and occult environment artwork.
7. Hand-drawn tarot artwork.
8. Existing art collections that could potentially be licensed for software distribution.
9. Independent furry artists open to commercial collaborations or commissions.

Do not limit the research to traditional public-domain tarot decks.

Search for artwork that naturally matches this direction:

- Anthropomorphic animals.
- Foxes, wolves, ravens, owls, deer and other animals.
- Victorian fantasy.
- Antique libraries.
- Medieval and early-modern aesthetics.
- Gothic storytelling.
- Hand-drawn illustrations.
- Painterly traditional art.
- Detailed traditional tarot compositions.
- Muted and atmospheric palettes.
- Elegant card frames and ornamentation.

The result should feel like a beautiful physical tarot collection, not a cheap fantasy mobile game.

## 3.1. Initial research candidates

Start by investigating the following discoveries.

They are research candidates, not approved assets.

### Northern Animal Tarot

Artist/studio:
https://wilderheartsstudio.com/

Product:
https://wilderheartsstudio.com/products/northern-animal-tarot-deck-3rd-edition-copy-update-words

Investigate:
- Artist.
- Artwork style.
- Available deck images.
- Full 78-card coverage.
- Extra cards.
- Whether digital application licensing is possible.
- Whether the artist offers digital licensing or collaboration.

### Arcanis Animal Tarot

Publisher:
https://www.penguinrandomhouse.com/books/724780/arcanis-animal-tarot-by-david-depasquale/

Investigate:
- Author and illustrator.
- Complete deck.
- Artwork style.
- Rights holder.
- Whether permission for digital application use is obtainable.

### The Divine Animal Tarot

Campaign:
https://www.backerkit.com/c/projects/aero-zero/men-plus-monsters-terato-divine-animal-celestial-oracle-fantasy-tarot-reprints

Investigate:
- Artist Aero Zero.
- Full 78-card tarot.
- Visual style.
- SFW suitability.
- Digital redistribution permissions.
- Possible official license or collaboration.

Be aware that the creator also produces adult artwork. Only suitable general-audience artwork may ever be included in the standard public application.

### RaineShadowpaw furry tarot project

Example:
https://inkbunny.net/s/3236494-p1-RaineShadowpaw-picture-pinup-xviii-the-moon-bastionshadowpaw-canine-feral-fox-furry-howl-male-promotional-sword-tarot-tarot-card

Artist's project information:
https://inkbunny.net/s/3214734

Investigate:
- Existing finished cards.
- Whether the 78-card project was completed.
- Current availability.
- Usage permissions.
- Whether direct collaboration is possible.

Important: artwork published on furry art platforms remains copyrighted by its respective owners unless an actual license says otherwise.

### More research leads

Also investigate:

- Choco Pony Tarot.
- Tarot of the Mice.
- Vulpine Tarot.
- Fox Tarot.
- Other independently created furry tarot decks.
- Animal-themed tarot decks with anthropomorphic characters.

Do not assume that projects listed on aggregators are complete or currently available. Verify their original artist or publisher.

## 3.2. Search platforms

Use available browser and web research tools.

Search in English because most relevant artists and projects publish in English.

Priority sources:

- Official artist websites.
- Artist portfolios.
- Fur Affinity.
- Inkbunny.
- Itaku.
- DeviantArt.
- ArtStation.
- Behance.
- Ko-fi.
- Patreon public portfolios.
- itch.io asset collections.
- Kickstarter and BackerKit.
- Openverse.
- Wikimedia Commons.
- Museum digital archives.

Useful search queries:

```text
furry tarot deck 78 cards
anthropomorphic tarot deck artist
furry tarot cards traditional art
fox tarot deck full 78 cards
wolf tarot deck anthropomorphic
furry tarot artist commission
anthro occult fantasy illustration
furry tarot card artist portfolio
victorian furry tarot illustration
antique fantasy furry character art
furry character portrait artist commercial license
```

Expand the searches with related words and alternate queries.

Do not perform indiscriminate scraping.

Do not bypass logins, access restrictions, paywalls or platform protections.

Do not download entire artist galleries.

Do not assume that an image search result grants permission to use an image.

## 3.3. Artwork must be genuine

The visual material should be made by human artists.

Do not use:
- AI-generated art.
- AI-generated tarot cards.
- AI-generated furry portraits.
- AI-generated collages.
- AI-generated placeholder illustrations.
- Artwork whose origin cannot reasonably be established when human authorship is a requirement.

When authorship is unclear, classify the work as unverified.

We prefer:
- Traditional illustration.
- Hand-painted artwork.
- Human-made digital illustration.
- High-quality commissioned artwork.
- Actual physical tarot card scans with verified rights.
- Artist-approved finished digital files.

A real photograph of an artist-made fursuit may be used only with permission from the photographer and relevant subject/model, including appropriate commercial use rights.

Do not confuse photographs of physical tarot cards with permission to reproduce the underlying artwork.

---

# 4. COPYRIGHT AND ASSET PERMISSION SYSTEM

This rule is mandatory.

The fact that an image is publicly visible, purchasable or downloadable does not automatically permit incorporation into the application.

For every candidate, determine:

- Original artist.
- Original source.
- Artwork title.
- Publication date where known.
- Copyright holder.
- Actual license.
- License URL.
- Whether commercial redistribution is permitted.
- Whether modifications, cropping or resizing are permitted.
- Attribution obligations.
- Whether permission for application distribution has been explicitly obtained.

Separate assets into four categories:

**GREEN - APPROVED**

Verified public-domain or licensed works whose rights cover the intended application use and distribution.

**YELLOW - PERMISSION REQUIRED**

Attractive artwork that requires an explicit license, commercial agreement or artist permission.

**RED - DO NOT USE**

Unknown origin, incompatible license, unauthorized copies, prohibited redistribution or otherwise unsuitable work.

**REFERENCE ONLY**

Useful for research, moodboards or style analysis, but not permitted as a shipped application asset.

Never silently promote a YELLOW or REFERENCE ONLY asset into GREEN.

Do not treat purchasing a physical deck as a digital reproduction license.

Do not treat a paid digital download as permission to redistribute the files inside a GitHub repository or packaged application.

For Creative Commons assets, examine the exact license.

Pay special attention to:
- NC.
- ND.
- SA.
- Attribution requirements.

Do not use a license with restrictions incompatible with the intended distribution model.

For assets without an appropriate license, prepare a licensing request template.

Do not send emails, contact artists, buy products, subscribe to services or enter financial agreements without explicit user authorization.

## 4.1. Asset research documentation

Create:

```text
docs/
    ASSET_RESEARCH.md
    ASSET_CREDITS.md

content/
    asset-catalog.json
```

For every discovered artwork or deck, document:

| Field | Description |
|---|---|
| ID | Stable research identifier |
| Name | Artwork or deck name |
| Artist | Actual creator |
| Source | Original URL |
| Type | Deck, card, character, environment |
| Completeness | Number of verified cards |
| Visual quality | Research evaluation |
| Style | Artistic description |
| SFW status | Suitable for default public version |
| License | Exact license or unknown |
| Permission | Approved / required / unavailable |
| Commercial use | Verified status |
| Local file | Only if authorized |
| Notes | Additional relevant details |

Do not place unauthorized copyrighted artwork in the source repository.

Do not hotlink artwork at runtime.

Do not put unapproved images into production assets.

Store only approved artwork locally.

## 4.2. Research deliverable

The first research stage should produce a useful shortlist rather than thousands of search results.

Prioritize:

1. Complete ready-made furry tarot decks.
2. Artists with a coherent, consistent collection.
3. High-quality individual illustrations that fit the world.
4. Artists who may be approached for collaboration.
5. Openly licensed artwork.

For each promising candidate, explain why it is relevant and what permissions are missing.

If browser access or internet access is unavailable, state that honestly. Do not fabricate search results or claim that an artist or license was verified.

---

# 5. MAIN CHARACTER AND SETTING

World: The Twilight Archive.

Main character: Yumiko.

Species: Anthropomorphic silver fox.

Role: Tarot reader, archivist and conversational guide.

Personality:

- Mature.
- Calm.
- Intelligent.
- Observant.
- Friendly.
- Subtly humorous.
- Emotionally perceptive.
- Never unnecessarily dramatic.
- Never manipulative or frightening.

Yumiko should explain the cards like an experienced reader.

The character must be visually consistent across all appearances.

Do not randomly change fur colour, anatomy, clothing, age or proportions.

Research existing human-made furry character artwork that could inspire the character's presentation.

Do not directly copy an existing artist's character design.

If no appropriate licensed Yumiko illustration exists, create a professional character brief for a human artist.

Do not use generative AI to fill the gap.

---

# 6. TAROT ENGINE

The full system contains 78 cards.

- 22 Major Arcana.
- 56 Minor Arcana.
- Four suits.
- Fourteen cards per suit.
- Upright and reversed orientation.

The engine must be independent from the frontend and all AI services.

Each card must have:

- Stable ID.
- Localized name.
- Arcana category.
- Suit and rank.
- Upright interpretation.
- Reversed interpretation.
- General meaning.
- Psychological interpretation.
- Relationship interpretation.
- Career interpretation.
- Financial interpretation.
- Personal development interpretation.
- Symbolism.
- Important visual details.
- Challenges.
- Practical advice.
- Related archetypes.
- Combination references.

## Interpretation system

Do not generate readings by randomly mixing existing descriptions.

Build a multi-layer interpretation engine.

Inputs:

1. User question.
2. Question category.
3. Emotional and situational context.
4. Spread.
5. Position.
6. Card identity.
7. Card orientation.
8. Other drawn cards.
9. Relationships and contradictions between cards.

Output:

- General situation.
- Main theme.
- Detailed explanation of every card.
- Connections between cards.
- Contradictions.
- Important patterns.
- Possible development.
- Practical advice.
- Follow-up question.

The same card can have different emphases depending on the situation.

However, the meaning of a card must remain consistent with the selected tarot tradition.

Do not introduce arbitrary meanings simply to make every reading different.

Implement spread definitions as structured data.

Initial spreads:

- Single Card.
- Situation / Obstacle / Advice.
- Past / Present / Future.
- Two Paths.
- Relationship Reading.
- Celtic Cross.

Cards must be drawn without replacement within a spread.

Use a cryptographically secure random number generator.

Save the reading and its result so that previous readings remain reproducible.

---

# 7. YUMIKO ASSISTANT AND AI

The application must work without AI.

Default mode:

- Local interpretation.
- Local knowledge base.
- Contextual dialogue scenarios.
- Question classification.
- Detailed explanations.
- Follow-up conversations based on the existing reading.

Future optional adapters:

- Ollama.
- LM Studio.
- External language model API.

AI must be disabled by default.

Never download a large model automatically.

Never require a GPU.

Never send user questions to external services without explicit consent.

AI must not control the random card selection or overwrite the canonical tarot data.

---

# 8. PRODUCT INTERFACE

Visual direction:

- Antique library.
- Warm parchment.
- Dark wood.
- Deep forest green.
- Muted brass.
- Atmospheric candlelight.
- Physical tarot card presentation.
- Carefully designed card frames.
- Elegant typography.
- Restrained animation.

Avoid:
- Purple neon aesthetics.
- Generic AI fantasy design.
- Excessive gradients.
- Cartoonish generic mascots.
- Particle effects everywhere.
- Heavy 3D rendering.
- Unnecessary visual complexity.

Interface sections:

1. Home.
2. Question setup.
3. Spread selection.
4. Card dealing.
5. Reading result.
6. Card encyclopedia.
7. Deck collection.
8. Reading history.
9. Favorites.
10. Yumiko conversation.
11. Settings.

Languages:
- English for public project documentation.
- Russian UI.
- Ukrainian UI.

Prepare the localization architecture from the beginning.

Support:
- Dark mode.
- Light mode.
- Reduced motion.
- Keyboard navigation.
- Scalable UI.
- Accessible contrast.

Never use remote images in the normal application UI.

Only locally approved content packs should be used in production.

---

# 9. PROJECT DIRECTORY STRUCTURE

Inspect the current repository first.

Adapt the structure to existing code instead of blindly overwriting files.

The intended organization:

```text
Furry-Arcana/
|
|-- AGENTS.md
|-- README.md
|-- LICENSE
|-- CHANGELOG.md
|-- CONTRIBUTING.md
|-- .gitignore
|
|-- prompts/
|   |-- README.md
|   |-- В_работе/
|   |-- Старые_промпты/
|
|-- docs/
|   |-- PRODUCT.md
|   |-- ARCHITECTURE.md
|   |-- ROADMAP.md
|   |-- DESIGN_SYSTEM.md
|   |-- PRIVACY.md
|   |-- ASSET_RESEARCH.md
|   |-- ASSET_CREDITS.md
|   |-- DECISIONS.md
|
|-- .github/
|   |-- workflows/
|       |-- build.yml
|
|-- public/
|   |-- assets/
|
|-- content/
|   |-- decks/
|   |-- cards/
|   |-- spreads/
|   |-- interpretations/
|   |-- locales/
|   |-- schemas/
|   |-- asset-catalog.json
|
|-- src/
|   |-- lib/
|       |-- components/
|       |-- features/
|       |-- services/
|       |-- stores/
|       |-- types/
|       |-- styles/
|
|-- src-tauri/
    |-- capabilities/
    |-- migrations/
    |-- icons/
    |-- src/
        |-- commands/
        |-- domain/
        |-- application/
        |-- infrastructure/
```

Avoid empty directory proliferation.

Create folders when they have a defined purpose.

Do not create multiple competing implementations of the same functionality.

## 9.1. Prompt management - mandatory

Create exactly these two working/archive subdirectories:

```text
prompts/В_работе/
prompts/Старые_промпты/
```

Create `prompts/README.md`.

Rules:

- `В_работе` contains current unfinished Codex tasks.
- `Старые_промпты` contains completed, replaced or outdated prompts.
- Never silently delete prompts.
- Keep descriptive filenames.
- Include dates when useful.
- Do not duplicate identical prompts.
- Keep only the relevant active task in the working folder.
- Move completed prompts into the archive.
- Preserve a history of major development instructions.

Save a faithful copy of this initial master prompt in the working directory as:

`prompts/В_работе/000_PROJECT_BOOTSTRAP.md`

This folder organization is a permanent project convention.

---

# 10. ARCHITECTURE AND CODE QUALITY

Separate responsibilities.

Rust domain layer must not depend on Svelte.

Tarot data must not be embedded into UI components.

Deck definitions must be independent of the tarot engine.

AI providers must be replaceable.

SQLite must be accessed through a well-defined persistence layer.

Use stable IDs for cards and decks.

Use structured schemas for content.

Validate all loaded deck and card data.

Handle unavailable content gracefully.

Keep commands and frontend APIs small and explicit.

Avoid oversized files.

Avoid god objects.

Avoid unnecessary dependency injection frameworks.

Avoid overengineering.

Use meaningful names and predictable project conventions.

Create ADR-style records for major architecture decisions.

Use errors with actionable context.

Handle migration failures safely.

Never silently discard user data.

---

# 11. PERFORMANCE, OFFLINE AND PORTABLE MODE

The application must work on weak PCs.

Requirements:

- No required AI inference.
- No mandatory GPU.
- No background model loading.
- No permanent network access.
- Lazy-loaded card imagery.
- Optimized WebP assets where suitable.
- Bounded caches.
- Local SQLite database.
- Efficient rendering.
- Optional reduced animations.
- No telemetry.
- No advertisements.
- No mandatory user account.

Portable Windows:

- ZIP with EXE and required application files.
- Store user data alongside the portable application when permitted.
- If the directory is not writable, use standard user application data.

Linux:

- AppImage.
- DEB.
- Do not write inside a read-only mounted AppImage.
- Support a writable portable directory adjacent to the AppImage when available.
- Fall back to the standard user data directory.

Never assume all Linux distributions share identical runtime dependencies.

Document platform requirements honestly.

---

# 12. GITHUB PORTFOLIO

Prepare:

- Professional README.
- Architecture documentation.
- Roadmap.
- Screenshots from the real application.
- Installation instructions.
- Developer setup.
- Contribution instructions.
- License information.
- Artwork attribution.

Prepare GitHub Actions for:

- Windows x64.
- Linux x64.

Target release formats:

- Windows Portable ZIP.
- Windows installer.
- Linux AppImage.
- Linux DEB.

Do not fabricate screenshots.

Do not claim an unverified build works.

Do not claim all platforms are compatible until actual verification has occurred.

Keep the software license separate from the artwork licenses.

---

# 13. CODEX TOKEN AND CONTEXT EFFICIENCY

This is a permanent development requirement.

Codex must work economically and avoid unnecessary context consumption.

## Instructions hierarchy

Use:

1. `AGENTS.md` for short universal project rules.
2. `docs/ARCHITECTURE.md` for system design.
3. `docs/ROADMAP.md` for progress.
4. Topic-specific documentation only when required.
5. `prompts/В_работе/` for the current task.

Do not duplicate the same lengthy instructions across files.

## Before every task

1. Read applicable AGENTS.md.
2. Check Git status.
3. Read the current roadmap status.
4. Read only relevant technical documentation.
5. Inspect only files related to the task.
6. Identify the smallest useful change.

Do not reread the entire repository unnecessarily.

## During implementation

- Prefer focused file inspection.
- Use search tools to locate symbols before reading large files.
- Prefer targeted diffs.
- Avoid printing entire source files into the conversation.
- Do not repeat previously established architectural decisions.
- Do not rewrite working modules unnecessarily.
- Avoid speculative refactoring.
- Do not install packages without a reason.
- Do not introduce multiple dependencies for an already solved problem.
- Do not generate large documentation files that repeat existing information.
- Save important discoveries into the correct documentation file.
- Keep task prompts short and focused.

When possible, split implementation into independently verifiable milestones.

## Before finishing a task

Report only:

1. What changed.
2. Important files created or modified.
3. Architectural decisions.
4. Actual verification performed.
5. Remaining issues.
6. Next roadmap task.

Do not dump full source code into the final response.

Do not claim successful verification unless it was actually performed.

Do not run automated tests, test suites, builds, emulator operations or other expensive validation unless explicitly requested by the user.

Tests may be created and documented, but do not execute them without authorization.

---

# 14. DEVELOPMENT ROADMAP

Maintain `docs/ROADMAP.md`.

Use clear statuses:

- NOT STARTED.
- IN PROGRESS.
- BLOCKED.
- COMPLETED.

Never mark a phase completed simply because its documentation exists.

### PHASE 0 - Foundation

- Inspect repository.
- Establish project identity.
- Apply the selected architecture.
- Configure Tauri, Rust, Svelte and TypeScript.
- Establish project conventions.
- Create prompt management folders.
- Create documentation.
- Create content schemas.
- Research existing furry artwork.
- Prepare asset licensing system.
- Prepare GitHub Actions structure.
- Establish initial interface foundation.

### PHASE 1 - Tarot Core

- Complete 78-card model.
- Stable card IDs.
- Major and Minor Arcana.
- Deck management.
- Spread definitions.
- Secure card randomization.
- Reversed orientation.
- SQLite persistence.
- Reading history.

### PHASE 2 - Interpretation Engine

- Detailed card meanings.
- Context-aware interpretations.
- Question classification.
- Card interactions.
- Spread synthesis.
- Russian and Ukrainian content.

### PHASE 3 - Interface

- Home screen.
- Question entry.
- Spread selection.
- Card shuffle.
- Dealing animation.
- Card encyclopedia.
- Reading details.
- History.
- Deck collection.

### PHASE 4 - Yumiko

- Consistent character artwork.
- Conversational personality.
- Context-aware dialogue.
- Follow-up questions.
- Reading explanations.
- Optional AI providers.

### PHASE 5 - Artwork and Deck Collection

- Licensed furry artwork.
- Approved existing decks.
- Artist collaborations.
- Original Wild Arcana collection if feasible.
- Deck-specific interpretation profiles.

### PHASE 6 - Distribution

- Windows packaging.
- Linux packaging.
- Portable data.
- GitHub releases.
- Attribution and licensing documentation.

### PHASE 7 - Polish

- Performance.
- Accessibility.
- Weak hardware compatibility.
- UI refinement.
- Manual QA.
- Actual screenshots.
- Public portfolio presentation.

---

# 15. IMMEDIATE EXECUTION PLAN

Do not attempt to build the entire application at once.

Start with repository inspection and PHASE 0.

Execute the following work in order.

## Task A - Repository audit

Inspect all relevant current files.

Identify:
- Empty repository or existing project.
- Existing code.
- Existing user changes.
- Technical incompatibilities.
- Missing configuration.
- Existing reusable assets.

Preserve all useful work.

## Task B - Professional foundation

Establish the selected stack.

Create the required directory structure.

Configure application entry points.

Create a minimal but real working desktop application foundation.

Do not stop after creating documentation.

If a working initial shell can be implemented without excessive complexity, implement it.

## Task C - Project instructions

Create concise AGENTS.md.

Create documentation describing:
- Product.
- Architecture.
- Design system.
- Privacy.
- Roadmap.
- Prompt management.
- Asset sourcing policy.

Ensure future Codex sessions can understand the project without rereading this entire prompt.

## Task D - Artwork discovery

Perform an initial targeted research session.

Investigate all initial research candidates.

Search for additional promising furry tarot decks and suitable furry character artwork.

Prioritize real human-made illustrations.

Record at least the most promising findings in `docs/ASSET_RESEARCH.md`.

Do not mass-download images.

Do not include unlicensed work in the app.

Do not spend the entire implementation budget searching hundreds of irrelevant results.

Deliver a concise, high-quality shortlist with source links, rights status, completeness and recommendations.

Create an artist licensing request template for candidates that require permission.

## Task E - Content foundation

Design extensible schemas for:

- Tarot cards.
- Decks.
- Spreads.
- Interpretations.
- Locales.
- Artwork metadata.

Use one example record to demonstrate the schema.

Do not write all 78 final interpretations during this phase.

## Task F - GitHub foundation

Prepare README, contribution instructions and CI configuration.

Document the intended release targets.

Do not invent screenshots or build results.

## Task G - Final review

Review the new repository structure.

Inspect Git diff.

Check whether user changes were preserved.

Identify incomplete and blocked areas.

Update ROADMAP with actual progress.

Save important architectural decisions.

Prepare the next focused task prompt inside `prompts/В_работе/`.

---

# 16. FINAL PRODUCT STANDARD

The finished FURRY ARCANA must feel like a professionally designed independent desktop product.

It must have:

- A coherent world.
- Genuine, beautiful furry artwork.
- A reliable 78-card tarot foundation.
- Deep contextual interpretations.
- Different decks with their own visual identities.
- A recognizable fox assistant.
- An atmospheric but readable interface.
- Excellent offline behaviour.
- Low resource consumption.
- Real Windows and Linux portability.
- Professional GitHub documentation.

No AI slop.

No random stolen images.

No fake functionality.

No bloated architecture.

No unnecessary dependency chain.

No claims of completeness without evidence.

**Start by inspecting the actual repository. Execute PHASE 0, carry out the initial artwork research and build a professional foundation for the next development phases.**