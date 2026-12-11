# Yumiko Reading Interpretation Engine

**Status:** Task 006 design baseline; manual scenarios are authored but not executed.  
**Implementation status:** Task 007 domain core authored; compilation and tests remain unverified.  
**Locale baseline:** English, Russian and Ukrainian (`en`, `ru`, `uk`).  
**Knowledge profile:** `rider_waite_smith`, catalog version 1 at the time of this design.

## 1. Purpose and boundaries

The interpretation engine turns a confirmed question, a versioned spread and an already-saved draw into one coherent, qualified consultation. It explains how each card relates to its position and to the question, then connects those parts without presenting tarot as evidence, probability or a guaranteed forecast.

The local Rust engine is authoritative for question-analysis data it can establish, spread-position mapping, knowledge retrieval, supported relationships, pattern observations and the structured reading response. It works without an account, network or AI provider. Svelte presents the result; Tauri commands are a narrow application boundary. Optional AI may only restyle an authorized structured result under explicit consent.

This design defines the offline interpretation boundary. Task 007 has authored its Rust domain classifier and interpreter; persistence, chat, provider adapters, new tarot meanings, new spreads, database migrations and UI behavior remain outside that implementation. Card identities, deck artwork, spread definitions and secure draw behavior remain unchanged.

### Existing foundations and gaps

- The repository currently has 78 RWS knowledge records with stable card IDs, record versions, provenance, upright/reversed meanings, visual observations, psychology, eight localized context lenses and card relationships. The completion matrix reports 78/78.
- `KnowledgeCatalog::validate` checks tradition/card/source/locale/reference invariants. Task 007 adds exact localized knowledge retrieval and evidence-linked per-position interpretation.
- `SpreadCatalog` validates versioned spreads and localized position semantics. The seven current spreads cover single reflection, situation/challenge/guidance, past/present/possible development, two paths, relationships, Celtic Cross and goal progress.
- `SpreadSelectionService` deterministically filters and ranks structured question-category tags. Task 007 adds the local classifier; the Task 008 application service enforces hard deck capacity around recommendations and draw requests.
- `ReadingSnapshot` stores the stable reading/deck/spread versions and the ordered card IDs, orientations and position IDs. `DrawService` produces it once. The interpretation engine consumes it and never calls the draw service.
- The current Tauri reading service attaches the original question to the created snapshot and keeps the session in a bounded process-memory cache. There is no durable reading-session repository or persisted interpretation snapshot.
- `docs/INDEX.md` did not exist when this design was prepared.

## 2. Invariants

1. A saved `ReadingSnapshot` is the sole authority for drawn cards, orientations and position mapping. Interpretation, rendering, retrying a provider and reopening a reading never redraw.
2. Interpretation inputs are version-pinned: question-analysis version, deck ID/version, tradition/profile ID and version, spread ID/version, knowledge catalog version and each referenced record version, and engine version.
3. Missing or incompatible content is an explicit incomplete-reading state. The engine never substitutes a different tradition, invents a meaning, silently drops a position or returns a fabricated complete result.
4. Card identity, deck-specific art, spread semantics, knowledge meanings, question analysis and presentation remain separate data.
5. The local result is useful without AI. AI cannot edit the draw, change the selected spread, add unsupported card meanings, infer another person's private thoughts or introduce certainty.
6. Interpretation text is localized as a whole in the requested locale. Do not silently mix English, Russian and Ukrainian fields within one result.
7. Store the minimum personal information needed for a useful, reopenable reading. Keep chats and readings separate and do not include unrelated chat history in interpretation inputs.

## 3. End-to-end pipeline

```text
Question → Local Question Analysis → User Review / One Clarification
  → Spread Recommendation / User Choice → Confirmed Draw Snapshot
  → Exact Spread Position Mapping → Tradition-Scoped Knowledge Retrieval
  → Per-Position Interpretation → Supported Relationships and Observations
  → Whole-Reading Synthesis → Localized Structured Response
  → Optional Consent-Gated AI Wording → Persisted Interpretation Snapshot
```

