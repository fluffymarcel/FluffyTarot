# FURRY ARCANA - TAROT READER EXPERIENCE & CHAT SYSTEM
## Product Expansion, Intelligent Consultation Flow and Phase 1 Development

**Project:** FURRY ARCANA - The Twilight Archive

**Role:** Senior Software Architect, Rust Developer, Tauri Engineer, AI Integration Architect and Product Designer.

**Objective:** Evolve FURRY ARCANA from a basic tarot application foundation into a complete, intelligent, conversational tarot reader with persistent chats, contextual readings, educational onboarding and detailed personalized explanations.

This is an extension of the existing project, NOT a new project.

Do not repeat Phase 0. Do not recreate existing files unnecessarily.

All instructions, technical documentation, Codex prompts and development reports must be written in English.

The actual user interface must support Russian and Ukrainian, with an extensible English locale.

---

# 1. THE CORE PRODUCT EXPERIENCE

The application must simulate a knowledgeable human tarot reader.

It must not behave like a simple card generator.

The user should be able to open the application, meet Nox, explain a situation in natural language, receive guidance when formulating a question, participate in a short clarification dialogue when necessary, experience a proper tarot reading and receive an interpretation that genuinely addresses the question.

The application must explain:

- What the user asked.
- How the question was understood.
- Why a particular spread was selected.
- What each drawn card means.
- Why the card matters in its specific position.
- How the card relates to the user's situation.
- How the cards influence and contradict one another.
- What the overall reading suggests.
- What practical conclusion can be drawn.

A user must never receive an unexplained list of card names and generic meanings.

The complete reading must feel like a coherent consultation.

## 1.1. Example of the expected experience

User:

"Will I reach Titan rank in Dota 2?"

The application should recognize:

- Topic: gaming.
- Game: Dota 2.
- Goal: reaching Titan rank.
- Question type: achievement / progress / future outcome.
- Missing context: potentially the expected timeframe.
- Relevant themes: current position, personal strengths, obstacles, consistency and future development.

Nox should respond naturally.

Example:

"Interesting question. You're asking about reaching a specific competitive milestone, rather than simply whether you'll have a good match. I can look at your current trajectory, what may be holding you back and what could improve your chances.

Are you thinking about reaching Titan by the end of the current season, or do you have no specific deadline in mind?"

This clarification is optional when sufficient context already exists.

Do not turn every reading into an interrogation.

Ask one useful question at a time, and only when the missing information materially changes the interpretation.

After clarification, the system selects an appropriate spread.

Example spread:

**The Road to Titan - Five Cards**

1. Current position - Where things stand now.
2. Strength - What supports the user's progress.
3. Obstacle - What may hold the user back.
4. Direction - What deserves attention or improvement.
5. Likely trajectory - The symbolic direction of the situation if current patterns continue.

After drawing the cards, Nox must explain each one in the context of competitive progression.

He must then connect all five cards into one interpretation.

A final conclusion should directly address the original question, rather than avoiding it with generic statements.

Example structure:

- What the cards suggest about reaching Titan.
- Which factors appear supportive.
- What obstacles deserve attention.
- Why the overall combination leads to this interpretation.
- What practical action the user could consider.

Do not claim to know the user's actual MMR, win rate, skill level or future match results.

Tarot provides symbolic reflection, not objectively measured probabilities or guaranteed outcomes.

The same contextual approach must work for relationships, career, finances, personal decisions, education, gaming and other ordinary life situations.

---

# 2. AN EDUCATIONAL TAROT GUIDE AND FIRST-TIME INTRODUCTION

This is a required product feature.

The application must teach users how to use tarot instead of assuming they already understand it.

Create a guided onboarding experience.

It should be welcoming, visually integrated into the Twilight Archive and narrated by Nox.

The first-time introduction must explain:

### Step 1 - What tarot is

Explain the traditional tarot structure:

- Major Arcana.
- Minor Arcana.
- Four suits.
- Upright cards.
- Reversed cards.

Explain that readings are symbolic interpretations, not guaranteed predictions.

### Step 2 - How to ask a good question

Teach the difference between vague and useful questions.

Examples:

Vague:
"Will my life improve?"

More focused:
"What should I pay attention to while trying to improve my current situation?"

Gaming:
"Will I win my next game?"

More useful:
"What factors may influence my progression toward my desired rank?"

Relationships:
"Does this person like me?"

More reflective:
"What should I understand about the current dynamic between us?"

Do not force users to rewrite perfectly reasonable questions.

The system should accept natural language.

### Step 3 - How a spread works

Explain:
- Why multiple cards are drawn.
- What a card position represents.
- How card combinations are interpreted.
- Why some spreads are more suitable for certain questions.

