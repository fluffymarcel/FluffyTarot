# Tarot knowledge foundation

## Scope and status

The intended first interpretation profile is `rider_waite_smith`. It is a tradition profile attached to stable `CardId` values; it does not change card identity, spread semantics, or deck artwork. The catalog is designed to distinguish observed image details, source-backed historical statements, later interpretive conventions, and original FURRY ARCANA explanations.

The JSON contracts and Rust validation boundary are established. The canonical catalog is being authored in batches; as of this update, Major Arcana 0–13 are complete across required fields and all three locales (14 of 78). The full catalog is incomplete. No card is considered complete until its upright and reversed material, all eight context lenses, provenance, and EN/RU/UK entries are present. Translation review is explicitly tracked and must not be marked native-reviewed without that review. See [the completion matrix](../content/knowledge/COMPLETION.md).

## Provenance rules

`content/sources/tarot-reference-sources.json` records source identity, publication information, URL, relevance, limitations, and access date. Waite's *The Pictorial Key to the Tarot* is a primary source for Waite's own early-twentieth-century descriptions; it is not evidence that an interpretation is universal or ancient. Its title matter credits Pamela Colman Smith for the 78 plates. The Wikimedia Commons scan is a reference for checking visible details only; its presence does not clear image rights. The V&A history is institutional context for tarot's history and suit terminology, not authority for an individual card's divinatory meaning.

Each future record must state sources that informed it. Historical claims should be traceable to a relevant passage or institutional statement. Newly written contextual readings must be labelled as project interpretation rather than attributed to a historical source. Text copyright status is jurisdiction-specific; no illustration or digitized scan is approved for redistribution by this research record.

## Terminology glossary

| English | Russian | Ukrainian |
| --- | --- | --- |
| Major Arcana | Старшие арканы | Старші аркани |
| Minor Arcana | Младшие арканы | Молодші аркани |
| Wands | Жезлы | Жезли |
| Cups | Кубки | Кубки |
| Swords | Мечи | Мечі |
| Pentacles | Пентакли | Пентаклі |
| Page | Паж | Паж |
| Knight | Рыцарь | Лицар |
| Queen | Королева | Королева |
| King | Король | Король |
| Upright | Прямое положение | Пряме положення |
| Reversed | Перевёрнутое положение | Перевернуте положення |
| Spread position | Позиция расклада | Позиція розкладу |
| Archetype | Архетип | Архетип |
| Reflection prompt | Вопрос для размышления | Запитання для роздумів |

Suit-element and rank-progression associations are to be documented as RWS-oriented conventions, not universal historical facts. Court cards describe possible qualities, behavior, or roles and are not assigned to a person by gender.

## Record completion gate

A record needs: stable card ID, RWS tradition and version; core archetype; upright and reversed meanings; separately described observable motifs and interpretations; psychological reflection; general, relationship, career, education, finance, personal-development, decision, and goals/competition contexts for both orientations; meaningful card-level relations; sourced provenance; cautions; and complete English, Russian, and Ukrainian copy. Every user-facing explanation must be original wording. No diagnosis, guaranteed outcome, hidden-mind claim, fake probability, or professional advice is permitted.

The strict record shape is defined in `content/schemas/card-knowledge.schema.json`, with catalog envelope in `content/schemas/knowledge-catalog.schema.json`; cross-record completeness and reference checks belong in the Rust domain validator.