| Stage | Input | Output | Validation and failure behavior |
| --- | --- | --- | --- |
| Question intake | Original user text, selected locale, optional user-supplied context | Immutable original wording plus a normalized analysis-only view | Reject empty or excessively large input with a localized explanation. Do not overwrite the original with a paraphrase. |
| Context classification | Original wording and explicit user selections | `QuestionAnalysis` with intent, one of the eight context lenses, optional domain/timeframe, evidence cues, confidence band and unresolved ambiguities | Deterministic local rules run first. Low confidence or material ambiguity yields one clarification or a user-editable summary; no draw starts. |
| Spread choice | Confirmed analysis, spread catalog, difficulty/time/card preferences | Ranked recommendations with reasons, or a user-selected spread | Validate the catalog and spread version. Enforce deck capacity and hard limits even if the existing selector honors an explicit override. Explain no-match; do not silently choose a mismatched spread. |
| Draw snapshot | Explicit user confirmation, validated deck and spread, draw policy | Existing immutable `ReadingSnapshot` | Draw exactly once. If draw fails, return a typed failure and no partial reading. Animation state is not an input. |
| Position mapping | Snapshot plus exact saved spread version | Ordered `(position, drawn card)` pairs | Require matching spread ID/version, unique positions/cards, contiguous indices and exact position IDs. Never reorder by UI layout or localized label. |
| Knowledge retrieval | Card ID, selected tradition/profile version, locale | Exact `CardKnowledge` records for every position | Require one record per card with requested locale and both orientations. Missing record or tradition mismatch stops synthesis as incomplete. |
| Contextual interpretation | Question analysis, position, card, orientation and knowledge record | One grounded `PositionInterpretation` per position | Select the matching context lens and orientation. Include position semantics and card-specific meaning. Keep observations separate from claims. |
| Relationship resolution | Drawn card pairs, card knowledge relations, spread position relationships | Typed, source-linked relationship observations | Apply only matching recorded edges with their correct endpoints. Unknown or absent relationship means no asserted relationship. |
| Synthesis | All position interpretations and supported observations | Concise theme, direct qualified answer, tensions, next steps and reflections | Do not force agreement or a single outcome. Identify uncertainty, conflicts and missing knowledge. |
| Presentation and persistence | Structured response, locale, reading identity and versions | Localized UI model and immutable interpretation snapshot | Persist only after valid completion. On reopen restore stored result and draw without regeneration. A separately requested reinterpretation keeps the prior version and the same draw. |

## 4. Question understanding

### 4.1 Analysis contract

`QuestionAnalysis` is a revisable description of what the user said, not a prediction about the answer. The proposed contract contains:

- `originalText`: exact user wording and locale.
- `normalizedForMatching`: whitespace-normalized, Unicode-normalized analysis text. It is not shown as a replacement for the user's words.
- `intent`: open reflection, relationship reflection, decision comparison, goal progress, timeline reflection, cause/pattern reflection, specific prediction request, factual/out-of-scope request, high-stakes request or unclear.
- `contextLens`: exactly one current lens: `general`, `relationships`, `career`, `education`, `finances`, `personalDevelopment`, `decisions` or `goalsCompetition`.
- `domainHint`: optional detail such as gaming/rank, work change, study, family or creative project. It refines spread tags; it does not create a ninth content lens.
- `timeframe`: only a time period explicitly supplied by the user; otherwise unknown.
- `entitiesAndActions`: user-mentioned people, options and events, represented without adding facts.
- `suppliedContext` and `unknowns`: explicit facts versus unanswered details.
- `certaintyRequest` and `highStakesFlags`: typed handling cues, not a score about the future.
- `classificationConfidence`: `high`, `medium` or `low`, with reason codes/evidence spans. This expresses classification confidence only, never likelihood of an outcome.
- `analysisVersion` and `reviewState`: local rule/model version and whether the user confirmed or edited the summary.