### Step 4 - Card orientation

Explain upright and reversed cards with examples.

### Step 5 - How to read the result

Demonstrate how card meanings change according to:

- The question.
- The position.
- The orientation.
- Other cards.
- The overall situation.

### Step 6 - Example consultation

Include one complete example reading with an explanation of how the result was constructed.

The user must be able to:
- Complete onboarding.
- Skip it.
- Reopen it later.
- Access individual lessons from the card encyclopedia.

Do not force repeated tutorials.

The guide must be concise enough for beginners but detailed enough to genuinely teach them.

---

# 3. QUESTION UNDERSTANDING AND AI ORCHESTRATION

Implement an architecture that separates question understanding from tarot execution.

The intended process is:

```text
User Question
    |
Question Normalization
    |
Intent and Context Analysis
    |
Missing Information Check
    |
Optional Clarification Dialogue
    |
Spread Selection
    |
User Starts Reading
    |
Secure Tarot Card Draw
    |
Contextual Interpretation
    |
Reading Synthesis
    |
Nox Explains the Result
    |
Follow-up Conversation
```

## 3.1. Question analysis

Create a structured representation of the question.

Potential fields:

- Original question.
- Normalized question.
- Main topic.
- Subtopic.
- User goal.
- Relevant entities.
- Timeframe.
- Existing context.
- Missing information.
- Confidence.
- Recommended spread category.

Do not hardcode an exhaustive list of possible topics.

Make classification extensible.

The system should be able to recognize new subjects without requiring a dedicated hardcoded spread for every subject.

## 3.2. Clarification logic

Do not ask unnecessary questions.

Ask a clarification only when missing information materially affects:

- The selected spread.
- The timeframe.
- The meaning of the question.
- The ability to produce a relevant interpretation.

Examples:

For an unclear relationship question, ask which aspect of the relationship the user wants to explore.

For a time-dependent goal, ask what timeframe they have in mind if necessary.

For a clearly expressed question, proceed directly.

Never ask the same question twice.

Store clarification answers within the active chat context.

## 3.3. AI provider architecture

The application must remain free to use without mandatory external APIs.

Implement a provider abstraction.

Potential providers:

1. Built-in deterministic question parser and dialogue fallback.
2. Ollama local models.
3. LM Studio local models.
4. Optional OpenAI-compatible external endpoints.

Requirements:

- AI disabled by default.
- No automatic model downloads.
- No mandatory API keys.
- No mandatory accounts.
- No mandatory GPU.
- Explicit user consent before external data transmission.
- Graceful fallback if an AI provider is unavailable.

The application must never become unusable just because AI is unavailable.

Do not bind the architecture to one AI vendor.

AI may assist with:
- Natural language understanding.
- Topic classification.
- Clarification suggestions.
- Spread recommendations.
- Narrative presentation.
- Follow-up dialogue.

AI must not:
- Select actual cards arbitrarily.
- Modify the secure random draw.
- Invent cards.
- Change a card's orientation after drawing.
- Invent unsupported traditional meanings.
- Contradict the structured tarot engine.
- Claim certainty about future events.

The Tarot Engine remains the authority for card selection, positions, meanings and reading data.

---

# 4. A GENUINELY CONTEXTUAL INTERPRETATION ENGINE

This is one of the most important features of the application.

Avoid superficial interpretations.

Every interpretation must be built using structured information.

The interpretation process should consider:

1. The tarot tradition used by the selected deck.
2. The card's traditional meaning.
3. The reversed or upright orientation.
4. The meaning of the spread position.
5. The user's original question.
6. The user's clarification answers.
7. Relevant context from the current chat.
8. Other cards in the spread.
9. Relationships between cards.
10. Contradictions and recurring patterns.

### Required interpretation structure

For each card:

**Card identity**
- Card name.
- Deck.
- Orientation.
- Spread position.

**Traditional meaning**
- Explain the archetype.
- Explain the symbolism.
- Include important visual elements.

**Position meaning**
- Explain what this position represents.
- Explain how the card modifies that meaning.

**Contextual meaning**
- Explain what this card means specifically for the user's question.
- Refer to details of the situation when relevant.
- Avoid generic descriptions.

**Relationship with other cards**
- Explain supporting or conflicting combinations.
- Identify repeating symbols, suits or archetypes.

**Practical reflection**
- Explain what the user can take away from this card.

### Overall reading

After explaining individual cards, produce:

- Short direct answer.
- Overall interpretation.
- Main supporting factors.
- Main obstacles.
- Important relationships between cards.
- Potential development.
- Practical advice.
- Optional follow-up question.

