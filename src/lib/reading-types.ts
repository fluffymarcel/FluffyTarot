export type Locale = 'en' | 'ru' | 'uk';
export type ContextLens =
  | 'general'
  | 'relationships'
  | 'career'
  | 'education'
  | 'finances'
  | 'personalDevelopment'
  | 'decisions'
  | 'goalsCompetition';
export type SpreadDifficulty = 'beginner' | 'intermediate' | 'advanced';
export type CardOrientation = 'upright' | 'reversed';
export type InterpretationOutcome = 'complete' | 'needs_clarification' | 'outside_tarot' | 'incomplete';

export interface LocalizedText {
  en?: string;
  ru?: string;
  uk?: string;
}

export interface QuestionAnalysis {
  originalQuestion: string;
  followUpContext?: string | null;
  normalizedQuestion: string;
  locale: Locale;
  domain: { kind: string; subject?: string | null };
  suppliedContext?: string | null;
  unknownUserFacts: string[];
  assumptions: string[];
  intent: string;
  contextLens: ContextLens;
  contextCandidates: ContextLens[];
  contextSource: 'deterministic_rule' | 'user_selected' | 'general_fallback';
  confidence: 'high' | 'medium' | 'low';
  state: 'ready' | 'needs_clarification' | 'outside_tarot';
  timeframe: string | null;
  goalContext?: { currentProgress: string | null; target: string | null; timeframe: string | null } | null;
  riskFlags: string[];
  matchedCues: string[];
  spreadCategoryTags: string[];
  clarification: LocalizedText | null;
  clarificationSkipped: boolean;
  analysisVersion: string;
}

export interface SpreadPosition {
  id: string;
  order: number;
  name: LocalizedText;
  description: LocalizedText;
  semanticMeaning: LocalizedText;
  interpretationGuidance: LocalizedText;
  readingRole: LocalizedText;
}

export interface SpreadDefinition {
  id: string;
  version: number;
  name: LocalizedText;
  category: string;
  traditionId: string | null;
  metadata: {
    description: LocalizedText;
    purpose: LocalizedText;
    suitableQuestionCategories: string[];
    recommendedCardCount: number;
    difficulty: SpreadDifficulty;
    estimatedMinutes: number;
    usageRecommendation: LocalizedText | null;
  };
  cardCount: number;
  positions: SpreadPosition[];
  relationships: Array<{
    fromPositionId: string;
    toPositionId: string;
    kind: string;
    explanation: LocalizedText;
  }>;
  layout: {
    kind: string;
    rows: number;
    columns: number;
    positions: Array<{ positionId: string; row: number; column: number }>;
  } | null;
}

export interface SpreadCatalog {
  version: number;
  spreads: SpreadDefinition[];
}

export interface CardCatalog {
  cards: Array<{
    id: string;
    arcana: 'major' | 'minor';
    suit: 'wands' | 'cups' | 'swords' | 'pentacles' | null;
    rank: string;
    order: number;
    name: LocalizedText;
  }>;
}

export interface SpreadRecommendation {
  spreadId: string;
  score: number;
  reasons: string[];
}

export interface ReadingSessionView {
  requestId: string;
  analysis: QuestionAnalysis;
  snapshot: ReadingSnapshot;
  spread: SpreadDefinition;
  persistenceStatus: 'saved' | 'pending';
  saveError: IpcError | null;
}

export interface ReadingHistoryEntry {
  readingId: string; requestId: string; question: string; title: string;
  createdAtUtcUnixMs: number; spreadId: string; spreadName: string;
  spreadVersion: number; cardCount: number; context: ContextLens;
  locale: Locale; status: string;
}

export interface ReadingSnapshot {
  schemaVersion: number;
  readingId: string;
  deckId: string;
  deckVersion: number;
  visualDeck?: { id: string; version: number } | null;
  spreadId: string;
  spreadVersion: number;
  createdAtUtcUnixMs: number;
  drawingAlgorithmVersion: string;
  originalQuestion: string;
  drawnCards: Array<{
    cardId: string;
    positionId: string;
    positionIndex: number;
    orientation: CardOrientation;
  }>;
}

export interface PositionInterpretation {
  positionId: string;
  positionIndex: number;
  positionName: string;
  cardId: string;
  cardName: string;
  archetype: string;
  orientation: CardOrientation;
  meaning: string;
  contextualMeaning: string;
  questionLink: string;
  positionGuidance: string;
  practicalAdvice: string;
  reflection: string;
  visualSymbolism: string[];
  psychology: string;
  cautions: string[];
  sources: string[];
}

export interface RelationshipInterpretation {
  fromPositionId: string;
  toPositionId: string;
  kindCode: string;
  relationshipKind: string;
  explanation: string;
}

export interface ReadingInterpretation {
  responseSchemaVersion: number;
  engineVersion: string;
  outcome: InterpretationOutcome;
  locale: Locale;
  readingId: string;
  deckId: string;
  deckVersion: number;
  spreadId: string;
  spreadVersion: number;
  questionAnalysisVersion: string;
  traditionId: string;
  knowledgeCatalogVersion: number;
  questionContext: ContextLens;
  summary: string;
  spreadSynthesis: string;
  positions: PositionInterpretation[];
  relationships: RelationshipInterpretation[];
  observations: Array<{ kind: string; count: number; text: string }>;
  practicalGuidance: string[];
  followUpQuestions: string[];
  notices: string[];
  incompleteReasons: string[];
}

export interface ResolvedAiInterpretation {
  readingId: string;
  locale: Locale;
  answer: string;
  references: Array<{
    positionId: string;
    positionName: string;
    cardId: string;
    cardName: string;
    orientation: CardOrientation;
  }>;
}

export interface IpcError {
  code: string;
  messages: Record<Locale, string>;
}