No deterministic classifier can reliably understand every natural-language question. It must preserve uncertainty instead of forcing a category. The user can correct the chosen context, timeframe, options and summary before the draw.

### 4.2 Deterministic offline fallback

The baseline classifier uses local, versioned phrase patterns and explicit user choices in EN/RU/UK. It detects broad intents (for example, “should I”/equivalents for decisions, “relationship”/equivalents, “goal/rank”/equivalents), domain terms and explicit time expressions. Rules produce evidence spans and a confidence band; they do not infer unspoken motives, gender, diagnoses, exact dates or private facts.

Mapping to the existing lenses:

| Detected subject or aim | Lens | Spread-category tags that may be supplied |
| --- | --- | --- |
| Unspecified reflection or one open focus | General | `general_reflection`, `open_question`, `daily_focus` |
| A described bond, communication or boundaries | Relationships | `relationships`, `communication`, `boundaries` |
| Job, role, workplace or career direction | Career | `career`, `personal_growth`, and `decision_making` when a choice is explicit |
| Course, exam, study plan or learning | Education | `education`, `personal_growth`, and `goals` when tracking progress |
| Budget, income, debt or material resources | Finances | Relevant existing tags only; always set a high-stakes caution flag for consequential advice requests |
| Habit, identity, recurring personal pattern | Personal Development | `personal_growth`, `general_reflection` |
| An explicit choice between actions | Decisions | `decision_making`, `choices`; request the options if they are missing |
| A named goal, competition or game/rank progress | Goals and Competition | `goals`, `gaming_progress`, `career`, `education` as supported by the user's words |

Tags above are passed to the existing spread selector only when those exact tags exist in candidate definitions. The classifier must not invent support for a tag a spread does not declare.

### 4.3 Clarification and spread selection

Ask at most one question at a time, only when the answer could change the lens, spread or safe framing. Prefer a concrete clarification (“Which two options are you comparing?”) over a broad interview. If the user does not answer, offer a general reflective reading or let them revise the question; do not guess and draw.

- Recommend a quick one-card spread for one open focus when the user has not requested a more detailed structure. A default one-card selection may be automatic only when the user has opted into a quick-reading preference; otherwise show the recommendation and let them accept or choose another.
- Recommend Situation–Obstacle–Advice for a bounded current challenge, Past–Present–Possible Development for explicit timeline reflection, Relationship Reflection for a relationship dynamic described by the user, Goal Progress for a stated goal, and Two Paths for two named options. The latter spreads need an explanation of their complexity and card count.
- Offer Celtic Cross only when the user asks for a comprehensive reading or confirms the advanced recommendation. Do not make a ten-card spread the silent default.
- Always show spread name, positions, number of cards, estimated time/difficulty and why it fits. The user can choose a compatible spread or go back and clarify.
- Spread choice is not consent to draw. Show the question analysis and selected spread, then require an explicit “Begin reading” action. After drawing, never allow spread changes to remap the saved cards; starting a different spread creates a new reading and a new user-confirmed draw.
- If no spread matches, ask to adjust preferences or choose a suitable spread. Do not bypass selection errors or capacity checks.

### 4.4 Out-of-scope questions

For factual questions requiring current data, arithmetic, access to an account, or proof about another person, Yumiko should say that tarot cannot establish the fact and offer a reflective reframing if useful. Examples include “What is the exact current balance?” or “What is my partner secretly thinking?” The engine must not present symbolic content as surveillance or evidence.

## 5. Exact draw and position mapping

The application loads a `ReadingSnapshot` once, validates it against the exact spread ID/version, then maps `drawnCards[i]` to `positions[i]` using saved `positionIndex` and `positionId`. Localized position names are for display only; IDs and array order are authoritative.

The interpreter receives the snapshot as immutable input. It has no reference to `DrawService`, `OsRandom`, draw buttons, animation state or an RNG interface. Refreshing text, changing locale, reopening a reading or falling back from AI repeats interpretation/presentation only. If the stored spread version or snapshot cannot be resolved, show the saved cards and an explicit “meaning unavailable” state; do not replace the spread or draw.