The answer must read like a coherent human consultation, not a database report.

## 4.1. Interpretation quality

The system must avoid:

- Repeating the same paragraph for every card.
- Generic positive statements.
- Making every reading sound optimistic.
- Arbitrary negative predictions.
- Fake numerical probabilities.
- Inventing hidden information about other people.
- Pretending to know facts not provided by the user.

Different questions may lead to different interpretations of the same card.

However, contextual flexibility must preserve the underlying tarot tradition.

---

# 5. FULL PERSISTENT CHAT SYSTEM

Chat support is a required product feature.

Users must be able to maintain multiple independent conversations with Nox.

Think of a proper desktop chat application integrated with tarot consultation functionality.

## Chat functionality

Support:

- Create a new chat.
- Rename a chat.
- Open an existing chat.
- Continue a previous conversation.
- Archive a chat.
- Delete a chat with confirmation.
- Search chat history.
- Save readings inside chats.
- Reopen historical readings.
- Ask follow-up questions.
- Start additional readings within an existing conversation.
- Export a conversation where practical.

Each chat should have:

- Stable ID.
- Title.
- Created timestamp.
- Updated timestamp.
- Messages.
- Associated reading sessions.
- Optional conversation summary.
- Context metadata.
- Selected deck information when relevant.

A chat can contain multiple readings.

A reading must remain associated with the chat in which it was created.

### Important separation

A chat is not a reading.

A reading is a structured tarot event within a chat.

Keep these concepts independent.

Suggested domain entities:

- Chat.
- ChatMessage.
- ReadingSession.
- QuestionAnalysis.
- ClarificationExchange.
- SpreadDefinition.
- DrawnCard.
- ReadingInterpretation.
- ConversationSummary.

Use appropriate domain boundaries.

Do not implement every entity immediately if the existing architecture requires incremental development.

Define the intended structure first.

## Conversation continuity

Nox should remember relevant context inside the active conversation.

Example:

User:
"Will I reach Titan?"

Nox:
"Let's explore your progression."

After the reading:

User:
"What about my biggest obstacle?"

Nox must understand that this question refers to the previous reading, not a completely new question.

If a user opens another chat, the previous conversation must not automatically leak into the new one.

Conversation context should be isolated by default.

---

# 6. CHAT PERFORMANCE AND TOKEN EFFICIENCY

The application must not send the entire conversation history to an AI model on every message.

Implement a context-building strategy.

Store complete messages locally, but send only relevant context to the selected provider.

Use:

1. Current user message.
2. Recent relevant messages.
3. Current conversation summary.
4. Relevant reading metadata.
5. Required card meanings and interpretation facts.

Maintain a compact conversation summary when necessary.

Update summaries incrementally rather than repeatedly summarizing the entire chat.

Do not send unrelated previous readings.

Do not repeatedly include the entire 78-card database in model prompts.

Use structured IDs and retrieve only relevant card information.

Keep prompts versioned and centralized.

Avoid embedding giant system prompts in source files.

Provider requests must support configurable context limits and output limits.

The user should be able to continue long conversations without the AI processing thousands of irrelevant tokens.

---

# 7. USER EXPERIENCE FOR READINGS

Implement the intended reading journey conceptually as follows:

### A. Enter the Archive

Nox welcomes the user.

The main screen provides:
- Start a reading.
- Continue conversation.
- Open history.
- Learn tarot.
- Browse decks.

### B. Describe the situation

The user enters a natural-language question.

Do not force category selection.

The system may suggest topic labels without blocking free input.

### C. Understand the question

Nox briefly confirms what he understood.

If necessary, he asks one clarifying question.

### D. Select a spread

Select an appropriate spread automatically, with an option for the user to change it.

Explain why it was selected.

### E. Prepare the reading

Introduce the selected spread and explain its positions.

The user can begin the reading.

### F. Draw cards

Use actual secure random selection.

Show a polished card shuffle and dealing experience.

Animations must not influence the random result.

Allow users to disable animation.

### G. Reveal and explain

Reveal cards clearly.

Show their traditional meanings and personalized interpretations.

Explain how each position contributes to the overall result.

### H. Final interpretation

Provide a cohesive answer that addresses the original question.

### I. Continue the conversation

Allow the user to ask follow-up questions in the same chat.

Preserve the reading context.

Never force the user to start again.

---

# 8. CONTENT AND DECK INDEPENDENCE

Maintain independent deck definitions.

The same tarot card identity can have different artwork across decks.

Deck-specific meanings and symbolic interpretations must be supported.

Do not hardcode card images or names into frontend components.

Use stable card IDs.

Preserve artwork licensing metadata.

