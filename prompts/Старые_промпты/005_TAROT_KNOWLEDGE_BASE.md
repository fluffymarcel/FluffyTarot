# FURRY ARCANA — TASK 005: BUILD THE TAROT KNOWLEDGE BASE

Continue the existing FURRY ARCANA project. Task 004 establishes the versioned spread engine. Do not rewrite the card identity model, secure draw, spread definitions, or artwork catalog.

## Objective

Build an original, structured tarot knowledge base for all 78 traditional cards. Keep card identities stable, content localized, and research provenance clear. The knowledge base must support later contextual readings without copying commercial guidebooks or presenting tarot as certainty.

## Inspect first

Read AGENTS.md, docs/ARCHITECTURE.md, docs/PRODUCT.md, docs/ROADMAP.md, docs/TAROT_READER_EXPERIENCE.md, docs/TAROT_SPREAD_ENGINE.md, the card domain model, current interpretation schemas/examples, and relevant source docs. Inspect dependency and content-validation conventions before editing.

Preserve existing card IDs, ordering, localized names, spread IDs, deck boundaries, and reading snapshot versions. Avoid unrelated UI, AI, artwork, chat, or persistence work.

## Required coverage

For each of the 22 Major Arcana and 56 Minor Arcana, create original structured content covering:

- upright and reversed themes and interpretive nuances;
- traditional symbolism and archetypal role;
- suit, rank/number, and Major/Minor Arcana relationships;
- balanced strengths, tensions, and reflective prompts;
- context dimensions for general questions, relationships, career/work, finances, education, personal growth, and other relevant open-ended topics;
- cautions that avoid diagnosis, guarantees, fake probabilities, private-mind claims, or professional advice.

Keep the Minor Arcana progression and suit traditions coherent. Explain patterns across ranks and suits through reusable structured relations rather than duplicating generic prose into every card. Keep deck-specific symbolism or changed meanings in separately identified tradition/deck overlays; do not overwrite canonical card identity or assume every deck follows one interpretation.

## Provenance and originality

Research reputable primary and scholarly/public-domain sources where accessible. For every researched claim, record source title, creator/author, source URL, publication date where known, access date, the claim or tradition it informs, and whether the source is primary, scholarly, or contextual. Distinguish sourced historical facts from the project’s original interpretation.

Write fresh explanations in FURRY ARCANA's own words. Do not transcribe or closely paraphrase copyrighted guidebooks, commercial course material, or modern deck companion books. A source being online or a deck being purchased does not grant reuse rights. Keep source excerpts short or avoid quotations entirely. Do not invent citations, tradition claims, or authorship.

## Localization

Provide English, Russian, and Ukrainian content for all user-facing knowledge fields. Keep stable semantic keys language-independent. Preserve meaning and tone rather than translating mechanically. Mark translations requiring native review honestly; do not claim native review unless performed.

## Data and validation

- Extend or define strict content schemas for the 78-card knowledge base.
- Reference existing stable card IDs; reject unknown, missing, or duplicate card references.
- Validate all 78 cards exactly once, orientation fields, required locales, non-empty meanings, source provenance, relationship targets, and any deck/tradition overlay references.
- Keep content load and validation independent of Svelte, Tauri UI state, and AI providers.
- Add focused Rust/content tests for completeness, schema/locale failures, relationships, and serialization. Author tests but do not execute tests/builds without explicit user authorization.
- Prefer the existing dependencies. Do not add AI or network-at-runtime behavior.

## Interpretation boundary

This milestone supplies structured meanings and context dimensions. Do not build a natural-language interpretation generator, question classifier, prediction engine, AI provider, chat, or UI. Tarot must remain a symbolic reflection tool and not a substitute for professional medical, legal, or financial advice.

## Documentation and roadmap

Update only the relevant card/interpretation schema, one canonical content file or clearly separated canonical files, provenance documentation, and docs/ROADMAP.md. Record significant architecture decisions in docs/DECISIONS.md. Distinguish content authored, tests authored, tests executed, and compilation verified. Do not claim unrun checks.

## Prompt management

Archive this prompt only after the knowledge-base source and documentation work are complete. Create the next focused task in prompts/В_работе/ for interpretation synthesis and context assembly, without starting it in this task.

## Final report

Report card coverage, fields and schemas added, provenance approach, originality safeguards, localization status, validation/tests authored and actually run, compilation status, environment limitations, changed files, and remaining work.