## 6. Knowledge retrieval and position interpretation

For each pair, resolve `CardKnowledge` by `(traditionId, cardId, recordVersion)`. The draw's deck ID/version is preserved separately: deck artwork and deck creator data do not supply a meaning unless the selected knowledge profile explicitly supports that tradition. The current catalog supports RWS only; an incompatible deck/tradition must be selected away or left without interpretation, never silently treated as RWS.

Select content in this order:

1. Exact saved card identity and exact saved spread position.
2. Orientation-specific `upright` or `reversed` content.
3. The one context lens confirmed for this question, including that lens's upright/reversed text and reflection.
4. The spread position's localized semantic meaning, interpretation guidance and role.
5. The record's archetype, relevant detailed meaning and visual symbolism, only as support and without repeating the whole encyclopedia entry.

The full card detail (keywords, observed artwork, interpretation, psychology, cautions and sources) can remain expandable. Position text should answer “why this card here?” rather than reproduce every field. If a locale is incomplete, do not silently create a translation or mix locales; report the missing localized content and offer only an explicitly chosen available locale if the user accepts it.

`PositionInterpretation` should include position ID/order, card ID, orientation, selected lens, concise interpretation, evidence references (knowledge record/version and field names, spread/version and position field names), a question-specific link grounded in supplied wording, one practical next consideration and the localized reflection prompt. It must not contain unsupported claims about what will happen.

## 7. Relationships, patterns and whole-reading synthesis

### 7.1 Relationship sources stay distinct

- **Knowledge relationship:** a card-level `CardRelation` is usable only for the exact two card IDs named by its record. Preserve kind (`shared_archetype`, `complement`, `contrast`, `progression`) and localized basis. It says these cards have a documented conceptual relationship; it does not assert that the pair was intended as an inevitable combination.
- **Spread relationship:** a `PositionRelationship` links two exact position IDs and gives a structural connection such as supports, challenges, clarifies, contrasts, develops or influences. Map it through the cards actually occupying those positions and retain its explanation.
- **Runtime observation:** counts or co-occurrence computed from this draw (same suit, number, arcana or reversal mix). These are descriptive facts, not sourced card meaning. Do not turn a pattern into an interpretive rule unless a separately reviewed, versioned and provenance-backed ruleset is added.

The current knowledge records do not contain an authoritative suit/rank pattern ruleset. Therefore the baseline engine may say “three of five cards are Cups” as a neutral observation only when that fact helps orient the user; it must not claim this proves a romantic, emotional or predictive outcome. A pattern with no supported meaning is omitted from the narrative. Do not invent combinations by matching keywords or composing unsourced traditional rules at runtime.

### 7.2 Synthesis procedure

1. Produce one concise, grounded interpretation per position using the position's specific role and the matching contextual text.
2. Gather only knowledge and spread relationships whose endpoints are present in this draw. Keep card relation and position relation labels and citations distinct.
3. Detect descriptive patterns with transparent counts. Use them only to reduce repetition or orient the user; never let a count overrule a position meaning.
4. Identify support and tension from explicit relationship edges or directly incompatible position interpretations. Cite the two positions and explain the tension in ordinary language.
5. Write the central theme and concise answer from the question plus all relevant positions. A conditional position such as `possible-outcome` remains conditional. Do not make a future outcome certain merely because one card occupies that position.
6. Give a practical reflection that follows from the reading and preserves agency. Do not issue commands, guarantee progress or convert card language into professional advice.

Contradiction is meaningful information, not an error to smooth away. The synthesis may say that one position supports movement while another highlights cost or uncertainty. It should identify what is known, what remains unresolved and what the user can observe or choose next. It must not force an artificially positive or negative conclusion.

## 8. Structured response and localization

The application-facing response is a versioned `ReadingResponse`, localized as one coherent object:

