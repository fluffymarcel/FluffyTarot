# Tarot spread engine

The canonical initial library is content/spreads.json, validated by content/schemas/spread-catalog.schema.json and spread.schema.json. The Rust domain loads it through SpreadCatalog::from_json, validates the catalog and definitions, and keeps interpretation and UI code outside the spread model.

## Initial library

| Stable ID | Cards | Use |
|---|---:|---|
| single-card-reflection | 1 | One central theme for a brief reflection |
| situation-obstacle-advice | 3 | Current situation, challenge, and practical guidance |
| past-present-possible-development | 3 | Relevant past, present circumstances, and a conditional possible direction |
| two-paths-reflection | 6 | Balanced comparison of two options and their challenges |
| relationship-reflection | 5 | User perspective, observable other-person role, shared dynamic, challenge, and constructive direction |
| celtic-cross | 10 | Traditional cross and staff structure, with meanings documented for all ten positions |
| goal-progress | 5 | Generic goal reflection for career, education, creative work, personal aims, or gaming progression |

Every spread and position has English, Russian, and Ukrainian text. Position IDs and their zero-based order are stable domain identifiers; localized names can change without changing identity. Definitions are versioned and should be treated as immutable. An optional tradition ID allows a future catalog to define clearly separated tradition-specific variants without changing card identity. Publish a new content version when meanings, order, relationships, or layout change, and retain old version content for historical readings. A saved reading's card IDs, orientations, spread ID/version, and position IDs/order remain authoritative; restoration never draws again.

## Position and relationship contract

Each position defines its display name, description, semantic meaning, interpretation guidance, and role in the complete reading. Relationships connect two distinct positions using supports, challenges, clarifies, contrasts, develops, influences, or potential_outcome_of_path, with localized explanations. These relationships describe structural links between positions; they never hardcode card identities or assert that an outcome is certain.

Optional layouts use a named kind and a complete mapping from position IDs to unique, zero-based grid cells. The layout does not determine draw order. The positions array order is the draw order, and the draw service assigns each card to the matching position ID and index.

## Validation

The Rust validator rejects invalid IDs, zero versions, missing EN/RU/UK text, blank text, duplicate position IDs or question-category tags, noncontiguous or misordered positions, mismatched card counts, invalid relationship targets, duplicate relationship edges, and incomplete or out-of-bounds layouts. Unknown object fields fail JSON deserialization rather than being silently dropped.

The JSON Schema describes field shapes and enumerations. The Rust validator enforces cross-field rules that JSON Schema cannot express portably, including exact count/order agreement, reference resolution, and unique layout cells.

## Recommendation contract

SpreadSelectionCriteria accepts optional question-category tags, preferred complexity, maximum card count, available minutes, and an explicit user-selected spread ID. The engine does not interpret natural language. Deterministic recommendations filter hard limits, score category and complexity matches, and sort ties by stable spread ID. The explicit user selection overrides automatic filters and returns that spread directly; an unknown ID is a typed error. This lets an upper application layer provide a recommendation while preserving user choice.

Relationship and possible-development positions are reflective and conditional. The engine supplies structure, not card meanings, predictions, diagnosis, or complete interpretation text.
