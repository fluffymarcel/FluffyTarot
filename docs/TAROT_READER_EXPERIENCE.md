# Tarot reader and chat experience

This document describes the intended consultation product. It does not claim these flows or chat features are implemented.

## Consultation flow

1. Yumiko welcomes the user to the Archive.
2. The user describes a situation in natural language; category selection is optional.
3. A question analyzer retains the original wording and produces a structured, revisable understanding: topic/subtopic, goal, entities, timeframe, supplied context, relevant unknowns, confidence, and a spread category. Topics remain open-ended rather than forming a fixed exhaustive taxonomy.
4. Ask at most one clarification at a time, only if the missing detail materially changes the reading. Record the answer in the active conversation and never repeat a question already answered.
5. Recommend a spread, explain why it fits, show its positions, and let the user change it.
6. After the user begins, the tarot engine draws cards securely without replacement. Animation never affects the result.
7. Explain each card through its tradition, orientation, position, question context, relationships with other cards, and practical reflection. Finish with a direct, qualified answer and optional follow-up.

Question understanding and narrative presentation may use a deterministic local fallback or an optional provider. The engine owns card identity, spread positions, orientation, draw result, and structured meanings. A model cannot select or alter cards, fabricate a meaning, or present symbolic guidance as certainty. AI is off by default; no model is downloaded automatically. Sending context to a remote provider requires explicit consent.

## Beginner guide

Offer six short lessons narrated by Yumiko: tarot structure and uncertainty; useful but natural questions; spreads and positions; upright/reversed orientation; context and card combinations; and one complete example consultation. Users can finish, skip, reopen the guide, or open an individual lesson from the card encyclopedia. Do not repeat onboarding after it has been completed. Yumiko is a woman; use she/her in English and feminine grammatical forms in Russian and Ukrainian.

## Chat and reading boundaries

A `Chat` owns its stable ID, title, timestamps, messages, summary, and context metadata. A `ReadingSession` is a separate structured event with its own ID, question analysis, spread, drawn cards, interpretation snapshot, and deck reference. A chat can contain multiple readings; each reading belongs to exactly one chat. Opening another chat does not import the previous chat's context by default.

Keep complete messages and reading snapshots locally. Build provider context from the current message, a bounded set of relevant recent messages, the incremental chat summary, relevant reading metadata, and only the required card facts. Never send the complete 78-card catalog or unrelated readings. Version prompts centrally and configure input/output limits. Export, archive, rename, search, and confirmed deletion are product requirements; none is implemented yet.

## Interpretation contract

For every card, show identity/deck/orientation/position; the tradition-based archetype and symbolism; what the position contributes; how the card relates to the user's actual words; supporting or conflicting patterns among cards; and a practical reflection. The overall reading gives a concise direct response, supporting factors, obstacles, card relationships, a possible development if current patterns continue, and grounded next steps. Never invent private facts about another person, fake probabilities, or encourage repeated readings to resolve anxiety.

## Domain flow

```text
Chat message
  -> question analysis and optional clarification
  -> explained spread recommendation
  -> user-confirmed reading request
  -> secure tarot draw and immutable reading snapshot
  -> structured interpretation
  -> optional Yumiko narrative / follow-up
```

Question analysis and provider adapters sit above the tarot domain. Persistence stores chats and readings as separate entities and preserves the exact draw for reproducibility. The current Phase 1 foundation includes validated cards, seven versioned spread definitions, deterministic spread selection contracts, drawing, and reading snapshots. App orchestration, persistence, interpretation content, and interface states remain later tasks.