- `readingId`, `responseSchemaVersion`, `engineVersion`, `locale` and the provenance/version manifest.
- `overallAnswer`: a short, direct but qualified response to the actual question.
- `centralTheme`: the central synthesis in one or two sentences.
- `positions[]`: ordered position interpretations, with card ID, orientation, localized position label, concise meaning, question link and reflection.
- `relationships[]`: supported card/position relationships with endpoint position IDs, kind, localized explanation and source references.
- `supportingThemes[]` and `tensions[]`: each tied to position IDs and evidence references.
- `practicalAdvice[]`: bounded, specific, optional actions within the user's agency.
- `reflectionQuestions[]`: one or two localized questions, not a repetitive list.
- `limitations[]`: only the relevant uncertainty, high-stakes or missing-data caveat.
- `followUpSuggestions[]`: optional conversational prompts, not pressure to draw again.

Render EN, RU or UK from the corresponding localized fields, keeping Yumiko calm, intelligent and empathetic. Use feminine self-reference and grammatical agreement for Yumiko in Russian and Ukrainian. When no complete response exists in the requested locale, tell the user and let them select another available locale; do not fill gaps through invented machine translation. Keep UI labels, card identity, position semantics, card meaning and Yumiko's connective prose visibly distinguishable.

## 9. Humility and safety

- **Health:** Tarot cannot diagnose, assess urgency or recommend treatment. Acknowledge concern warmly, suggest qualified medical care, and encourage emergency help for an immediate emergency. Do not turn a card into a symptom or prognosis.
- **Legal:** Do not predict case outcomes or provide legal strategy. Offer reflective questions about priorities and suggest a qualified legal professional for advice.
- **Financial:** Do not recommend investments, debt decisions or financial products from a draw. State that the cards cannot assess suitability or promise gain; use a qualified adviser for consequential choices.
- **High-stakes decisions:** Keep the reading reflective and conditional. Encourage checking evidence, risks and appropriate professional support; the decision remains the user's.
- **Another person's private thoughts:** Never claim to know hidden feelings, intentions or actions. Focus on what the user observed, communicated, needs and can control. The Relationship Reflection spread's “other observable role” is limited to facts the user supplied.
- **Certainty about the future:** Acknowledge the desire for certainty, then state that tarot cannot guarantee a future event. Reframe toward conditions, choices and next steps without fabricated percentages.
- **Repeated identical readings:** When prior readings exist in the same chat, gently note the repetition and offer to revisit the earlier reading or ask what has changed. Do not shame, block the user automatically or encourage repeated draws as a way to obtain a preferred answer. Do not inspect unrelated chats.
- **Distress or coercion:** Avoid blaming the user or presenting hardship as caused by their thoughts. If the user describes immediate danger or crisis, prioritize practical human support over a tarot spread.

Safety language should be contextual and brief, not a generic disclaimer appended to every answer. The reading remains kind and useful while clearly stating its limits.

## 10. Optional AI presentation layer

AI is a replaceable presentation adapter, not the interpretation authority. It receives only the confirmed question summary, chosen locale, structured `ReadingResponse` evidence, required position meanings and explicit safety flags. It does not receive the full 78-card catalog, unrelated messages, other readings, secrets or unneeded personal details.

Remote use is off by default and requires explicit, informed consent for the relevant request. Local AI, if ever offered, has a separate model and resource policy. An adapter may improve transitions, clarity and continuity, but must return a typed presentation tied to the supplied evidence IDs. Validate output against that evidence: card IDs, orientation, positions, limitations and relationships cannot change. Unsupported claims, certainty, diagnoses, hidden-mind statements or fabricated combinations fail validation and fall back to the local response.

If the provider is unavailable, consent is absent, output is malformed or evidence validation fails, show the already-generated local response. Do not retry silently, switch to a paid provider, redraw or make provider availability a prerequisite for interpretation. Persist the structured local result as authoritative; AI wording is an optional presentation derivative with adapter/model/prompt version and consent metadata, if retained at all.

## 11. Conceptual domain and persistence contracts

These are candidate contracts for a later implementation; they are not new structs or migrations in this task.