Use the existing ASSET_RESEARCH.md and asset catalog.

Never ship unlicensed artwork.

The application must function with approved placeholder-free content even when additional decks are unavailable.

Do not generate AI tarot artwork.

---

# 9. ETHICAL AND CONTENT REQUIREMENTS

The tarot reader should be entertaining, thoughtful and psychologically responsible.

Do not present tarot as objective proof or guaranteed future knowledge.

Do not claim to know what another person secretly thinks.

Avoid frightening or manipulative predictions.

For medical, legal and financial questions, do not replace professional advice with tarot conclusions.

Be transparent about uncertainty.

Do not encourage dependency or repeated readings to resolve anxiety.

The reader should encourage reflection and independent decision-making.

---

# 10. IMPLEMENTATION AND PHASE CONTROL

Do not attempt to implement the complete application in one task.

Inspect the existing repository and documentation first.

Read:
- AGENTS.md.
- docs/PRODUCT.md.
- docs/ARCHITECTURE.md.
- docs/ROADMAP.md.
- The existing Phase 1 card-domain prompt.
- Existing content schemas.

Preserve existing work.

Then update the product specification and roadmap to include:

- Guided tarot introduction.
- Contextual question analysis.
- Clarification dialogue.
- Intelligent spread selection.
- Multi-layer interpretation.
- Persistent chats.
- Conversation context.
- Optional AI integration.
- Token-efficient context management.

Create a focused documentation file for the consultation and chat experience.

Suggested filename:

docs/TAROT_READER_EXPERIENCE.md

Keep it concise and refer to existing architecture documents rather than duplicating them.

## Immediate implementation scope

Continue Phase 1 without skipping the established card-domain task.

Implement or refine:

1. Card domain model.
2. Stable IDs for all 78 cards.
3. Major and Minor Arcana.
4. Suits and ranks.
5. Deck-independent card identity.
6. Upright and reversed orientation as draw-time data.
7. Typed spread and reading-related contracts where appropriate.
8. Serialization.
9. Validation rules.
10. Extensibility for future interpretations and localization.

Do not implement the full AI chat system in this milestone.

Instead, establish clear domain boundaries and document how the future question analysis, reading orchestration and chat functionality will connect to the tarot engine.

Create the next focused development prompts for the subsequent milestones.

Do not rewrite the frontend unnecessarily.

---

# 11. PROJECT TOKEN ECONOMY

Follow the existing token-efficiency rules.

- Read AGENTS.md first.
- Read only relevant project documents.
- Do not repeat Phase 0.
- Do not inspect the whole repository unnecessarily.
- Do not dump entire source files.
- Prefer targeted changes.
- Avoid duplicated documentation.
- Keep one active task prompt.
- Archive completed task prompts.
- Record important decisions once.
- Use short implementation reports.
- Do not introduce unnecessary abstractions.
- Do not regenerate existing files without a reason.

All future Codex task prompts must be in English.

When the current task is completed:
- Move its prompt from `prompts/В_работе/` to `prompts/Старые_промпты/`.
- Save the next focused task in `prompts/В_работе/`.
- Preserve the prompt management convention.

---

# 12. VALIDATION RULES

Important environment limitations were previously identified:

- Rust was unavailable.
- Package registry access was restricted.
- pnpm could not generate a lockfile.

Do not repeat network installation attempts without first confirming that the environment has changed.

Do not claim that code compiles unless compilation has actually been performed.

Do not execute automated tests, builds or emulator operations without explicit user authorization.

Tests and validation instructions may be prepared for a later authorized run.

Review source changes manually and clearly distinguish verified results from unverified implementation.

---

# 13. REQUIRED FINAL REPORT

At the end, report:

1. Updated product requirements.
2. New architecture decisions.
3. Card-domain implementation progress.
4. Chat architecture decisions.
5. New documentation.
6. Modified source files.
7. Artwork and licensing considerations.
8. Environment limitations.
9. Validation actually performed.
10. The next concrete development task.

Do not mark a feature completed if it only exists in documentation.

Do not claim that AI integration works before an actual provider has been implemented and verified.

Do not claim that persistent chats work before actual storage and retrieval are implemented.

**FINAL PRODUCT VISION**

FURRY ARCANA should feel like a real tarot consultation with a knowledgeable, memorable furry character.

Users should be able to ask ordinary and unusual questions in natural language, receive thoughtful clarification when needed, experience a properly conducted reading, understand every card and continue the conversation in persistent chats.

The application should remain fast, lightweight, private, usable without payments and fully functional without mandatory external AI services.

Continue from the existing project state. Do not restart the project.

Start by inspecting the current repository and integrating these requirements into the existing development plan.