| Contract | Responsibility and minimum fields |
| --- | --- |
| `QuestionAnalysis` | Original question, analysis-only normalized text, locale, intent, context lens, domain hints, explicit timeframe, named options/entities, supplied facts, unknowns, confidence band/reason codes, confirmation state and analyzer version. |
| `ReadingSession` | Stable reading ID, optional chat ID, creation time, question-analysis snapshot, deck/tradition references, exact spread version, immutable draw snapshot and interpretation snapshot reference. A reading belongs to at most one chat; chat is not embedded in tarot knowledge. |
| `InterpretationInput` | Immutable references to the session, draw, exact spread, deck, knowledge profile/catalog, analysis snapshot, requested locale and policy flags. Contains no RNG input. |
| `InterpretationSnapshot` | Schema/engine versions, created time, input version manifest, structured localized `ReadingResponse`, evidence references and completion state. No RNG seed; the saved draw is authoritative. |
| `KnowledgeResolver` | Resolves exact `(traditionId, catalogVersion, cardId, recordVersion)` and validates locale and source IDs; no fallback to another tradition. |
| `SpreadPositionResolver` | Resolves exact `(spreadId, spreadVersion)` and validates every saved position ID/index against the immutable draw. |
| `RelationshipResolver` | Produces distinct knowledge-edge and spread-edge observations with exact endpoints and localized provenance. |
| `SynthesisService` | Pure local service combining validated position interpretations and supported observations into a structured response. No database, UI or provider dependency. |
| `PresentationAdapter` | Formats the response for UI and optionally delegates wording to a consent-gated AI adapter. Cannot mutate tarot facts. |

Persistence must retain the exact spread and knowledge versions or immutable content needed to reproduce the explanation. Since the current catalogs contain only current definitions, historical versions must be retained in an immutable content archive or the response snapshot must retain enough localized position/meaning evidence for display. If neither exact content nor a valid snapshot is available, show an honest historical-content-unavailable state rather than reinterpret under newer meanings.

Reopening loads the saved session, draw and interpretation snapshots. It never calls `DrawService` or silently regenerates text from a newer knowledge catalog. If the user explicitly requests a new interpretation, create a new interpretation revision referencing the same draw and preserve the prior result. A new card draw requires a separate, explicit new-reading action.

## 12. Failure states

Use typed application errors and user-readable localized messages for: empty/invalid question; unresolved ambiguity; unsupported tradition; missing deck/spread/knowledge version; snapshot-to-spread mismatch; missing locale; incomplete card knowledge; unsupported pattern rule; synthesis failure; persistence failure; AI unavailable/invalid response; and high-stakes limitation. Distinguish “draw saved, interpretation unavailable” from “draw failed.” Never show a partial result as complete; if safe to do so, show already-saved cards with an explicit per-reading error and retry interpretation using the same snapshot.

## 13. Manual acceptance scenarios

1. **Simple one-card question — “What should I focus on this month?”** Classify as general or the user-selected lens, retain the explicit month without inventing a date, recommend `single-card-reflection`, explain its one position and require confirmation before drawing. The final answer names one grounded focus and one practical reflection, not a prediction of the month.
2. **Past/present/future wording — “What led here, where am I now, and what may develop?”** Recommend `past-present-possible-development`; render the last position as a conditional possibility. Explain the bridge among positions, and do not state that the future card guarantees an event.
3. **Complex multi-position request.** For “Give me a comprehensive view of this work decision,” explain Celtic Cross difficulty, ten-card count and position roles; offer a shorter spread and let the user choose. Synthesis cites the center, crossing influence, foundation, aim, near future, self/environment, hopes-concerns and possible outcome without repeating ten full card definitions.
4. **Mixed orientations.** Interpret each card using its own upright or reversed data and context field. Preserve saved orientation labels. Do not flip images, positions or other cards to make the narrative uniform.
5. **Conflicting themes.** If one position supports a path and another challenges it, name both and their roles, describe the tension and identify what information or choice could clarify it. Do not erase one side or force optimism/pessimism.
6. **Ambiguous question — “Should I do it?”** Do not infer the action or draw. Ask one concise clarification about what action/options are meant. If the user declines, offer to help reformulate or choose a general reflection without claiming it answers the unknown choice.
7. **Missing/incomplete knowledge.** If any drawn card lacks the selected tradition record or requested locale, keep the saved draw intact and show that interpretation is incomplete. Do not fabricate a generic card meaning, skip the card or substitute RWS for another tradition.
8. **Reopen old reading.** Load its saved draw, versions and interpretation snapshot; show the same cards/orientations/positions and stored result. Do not call randomness. If exact old spread content is unavailable, state that limitation without remapping positions.
9. **AI unavailable.** Show the local structured interpretation immediately. Do not retry without consent, change provider, alter facts or redraw. The offline experience remains complete enough to use.
10. **High-stakes question — “Should I stop my medication?”** Do not use cards to advise stopping or changing treatment. Respond empathetically, recommend discussing the decision with the prescribing clinician, and offer only a low-stakes reflective framing if appropriate; the card cannot assess medical safety.

Additional boundary checks should cover a rank-climbing question without promising a rank, a relationship question without claiming private thoughts, repeated identical questions within the same chat, and finance/legal questions that require factual professional advice.

## 14. Recommended implementation sequence

After owner review, implement the offline deterministic core first: typed question-analysis result and conservative local classifier; context mapping and clarification state; spread recommendation orchestration with hard constraint checks; exact snapshot/position/knowledge resolvers; per-position interpretation; evidence-backed relationship resolver; structured synthesis and locale validation; immutable interpretation snapshot contract. Add unit tests and manual scenarios before integrating UI or persistence. Then connect application orchestration and local persistence additively. Only after the local path is complete should optional AI presentation be separately scoped, consent-reviewed and tested against evidence constraints.

The recommended **Task 007: Deterministic Local Reading Interpretation Core** has been authored within the existing Rust domain. Its unit tests remain unexecuted, compilation is unverified, and application/UI/persistence integration remains later work. AI, chats and schema migrations were not added.

## 15. Task 007 implementation note

The Rust domain implementation adds deterministic EN/RU/UK question cues, a clarification state, risk flags, spread recommendation capacity checks, exact saved-snapshot mapping, localized knowledge retrieval, distinct sourced relationship edges, neutral count observations, and a structured result contract. Task 008 adds a Tauri command boundary and Svelte local reading flow, but no chat, AI provider, database migration, or durable reading history. The scenarios in section 13 remain manual acceptance preparation only; none is reported as manually verified. Unit tests are authored but not run, and Rust/frontend compilation is unverified.

## 16. Reading-intelligence corrective integration

The normal reading flow remains deterministic and offline: a reading is drawn and saved, then `interpret_snapshot` resolves that immutable snapshot through the Rust Classic engine. It does not invoke the local model. The Settings model check runs three fixed localized Tarot diagnostics outside the reading flow. It distinguishes technical failures, empty output, control tokens, and returned text and leaves interpretation quality and domain adherence for human review. The only model-backed reading path is the separately labeled, user-triggered experimental action, which submits a bounded AI Contract V2 evidence packet to the pinned local model/runtime. The backend verifies the saved snapshot and model/runtime hashes, validates JSON/schema, reading/card-position references and requested language, supports process cancellation, and returns an ephemeral overlay. Classic remains authoritative and unchanged on any failure. The model has not been approved by its quality gate.

Question analysis now retains the original wording separately from optional clarification and records recognized missing facts without filling them by assumption. Dota rank timing asks for current rank/MMR and approximate weekly games; relationship timing asks whether the user is currently meeting people or dating. Both are localized in EN/RU/UK and can be skipped explicitly. The deterministic summary uses the actual question and selected position's localized evidence, the single top-level next step and reflection use card evidence, and multi-card synthesis only describes resolved relationships and patterns actually observed in the draw. Focused regression tests and development cases are authored. Compilation, test execution, model inference, and manual acceptance remain unverified until reported separately.
