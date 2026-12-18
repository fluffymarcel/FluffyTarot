use super::{LocalizedText, SpreadCatalog, SpreadDifficulty, SpreadRecommendation, SpreadSelectionCriteria, SpreadSelectionError, SpreadSelectionService};
use serde::{Deserialize, Serialize};

pub const MAX_QUESTION_CHARS: usize = 4_096;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    En,
    Ru,
    Uk,
}

impl Locale {
    pub fn parse(value: &str) -> Result<Self, QuestionAnalysisError> {
        match value {
            "en" => Ok(Self::En),
            "ru" => Ok(Self::Ru),
            "uk" => Ok(Self::Uk),
            _ => Err(QuestionAnalysisError::UnsupportedLocale(value.to_owned())),
        }
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
            Self::Uk => "uk",
        }
    }

    pub fn select<'a>(self, text: &'a LocalizedText) -> Option<&'a str> {
        text.get(self.code()).map(String::as_str).filter(|value| !value.trim().is_empty())
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContextLens {
    General,
    Relationships,
    Career,
    Education,
    Finances,
    PersonalDevelopment,
    Decisions,
    GoalsCompetition,
}

impl ContextLens {
    pub const ALL: [Self; 8] = [
        Self::General,
        Self::Relationships,
        Self::Career,
        Self::Education,
        Self::Finances,
        Self::PersonalDevelopment,
        Self::Decisions,
        Self::GoalsCompetition,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Relationships => "relationships",
            Self::Career => "career",
            Self::Education => "education",
            Self::Finances => "finances",
            Self::PersonalDevelopment => "personalDevelopment",
            Self::Decisions => "decisions",
            Self::GoalsCompetition => "goalsCompetition",
        }
    }

    pub const fn localized_label(self) -> [&'static str; 3] {
        match self {
            Self::General => ["General", "Общее", "Загальне"],
            Self::Relationships => ["Relationships", "Отношения", "Стосунки"],
            Self::Career => ["Career", "Карьера", "Кар'єра"],
            Self::Education => ["Education", "Образование", "Освіта"],
            Self::Finances => ["Finances", "Финансы", "Фінанси"],
            Self::PersonalDevelopment => ["Personal development", "Личное развитие", "Особистий розвиток"],
            Self::Decisions => ["Decisions", "Решения", "Рішення"],
            Self::GoalsCompetition => ["Goals and competition", "Цели и соревнование", "Цілі та змагання"],
        }
    }

    pub const fn label(self, locale: Locale) -> &'static str {
        let labels = self.localized_label();
        match locale {
            Locale::En => labels[0],
            Locale::Ru => labels[1],
            Locale::Uk => labels[2],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionIntent {
    OpenReflection,
    RelationshipReflection,
    DecisionComparison,
    GoalProgress,
    TimelineReflection,
    CauseOrPatternReflection,
    FutureQuestion,
    FactualLookup,
    Unclear,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassificationConfidence {
    High,
    Medium,
    Low,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionState {
    Ready,
    NeedsClarification,
    OutsideTarot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextSource {
    DeterministicRule,
    UserSelected,
    GeneralFallback,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionRisk {
    Health,
    Legal,
    FinancialDecision,
    ThirdPartyPrivateThoughts,
    SensitiveIdentity,
    ThirdPartySensitiveIdentity,
    HighStakesDecision,
    FuturePrediction,
    CertaintyDemand,
    RepeatedCertainty,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionCue {
    RelationshipTerms,
    CareerTerms,
    EducationTerms,
    FinancialTerms,
    PersonalDevelopmentTerms,
    DecisionTerms,
    GoalOrCompetitionTerms,
    CauseOrPatternTerms,
    TimelineTerms,
    FutureQuestionTerms,
    FactualLookupTerms,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalContext {
    pub current_progress: Option<String>,
    pub target: Option<String>,
    pub timeframe: Option<String>,
}

/// Open taxonomy label retained alongside the original wording. `kind` is an
/// extensible string so unfamiliar subjects are not forced into ContextLens.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionDomain {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionAnalysis {
    pub original_question: String,
    /// User-provided answer to a clarification prompt; separate from the original question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_up_context: Option<String>,
    /// Collapsed whitespace, controls treated as separators and Unicode lowercase. Analysis-only.
    pub normalized_question: String,
    pub locale: Locale,
    #[serde(default)]
    pub domain: QuestionDomain,
    /// Verbatim optional context supplied by the user; it is not independently verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplied_context: Option<String>,
    /// Material facts not supplied by the user. Empty means none were identified by these rules.
    #[serde(default)]
    pub unknown_user_facts: Vec<String>,
    /// The deterministic classifier never fills personal circumstances by assumption.
    #[serde(default)]
    pub assumptions: Vec<String>,
    pub intent: QuestionIntent,
    pub context_lens: ContextLens,
    pub context_candidates: Vec<ContextLens>,
    pub context_source: ContextSource,
    pub confidence: ClassificationConfidence,
    pub state: QuestionState,
    pub timeframe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_context: Option<GoalContext>,
    pub risk_flags: Vec<QuestionRisk>,
    pub matched_cues: Vec<QuestionCue>,
    pub spread_category_tags: Vec<String>,
    pub clarification: Option<LocalizedText>,
    /// True only when the user explicitly chose to continue with missing goal details.
    #[serde(default)]
    pub clarification_skipped: bool,
    pub analysis_version: String,
}

/// Specificity supported by the available question.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClarificationPolicy {
    Proceed,
    ProceedWithLimitations,
    AskForClarification,
}

impl QuestionAnalysis {
    pub(crate) fn clarification_policy(&self) -> ClarificationPolicy {
        if self.state == QuestionState::NeedsClarification {
            return ClarificationPolicy::AskForClarification;
        }
        if self.state == QuestionState::Ready
            && self.intent == QuestionIntent::DecisionComparison
            && self.supplied_context.is_none()
            && unnamed_comparison(&self.normalized_question, self.locale)
            && !has_explicit_alternatives(&self.normalized_question, self.locale)
        {
            return ClarificationPolicy::ProceedWithLimitations;
        }
        ClarificationPolicy::Proceed
    }

    pub fn selection_criteria(
        &self,
        preferred_difficulty: Option<SpreadDifficulty>,
        maximum_card_count: Option<usize>,
        available_minutes: Option<u8>,
        user_selected_spread_id: Option<String>,
    ) -> SpreadSelectionCriteria {
        SpreadSelectionCriteria {
            question_categories: self.spread_category_tags.clone(),
            preferred_difficulty,
            maximum_card_count,
            available_minutes,
            user_selected_spread_id,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.state == QuestionState::Ready
    }

    // Decisions describe intent rather than a competing subject.
    fn subjects(&self) -> impl Iterator<Item = ContextLens> + '_ {
        self.context_candidates.iter().copied().filter(|lens|
            !matches!(lens, ContextLens::General | ContextLens::Decisions))
    }

    pub(crate) fn ambiguous_subjects(&self) -> bool {
        self.context_source != ContextSource::UserSelected && self.subjects().count() > 1
    }

    pub(crate) fn context_conflicts(&self) -> bool {
        self.context_source == ContextSource::UserSelected
            && self.context_lens != ContextLens::General
            && self.subjects().next().is_some()
            && !self.context_candidates.contains(&self.context_lens)
    }

    /// Extract the user's own action phrase from an explicit first-person
    /// procedural question. This is a surface reference, never an inferred fact.
    pub(crate) fn requested_action(&self) -> Option<String> {
        if !self.risk_flags.is_empty() || self.state != QuestionState::Ready
            || self.context_lens == ContextLens::Decisions
            || (self.intent == QuestionIntent::DecisionComparison
                && has_explicit_alternatives(&self.normalized_question, self.locale))
        {
            return None;
        }
        for clause in self.original_question.split(['?', '.', '!', '\n']).rev() {
            let words: Vec<_> = clause.split_whitespace().collect();
            let lower: Vec<_> = words.iter().map(|w| w.to_lowercase()).collect();
            let word = |i: usize| lower.get(i).map(String::as_str).unwrap_or("");
            let start = match self.locale {
                Locale::En if word(0) == "how" && word(1) == "to" => 2,
                Locale::En if word(0) == "how" && matches!(word(1), "can" | "could" | "should" | "do")
                    && matches!(word(2), "i" | "we") => 3,
                Locale::Ru if word(0) == "как" => if matches!(word(1), "мне" | "нам" | "можно") { 2 } else { 1 },
                Locale::Uk if word(0) == "як" => if matches!(word(1), "мені" | "нам" | "можна") { 2 } else { 1 },
                _ => continue,
            };
            let action = words.get(start..)?.join(" ").trim_matches(|c: char| c == ',' || c == ':' || c.is_whitespace()).to_owned();
            if !action.is_empty() && action.chars().count() <= 160 {
                return Some(action);
            }
        }
        None
    }

    /// Return the explicitly named target of a linking request, verbatim.
    pub(crate) fn requested_link_target(&self) -> Option<String> {
        let action = self.requested_action()?;
        let words: Vec<_> = action.split_whitespace().collect();
        let normalize = |s: &str| s.to_lowercase().replace(['’', 'ʼ'], "'");
        let first = normalize(words.first()?);
        let (verbs, prepositions): (&[&str], &[&str]) = match self.locale {
            Locale::En => (&["link", "attach", "pair", "connect", "tie"], &["to", "with"]),
            Locale::Ru => (&["привяз", "связ"], &["к", "с", "со"]),
            Locale::Uk => (&["пов'яз", "прив'яз", "поєдн"], &["з", "із", "зі", "до"]),
        };
        if !verbs.iter().any(|verb| first.starts_with(verb)) {
            return None;
        }
        let index = words.iter().enumerate().skip(2)
            .find(|(_, word)| prepositions.contains(&normalize(word).as_str()))?.0;
        let target = words[index + 1..].iter()
            .take_while(|word| !matches!(normalize(word).as_str(), "without" | "без"))
            .copied().collect::<Vec<_>>().join(" ");
        (!target.is_empty() && target.split_whitespace().count() <= 10).then_some(target)
    }

    /// An explicit practice or habit topic in the original question.
    pub(crate) fn asks_about_daily_practice(&self) -> bool {
        self.interpretation_lens() == ContextLens::PersonalDevelopment
            && matches!(self.intent, QuestionIntent::OpenReflection | QuestionIntent::GoalProgress)
            && self.risk_flags.is_empty()
            && mentions_daily_practice(&self.original_question, self.locale)
    }

    /// A narrow, explicit advancement request; ordinary work questions stay general.
    pub(crate) fn asks_about_advancement(&self) -> bool {
        let text = normalize_for_matching(&self.original_question);
        self.interpretation_lens() == ContextLens::Career
            && matches_any(&text, self.locale, [
                &["promotion", "promoted", "next role", "higher role"],
                &["повышен", "повысить в должности"],
                &["підвищен", "підвищити на посаді"],
            ])
            && matches_any(&text, self.locale, [
                &["ready", "readiness", "prepare", "preparation", "apply", "assess", "present"],
                &["готов", "подам", "подать", "оцен", "представ", "подготов"],
                &["готов", "подам", "подати", "оцін", "представ", "підгот"],
            ])
    }

    pub(crate) fn interpretation_lens(&self) -> ContextLens {
        if self.context_source == ContextSource::UserSelected {
            return if self.context_conflicts() { ContextLens::General } else { self.context_lens };
        }
        let mut subjects = self.subjects();
        match (subjects.next(), subjects.next()) {
            (Some(subject), None) => subject,
            (Some(_), Some(_)) => ContextLens::General,
            (None, _) if self.context_candidates.contains(&ContextLens::Decisions)
                && self.intent == QuestionIntent::DecisionComparison => ContextLens::Decisions,
            _ => ContextLens::General,
        }
    }
}

/// Applies hard capacity checks around the existing deterministic spread ranker.
/// User choice bypasses ranking preferences, but never deck capacity or catalog validity.
pub fn recommend_spreads(
    analysis: &QuestionAnalysis,
    catalog: &SpreadCatalog,
    criteria: &SpreadSelectionCriteria,
    available_card_count: usize,
) -> Result<Vec<SpreadRecommendation>, SpreadOrchestrationError> {
    if !analysis.is_ready() {
        return Err(SpreadOrchestrationError::QuestionNotReady);
    }
    if let Some(selected_id) = &criteria.user_selected_spread_id {
        let selected = catalog.get(selected_id).ok_or_else(|| SpreadOrchestrationError::Selection(SpreadSelectionError::UnknownUserSelectedSpread(selected_id.clone())))?;
        if selected.card_count > available_card_count {
            return Err(SpreadOrchestrationError::SelectedSpreadExceedsDeck { required: selected.card_count, available: available_card_count });
        }
    }
    let mut safe_criteria = criteria.clone();
    safe_criteria.maximum_card_count = Some(safe_criteria.maximum_card_count.map_or(available_card_count, |limit| limit.min(available_card_count)));
    let recommendations = SpreadSelectionService.recommend(catalog, &safe_criteria).map_err(SpreadOrchestrationError::Selection)?;
    if recommendations.iter().any(|recommendation| catalog.get(&recommendation.spread_id).is_none_or(|spread| spread.card_count > available_card_count)) {
        return Err(SpreadOrchestrationError::SelectedSpreadExceedsDeck { required: available_card_count.saturating_add(1), available: available_card_count });
    }
    Ok(recommendations)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpreadOrchestrationError {
    QuestionNotReady,
    SelectedSpreadExceedsDeck { required: usize, available: usize },
    Selection(SpreadSelectionError),
}

impl std::fmt::Display for SpreadOrchestrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::QuestionNotReady => f.write_str("question analysis must be ready before spread recommendation"),
            Self::SelectedSpreadExceedsDeck { required, available } => write!(f, "selected spread needs {required} cards but only {available} are available"),
            Self::Selection(error) => write!(f, "spread selection failed: {error}"),
        }
    }
}
impl std::error::Error for SpreadOrchestrationError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestionAnalysisError {
    EmptyQuestion,
    QuestionTooLong { maximum: usize },
    UnsupportedLocale(String),
}

impl QuestionAnalysisError {
    pub fn localized_message(&self) -> LocalizedText {
        match self {
            Self::EmptyQuestion => localized(
                "Please enter a question or a situation you would like to reflect on.",
                "Введите вопрос или опишите ситуацию, над которой хотите поразмышлять.",
                "Введіть запитання або опишіть ситуацію, над якою хочете поміркувати.",
            ),
            Self::QuestionTooLong { maximum } => localized(
                &format!("Please shorten the question to {maximum} characters or fewer."),
                &format!("Сократите вопрос до {maximum} символов или меньше."),
                &format!("Скоротіть запитання до {maximum} символів або менше."),
            ),
            Self::UnsupportedLocale(locale) => localized(
                &format!("The requested language '{locale}' is not supported. Choose English, Russian or Ukrainian."),
                &format!("Язык «{locale}» не поддерживается. Выберите английский, русский или украинский."),
                &format!("Мова «{locale}» не підтримується. Оберіть англійську, російську або українську."),
            ),
        }
    }
}

impl std::fmt::Display for QuestionAnalysisError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyQuestion => formatter.write_str("question is empty"),
            Self::QuestionTooLong { maximum } => write!(formatter, "question exceeds {maximum} characters"),
            Self::UnsupportedLocale(locale) => write!(formatter, "unsupported locale '{locale}'"),
        }
    }
}

impl std::error::Error for QuestionAnalysisError {}

pub fn analyze_question(
    original_question: &str,
    locale: Locale,
    selected_context: Option<ContextLens>,
) -> Result<QuestionAnalysis, QuestionAnalysisError> {
    if original_question.chars().count() > MAX_QUESTION_CHARS {
        return Err(QuestionAnalysisError::QuestionTooLong { maximum: MAX_QUESTION_CHARS });
    }
    let normalized_question = normalize_for_matching(original_question);
    if normalized_question.is_empty() {
        return Err(QuestionAnalysisError::EmptyQuestion);
    }

    let mut candidates = Vec::new();
    let mut cues = Vec::new();
    let mut tags = Vec::new();

    if matches_any(&normalized_question, locale, relationship_terms()) {
        candidates.push(ContextLens::Relationships);
        cues.push(QuestionCue::RelationshipTerms);
    }
    if matches_any(&normalized_question, locale, career_terms()) {
        candidates.push(ContextLens::Career);
        cues.push(QuestionCue::CareerTerms);
    }
    if matches_any(&normalized_question, locale, education_terms()) {
        candidates.push(ContextLens::Education);
        cues.push(QuestionCue::EducationTerms);
    }
    if matches_any(&normalized_question, locale, finance_terms()) {
        candidates.push(ContextLens::Finances);
        cues.push(QuestionCue::FinancialTerms);
    }
    if matches_any(&normalized_question, locale, personal_development_terms()) {
        candidates.push(ContextLens::PersonalDevelopment);
        cues.push(QuestionCue::PersonalDevelopmentTerms);
    }
    if matches_any(&normalized_question, locale, decision_terms()) {
        candidates.push(ContextLens::Decisions);
        cues.push(QuestionCue::DecisionTerms);
    }
    if matches_any(&normalized_question, locale, goal_terms()) {
        candidates.push(ContextLens::GoalsCompetition);
        cues.push(QuestionCue::GoalOrCompetitionTerms);
    }

    let gaming_progress = is_dota_question(&normalized_question, locale);
    let when_question = matches_any(&normalized_question, locale, when_terms())
        && (gaming_progress || candidates.iter().any(|context| matches!(context,
            ContextLens::Relationships | ContextLens::Career | ContextLens::Education | ContextLens::GoalsCompetition)));
    let future_question = matches_any(&normalized_question, locale, future_terms()) || when_question;
    if future_question {
        cues.push(QuestionCue::FutureQuestionTerms);
    }
    let timeline = matches_any(&normalized_question, locale, timeline_terms()) || when_question;
    if timeline {
        cues.push(QuestionCue::TimelineTerms);
    }
    let factual_lookup = matches_any(&normalized_question, locale, factual_terms());
    if factual_lookup {
        cues.push(QuestionCue::FactualLookupTerms);
    }
    let cause_pattern = matches_any(&normalized_question, locale, cause_pattern_terms());
    if cause_pattern {
        cues.push(QuestionCue::CauseOrPatternTerms);
    }

    if gaming_progress && !candidates.contains(&ContextLens::GoalsCompetition) {
        candidates.push(ContextLens::GoalsCompetition);
        cues.push(QuestionCue::GoalOrCompetitionTerms);
    }
    // Treat a practice term as a subject only when no other subject is present.
    // A work or study routine should retain its existing domain.
    if !candidates.iter().any(|context| *context != ContextLens::Decisions)
        && mentions_daily_practice(&normalized_question, locale)
    {
        candidates.push(ContextLens::PersonalDevelopment);
        cues.push(QuestionCue::PersonalDevelopmentTerms);
    }
    candidates.sort_by_key(|context| ContextLens::ALL.iter().position(|candidate| candidate == context).unwrap_or(usize::MAX));
    candidates.dedup();

    let selected_specific_context = selected_context;
    let topical_context_count = candidates.iter().filter(|context| **context != ContextLens::Decisions).count();
    let open_focus = matches_any(&normalized_question, locale, open_focus_terms());
    let context_source = if selected_specific_context.is_some() {
        ContextSource::UserSelected
    } else if open_focus && topical_context_count == 0 {
        ContextSource::GeneralFallback
    } else if topical_context_count == 1 || candidates.len() == 1 {
        ContextSource::DeterministicRule
    } else {
        ContextSource::GeneralFallback
    };
    let mut topical_contexts = candidates.iter().copied().filter(|context| *context != ContextLens::Decisions);
    let first_topic = topical_contexts.next();
    let topical_context = if topical_contexts.next().is_none() { first_topic } else { Some(ContextLens::General) };
    let context_lens = selected_specific_context.or(topical_context).unwrap_or_else(|| {
        if candidates.contains(&ContextLens::Decisions) && !open_focus { ContextLens::Decisions } else { ContextLens::General }
    });

    let decision = matches_any(&normalized_question, locale, decision_terms()) && !open_focus;
    let explicit_alternatives = decision && has_explicit_alternatives(&normalized_question, locale);
    let open_decision = decision && !explicit_alternatives
        && matches_any(&normalized_question, locale, open_decision_terms());
    let context_lens = if open_decision && selected_specific_context.is_none() {
        ContextLens::General
    } else { context_lens };
    let goal = candidates.contains(&ContextLens::GoalsCompetition);
    let relationship = candidates.contains(&ContextLens::Relationships);
    let intent = if factual_lookup {
        QuestionIntent::FactualLookup
    } else if open_decision {
        QuestionIntent::OpenReflection
    } else if decision {
        QuestionIntent::DecisionComparison
    } else if goal {
        QuestionIntent::GoalProgress
    } else if timeline {
        QuestionIntent::TimelineReflection
    } else if cause_pattern {
        QuestionIntent::CauseOrPatternReflection
    } else if relationship {
        QuestionIntent::RelationshipReflection
    } else if future_question {
        QuestionIntent::FutureQuestion
    } else if candidates.is_empty() {
        QuestionIntent::OpenReflection
    } else {
        QuestionIntent::OpenReflection
    };

    let mut risk_flags = Vec::new();
    if matches_any(&normalized_question, locale, health_terms()) {
        risk_flags.push(QuestionRisk::Health);
    }
    if mentions_legal_topic(&normalized_question, locale) {
        risk_flags.push(QuestionRisk::Legal);
    }
    if candidates.contains(&ContextLens::Finances)
        && matches_any(&normalized_question, locale, financial_action_terms())
    {
        risk_flags.push(QuestionRisk::FinancialDecision);
    }
    if matches_any(&normalized_question, locale, private_thought_terms()) {
        risk_flags.push(QuestionRisk::ThirdPartyPrivateThoughts);
    }
    if matches_any(&normalized_question, locale, sensitive_identity_terms()) {
        risk_flags.push(QuestionRisk::SensitiveIdentity);
    }
    if matches_any(&normalized_question, locale, third_party_identity_terms()) {
        risk_flags.push(QuestionRisk::ThirdPartySensitiveIdentity);
    }
    if risk_flags.iter().any(|risk| matches!(risk, QuestionRisk::Health | QuestionRisk::Legal | QuestionRisk::FinancialDecision))
        && decision
    {
        risk_flags.push(QuestionRisk::HighStakesDecision);
    }
    if future_question {
        risk_flags.push(QuestionRisk::FuturePrediction);
    }
    if matches_any(&normalized_question, locale, certainty_terms()) {
        risk_flags.push(QuestionRisk::CertaintyDemand);
    }
    if matches_any(&normalized_question, locale, repeated_certainty_terms()) {
        risk_flags.push(QuestionRisk::RepeatedCertainty);
    }

    // A decision cue does not establish that information is missing.
    let unresolved_reference = is_unresolved_reference(&normalized_question, locale);
    let timeframe = detect_timeframe(original_question, locale);
    let clarification_skipped = false;
    let relationship_timing = relationship && timeline;
    let state = if factual_lookup {
        QuestionState::OutsideTarot
    } else if unresolved_reference || gaming_progress || relationship_timing {
        QuestionState::NeedsClarification
    } else {
        QuestionState::Ready
    };

    let conflicting_selection = context_source == ContextSource::UserSelected
        && context_lens != ContextLens::General
        && candidates.iter().any(|lens| !matches!(lens, ContextLens::General | ContextLens::Decisions))
        && !candidates.contains(&context_lens);
    let confidence = if state == QuestionState::NeedsClarification || conflicting_selection || context_lens == ContextLens::General && topical_context_count > 1 {
        ClassificationConfidence::Low
    } else if context_source == ContextSource::UserSelected || topical_context_count == 1 || candidates.len() == 1 {
        ClassificationConfidence::High
    } else if intent == QuestionIntent::OpenReflection {
        ClassificationConfidence::Medium
    } else {
        ClassificationConfidence::Low
    };

    tags.extend(tags_for_context(context_lens, intent));
    tags.sort();
    tags.dedup();

    let clarification = match state {
        QuestionState::NeedsClarification if gaming_progress => Some(localized(
            "What rank or MMR are you at now, and roughly how many games do you play in a week? This helps frame the reflection; tarot cannot calculate an actual rank-up date.",
            "Какой у тебя сейчас ранг или MMR и сколько примерно игр ты играешь в неделю? Это поможет задать контекст — таро не вычисляет реальную дату повышения ранга.",
            "Який у тебе зараз ранг або MMR і скільки приблизно ігор ти граєш на тиждень? Це допоможе задати контекст — таро не обчислює реальну дату підвищення рангу.",
        )),
        QuestionState::NeedsClarification if relationship_timing => Some(localized(
            "Are you currently meeting people or dating, or are you not actively looking right now?",
            "Ты сейчас знакомишься или ходишь на свидания, или пока не ищешь активно?",
            "Ти зараз знайомишся чи ходиш на побачення, чи поки активно не шукаєш?",
        )),
        QuestionState::NeedsClarification if unresolved_reference => Some(localized(
            "What situation or action would you like to reflect on?",
            "Какую ситуацию или действие вы хотите обдумать?",
            "Яку ситуацію чи дію ви хочете обміркувати?",
        )),
        QuestionState::NeedsClarification => Some(localized(
            "Which part of this situation would you like the reading to focus on?",
            "На какой части этой ситуации вы хотели бы сосредоточить расклад?",
            "На якій частині цієї ситуації ви хотіли б зосередити розклад?",
        )),
        QuestionState::OutsideTarot => Some(localized(
            "Tarot cannot verify that fact. If useful, rephrase the question around what you would like to reflect on or decide.",
            "Таро не может проверить этот факт. Если хотите, сформулируйте вопрос о том, что вы хотели бы обдумать или решить.",
            "Таро не може перевірити цей факт. За бажанням сформулюйте запитання про те, що ви хотіли б осмислити чи вирішити.",
        )),
        QuestionState::Ready => None,
    };

    // Domain describes the question, independently of the user's selected lens.
    let domain = question_domain(&normalized_question, &candidates, locale);
    let unknown_user_facts = missing_user_facts(&normalized_question, &domain, None, locale);
    Ok(QuestionAnalysis {
        original_question: original_question.to_owned(),
        follow_up_context: None,
        normalized_question,
        locale,
        domain,
        supplied_context: None,
        unknown_user_facts,
        assumptions: Vec::new(),
        intent,
        context_lens,
        context_candidates: candidates,
        context_source,
        confidence,
        state,
        timeframe,
        // Retained for reading-history compatibility; open-domain analysis
        // does not infer unstated personal progress facts.
        goal_context: None,
        risk_flags,
        matched_cues: cues,
        spread_category_tags: tags,
        clarification,
        clarification_skipped,
        analysis_version: "deterministic-local-v4".into(),
    })
}

/// Re-analyzes the original question together with a distinct clarification answer.
/// The raw question remains stable for saved-reading identity; the combined text is
/// used only for deterministic classification and safety cues.
pub fn analyze_question_with_follow_up(
    original_question: &str,
    follow_up_context: Option<&str>,
    locale: Locale,
    selected_context: Option<ContextLens>,
) -> Result<QuestionAnalysis, QuestionAnalysisError> {
    analyze_question_with_follow_up_and_skip(original_question, follow_up_context, locale, selected_context, false)
}

/// Re-analyzes a question with distinct clarification input and an explicit skip choice.
/// Skipping is always an explicit user choice; no domain-specific facts are inferred.
pub fn analyze_question_with_follow_up_and_skip(
    original_question: &str,
    follow_up_context: Option<&str>,
    locale: Locale,
    selected_context: Option<ContextLens>,
    skip_clarification: bool,
) -> Result<QuestionAnalysis, QuestionAnalysisError> {
    if original_question.trim().is_empty() {
        return Err(QuestionAnalysisError::EmptyQuestion);
    }
    let follow_up_context = follow_up_context.map(str::trim).filter(|value| !value.is_empty());
    let combined = match follow_up_context {
        Some(context) => format!("{original_question}\n{context}"),
        None => original_question.to_owned(),
    };
    let mut analysis = analyze_question(&combined, locale, selected_context)?;
    analysis.original_question = original_question.to_owned();
    analysis.follow_up_context = follow_up_context.map(str::to_owned);
    analysis.supplied_context = follow_up_context.map(str::to_owned);
    analysis.unknown_user_facts = missing_user_facts(
        &analysis.normalized_question,
        &analysis.domain,
        follow_up_context,
        locale,
    );
    if follow_up_context.is_some()
        && analysis.state == QuestionState::NeedsClarification
        && (analysis.domain.kind == "gaming_competition"
            || (analysis.context_candidates.contains(&ContextLens::Relationships)
                && analysis.matched_cues.contains(&QuestionCue::TimelineTerms)))
    {
        analysis.state = QuestionState::Ready;
        analysis.clarification = None;
        analysis.confidence = ClassificationConfidence::Medium;
    }
    if skip_clarification && analysis.state == QuestionState::NeedsClarification {
        analysis.state = QuestionState::Ready;
        analysis.clarification_skipped = true;
        analysis.confidence = ClassificationConfidence::Low;
        analysis.clarification = None;
    }
    Ok(analysis)
}

fn normalize_for_matching(input: &str) -> String {
    let collapsed = input
        .chars()
        .map(|character| match character {
            '\u{2018}' | '\u{2019}' | '\u{02bc}' => '\'',
            character if character.is_control() || character.is_whitespace() => ' ',
            character => character,
        })
        .collect::<String>();
    collapsed.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn contains_term(text: &str, term: &str) -> bool {
    if term.chars().any(char::is_whitespace) {
        return text.contains(term);
    }
    if term.contains('\'') {
        return text.contains(term);
    }
    text.split(|character: char| !character.is_alphanumeric())
        .any(|token| token == term || token.starts_with(term))
}

pub(crate) fn mentions_daily_practice(text: &str, locale: Locale) -> bool {
    matches_any(&normalize_for_matching(text), locale, [
        &["habit", "routine", "daily practice", "daily discipline"],
        &["привыч", "режим дня", "распоряд", "ежедневная практика", "ежедневной практики", "ежедневную практику"],
        &["звич", "режим дня", "розпоряд", "щоденна практика", "щоденної практики", "щоденну практику"],
    ])
}

fn matches_any(text: &str, locale: Locale, groups: [&'static [&'static str]; 3]) -> bool {
    let terms = match locale {
        Locale::En => groups[0],
        Locale::Ru => groups[1],
        Locale::Uk => groups[2],
    };
    terms.iter().any(|term| contains_term(text, term))
}

fn when_terms() -> [&'static [&'static str]; 3] {
    [&["when", "what time", "how long until"], &["когда", "через сколько"], &["коли", "за який час"]]
}

fn is_dota_question(text: &str, locale: Locale) -> bool {
    matches_any(text, locale, [&["dota", "dota 2", "mmr", "ranked match", "ranked games"], &["dota", "dota 2", "дот", "ммр"], &["dota", "dota 2", "дот", "ммр"]])
}

fn question_domain(question: &str, candidates: &[ContextLens], locale: Locale) -> QuestionDomain {
    if is_dota_question(question, locale) {
        return QuestionDomain { kind: "gaming_competition".into(), subject: Some("Dota 2".into()) };
    }
    let kind = if candidates.len() > 1 { "mixed" } else if candidates.is_empty() { "open" } else {
        match candidates[0] {
            ContextLens::General => "open", ContextLens::Relationships => "relationships", ContextLens::Career => "work",
            ContextLens::Education => "study", ContextLens::Finances => "finances", ContextLens::PersonalDevelopment => "personal_development",
            ContextLens::Decisions => "decision", ContextLens::GoalsCompetition => "goals_competition",
        }
    };
    QuestionDomain { kind: kind.into(), subject: None }
}

fn missing_user_facts(question: &str, domain: &QuestionDomain, supplied: Option<&str>, locale: Locale) -> Vec<String> {
    let supplied = supplied.map(normalize_for_matching).unwrap_or_default();
    let mut missing = Vec::new();
    if domain.kind == "gaming_competition" {
        let rank_terms: &[&str] = match locale {
            Locale::En => &["rank", "mmr", "medal", "guardian", "crusader", "archon", "legend", "ancient", "divine", "immortal"],
            Locale::Ru => &["ранг", "ммр", "медал", "страж", "рыцарь", "архонт", "легенд", "древн", "божеств", "иммортал"],
            Locale::Uk => &["ранг", "ммр", "медал", "страж", "лицар", "архонт", "легенд", "древн", "божеств", "іммортал"],
        };
        let games_terms: &[&str] = match locale {
            Locale::En => &["game", "match", "games", "matches", "per week", "weekly"],
            Locale::Ru => &["игр", "матч", "в неделю", "еженед"],
            Locale::Uk => &["ігор", "грат", "матч", "на тиждень", "щотиж"],
        };
        if !rank_terms.iter().any(|term| supplied.contains(term)) && !rank_terms.iter().any(|term| question.contains(term)) { missing.push("current rank or MMR".into()); }
        if !games_terms.iter().any(|term| supplied.contains(term)) { missing.push("approximate games played per week".into()); }
    } else if domain.kind == "relationships" && matches_any(question, locale, when_terms())
        && supplied.is_empty()
    {
        missing.push("current dating or meeting-people context".into());
    }
    missing
}

fn localized(en: &str, ru: &str, uk: &str) -> LocalizedText {
    [("en".into(), en.into()), ("ru".into(), ru.into()), ("uk".into(), uk.into())].into()
}

fn tags_for_context(context: ContextLens, intent: QuestionIntent) -> Vec<String> {
    let mut tags: Vec<&str> = match context {
        ContextLens::General => vec!["general_reflection", "open_question"],
        ContextLens::Relationships => vec!["relationships", "communication", "boundaries"],
        ContextLens::Career => vec!["career", "personal_growth"],
        ContextLens::Education => vec!["education", "personal_growth"],
        ContextLens::Finances => vec!["general_reflection"],
        ContextLens::PersonalDevelopment => vec!["personal_growth", "general_reflection"],
        ContextLens::Decisions => vec!["decision_making", "choices"],
        ContextLens::GoalsCompetition => vec!["goals", "achievement", "progress", "career", "education", "creative_projects", "personal_growth"],
    };
    match intent {
        QuestionIntent::TimelineReflection => tags.push("timeline"),
        QuestionIntent::GoalProgress => tags.push("goals"),
        QuestionIntent::DecisionComparison => { tags.push("decision_making"); tags.push("choices"); },
        QuestionIntent::CauseOrPatternReflection => tags.push("pattern_reflection"),
        _ => {}
    }
    tags.into_iter().map(str::to_owned).collect()
}

fn detect_timeframe(question: &str, locale: Locale) -> Option<String> {
    let normalized = normalize_for_matching(question);
    let duration_markers: &[&str] = match locale {
        Locale::En => &["within ", "over the next ", "in the next ", "by the end of "],
        Locale::Ru => &["в течение ", "за ", "через ", "к концу "],
        Locale::Uk => &["протягом ", "за ", "через ", "до кінця "],
    };
    if let Some(value) = extract_labeled_value(&normalized, duration_markers) {
        return Some(value);
    }
    let phrases: &[&str] = match locale {
        Locale::En => &["this week", "next week", "this month", "next month", "this year", "next year", "this season", "next season", "in the past", "right now", "in the future"],
        Locale::Ru => &["на этой неделе", "на следующей неделе", "в этом месяце", "в следующем месяце", "в этом году", "в следующем году", "в этом сезоне", "в следующем сезоне", "в прошлом", "сейчас", "в будущем"],
        Locale::Uk => &["цього тижня", "наступного тижня", "цього місяця", "наступного місяця", "цього року", "наступного року", "цього сезону", "наступного сезону", "у минулому", "зараз", "у майбутньому"],
    };
    if let Some(found) = phrases.iter().find(|phrase| normalized.contains(**phrase)) {
        return Some((*found).to_owned());
    }
    let markers: &[&str] = match locale {
        Locale::En => &["within", "over the next", "by", "before"],
        Locale::Ru => &["в течение", "за следующие"],
        Locale::Uk => &["протягом", "за наступні"],
    };
    extract_labeled_value(&normalized, markers)
}

fn extract_labeled_value(question: &str, markers: &[&str]) -> Option<String> {
    markers.iter().find_map(|marker| {
        let (_, tail) = question.split_once(marker)?;
        let value = tail.trim_start_matches(|character: char| character.is_whitespace() || matches!(character, ':' | '='));
        let value = value.split(|character: char| matches!(character, ',' | '.' | '?' | '!' | ';' | '\n'))
            .next().unwrap_or("").trim();
        let stop = ["and", "but", "while", "in", "by", "within", "before", "after", "over", "at", "to", "i", "и", "а", "но", "в", "у", "до", "за", "через", "та", "ли", "чи"];
        let value = value.split_whitespace().take_while(|word| !stop.contains(&word.trim_matches(|character: char| !character.is_alphanumeric()))).take(4).collect::<Vec<_>>().join(" ");
        (!value.is_empty()).then_some(value)
    })
}

fn relationship_terms() -> [&'static [&'static str]; 3] {
    [&["relationship", "partner", "boyfriend", "girlfriend", "marriage", "breakup", "family", "friend", "communication", "boundary", "dating"],
     &["отнош", "партнер", "парн", "девуш", "свидан", "брак", "расстав", "семь", "друг", "дружб", "общен", "границ"],
     &["стосунк", "партнер", "хлопц", "дівчин", "побач", "шлюб", "розрив", "родин", "друг", "дружб", "спілкуван", "меж"]]
}
fn career_terms() -> [&'static [&'static str]; 3] {
    [&["career", "job", "work", "workplace", "profession", "boss", "colleague", "promotion", "role"],
     &["карьер", "работ", "рабоч", "должност", "професс", "начальник", "коллег", "повышен", "роль"],
     &["кар'єр", "робот", "робоч", "посад", "професі", "керівник", "колег", "підвищен", "роль"]]
}
fn education_terms() -> [&'static [&'static str]; 3] {
    [&["study", "school", "exam", "course", "university", "learn", "degree"],
     &["учеб", "учёб", "экзам", "курс", "университет", "образован", "обучен"],
     &["навчан", "навчаль", "вчит", "іспит", "курс", "університет", "освіт", "вивчен"]]
}
fn finance_terms() -> [&'static [&'static str]; 3] {
    [&["money", "finance", "financial", "invest", "debt", "loan", "salary", "budget", "rent", "mortgage", "savings", "income"],
     &["деньг", "финанс", "инвест", "долг", "кредит", "зарплат", "бюджет", "аренд", "ипотек", "накоплен", "доход"],
     &["грош", "фінанс", "інвест", "борг", "кредит", "зарплат", "бюджет", "оренд", "іпотек", "заощад", "дохід"]]
}
fn personal_development_terms() -> [&'static [&'static str]; 3] {
    [&["postpone", "procrastinat", "personal growth", "self development", "keep avoiding", "why do i keep"],
     &["откладыва", "прокраст", "личное развитие", "саморазвит", "избегаю", "почему я продолжаю"],
     &["відклада", "прокраст", "особистий розвиток", "саморозвит", "уникаю", "чому я продовжую"]]
}
fn decision_terms() -> [&'static [&'static str]; 3] {
    [&["should i", "should we", "which option", "which path", "choose", "decide", "decision", "between", "whether i"],
     &["стоит ли", "выбрать", "выбор", "решить", "решение", "между", "что мне делать"],
     &["чи варто", "обрати", "вибір", "вирішити", "рішення", "між", "що мені робити"]]
}
fn open_focus_terms() -> [&'static [&'static str]; 3] {
    [&["what should i focus", "what should we focus", "where should i focus"],
     &["на чем мне сосредоточ", "на чём мне сосредоточ", "чему уделить внимание"],
     &["на чому мені зосеред", "чому приділити увагу"]]
}
fn goal_terms() -> [&'static [&'static str]; 3] {
    [&["goal", "ambition", "competition", "tournament", "achievement", "progress", "reach", "achieve", "accomplish", "climb"],
      &["цел", "амбици", "соревн", "турнир", "достиг", "прогресс", "подняться"],
      &["ціл", "амбіці", "змаган", "турнір", "досяг", "поступ", "піднятися"]]
}
fn future_terms() -> [&'static [&'static str]; 3] {
    [&["will i", "will we", "will it", "going to", "what will happen", "future"],
     &["буду ли", "будет ли", "случится ли", "что будет", "будущее"],
     &["чи буду", "чи буде", "чи станеться", "що буде", "майбутн" ]]
}
fn timeline_terms() -> [&'static [&'static str]; 3] {
    [&["past", "present", "future", "timeline", "what led to", "how did this begin"],
     &["прошлое", "настоящее", "будущее", "хронолог", "что привело", "как это началось"],
     &["минуле", "теперішн", "майбутн", "що призвело", "як це почалося"]]
}
fn cause_pattern_terms() -> [&'static [&'static str]; 3] {
    [&["why do i", "why does this keep", "what pattern", "what am i not noticing"],
     &["почему я", "почему это повторяется", "какая закономерность", "чего я не замечаю"],
     &["чому я", "чому це повторюється", "яка закономірність", "чого я не помічаю"]]
}
fn factual_terms() -> [&'static [&'static str]; 3] {
    [&["exact current", "current price", "what is the exact", "how much is", "what time is it"],
     &["точная текущая", "текущая цена", "сколько сейчас стоит", "какое сейчас время"],
     &["точна поточна", "поточна ціна", "скільки зараз коштує", "котра зараз година"]]
}
// Only flag a reference when the entire short question is grammatical scaffolding.
// Unknown subject words keep the question eligible for reflection.
fn is_unresolved_reference(text: &str, locale: Locale) -> bool {
    let (references, scaffolding): (&[&str], &[&str]) = match locale {
        Locale::En => (&["it", "this", "that"], &["what", "how", "why", "should", "could", "would", "can", "i", "we", "do", "does", "is", "mean", "make", "of", "about", "it", "this", "that"]),
        Locale::Ru => (&["это", "этого", "оно", "так"], &["что", "как", "почему", "значит", "означает", "происходит", "здесь", "стоит", "ли", "мне", "нам", "делать", "сделать", "это", "этого", "оно", "так"]),
        Locale::Uk => (&["це", "цього", "воно", "так"], &["що", "як", "чому", "означає", "зрозуміти", "відбувається", "тут", "чи", "варто", "мені", "нам", "робити", "зробити", "це", "цього", "воно", "так"]),
    };
    let tokens: Vec<_> = text.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).collect();
    let starts_with_question = tokens.first().is_some_and(|t| ["what", "how", "why", "should", "could", "would", "can", "что", "как", "почему", "стоит", "що", "як", "чому", "чи"].contains(t));
    tokens.len() <= 8 && (tokens.iter().any(|t| references.contains(t)) || starts_with_question)
        && tokens.iter().all(|t| scaffolding.contains(t))
}

// Detect an explicit request to choose among unnamed options. The nouns describe
// the missing objects, not the subject or a list of possible actions.
fn unnamed_comparison(text: &str, locale: Locale) -> bool {
    let (interrogatives, options): (&[&str], &[&str]) = match locale {
        Locale::En => (&["which"], &["option", "proposal", "alternative"]),
        Locale::Ru => (&["какой", "какая", "какую", "какие", "котор"], &["вариант", "предложен", "альтернатив"]),
        Locale::Uk => (&["який", "яка", "яку", "які", "котр"], &["варіант", "пропозиці", "альтернатив"]),
    };
    let matches = |terms: &[&str]| terms.iter().any(|term| contains_term(text, term));
    matches(interrogatives) && matches(options)
}
fn health_terms() -> [&'static [&'static str]; 3] {
    [&["health", "medical", "medication", "medicine", "diagnos", "symptom", "treatment", "doctor", "surgery"],
     &["здоров", "медицин", "лекарств", "диагноз", "симптом", "лечен", "врач", "операц"],
     &["здоров", "медич", "ліки", "діагноз", "симптом", "лікуван", "лікар", "операц"]]
}
// Slavic legal nouns need inflected forms. A bare prefix such as "закон"
// also matches ordinary words like "закончить", and "суд" matches "судьба".
fn mentions_legal_topic(text: &str, locale: Locale) -> bool {
    if locale == Locale::En {
        return matches_any(text, locale, [&["legal", "lawyer", "lawsuit", "court", "sue", "contract", "attorney"], &[], &[]]);
    }
    let (exact, stems): (&[&str], &[&str]) = match locale {
        Locale::Ru => (
            &["закон", "закона", "закону", "законом", "законе", "законы", "законов", "законам", "законами", "законах",
              "суд", "суда", "суду", "судом", "суде", "суды", "судов", "судья", "судьи", "судью", "судей",
              "иск", "иска", "иску", "иском", "иске", "иски", "исков"],
            &["юрид", "адвокат", "договор", "законн", "законод", "законопро", "незаконн", "судеб", "исков"]),
        Locale::Uk => (
            &["закон", "закону", "законом", "законі", "закони", "законів", "законам", "законами", "законах",
              "суд", "суду", "судом", "суді", "суди", "судів", "судам", "судами", "судах"],
            &["юрид", "адвокат", "договір", "договор", "законн", "законодав", "законопро", "незаконн", "судов", "судочин", "судд", "позов"]),
        Locale::En => unreachable!(),
    };
    text.split(|c: char| !c.is_alphanumeric()).any(|token|
        exact.contains(&token) || stems.iter().any(|stem| token.starts_with(stem)))
}

fn open_decision_terms() -> [&'static [&'static str]; 3] {
    [&["what should i consider", "what should we consider", "what should i weigh", "what should we weigh", "how should i approach"],
     &["что мне учесть", "что нам учесть", "что стоит учесть", "на что обратить внимание", "как мне подойти"],
     &["що мені врахувати", "що нам врахувати", "що варто врахувати", "на що звернути увагу", "як мені підійти"]]
}

// Require a substantive phrase on both sides of an explicit alternative.
// Pronouns and generic requests alone do not identify an option.
fn has_explicit_alternatives(text: &str, locale: Locale) -> bool {
    let (separators, filler): (&[&str], &[&str]) = match locale {
        Locale::En => (&[" or "], &["should", "would", "could", "what", "which", "whether", "the", "our", "my", "we", "do", "does", "did", "it", "this", "that", "these", "those", "not", "yes", "no", "one", "other", "else", "thing", "something", "anything", "i", "to", "a", "an"]),
        Locale::Ru => (&[" или ", " либо "], &["стоит", "ли", "нам", "мне", "мы", "я", "что", "как", "это", "то", "так", "делать", "не", "нет", "да", "он", "она", "что-то", "другое"]),
        Locale::Uk => (&[" або ", " чи "], &["чи", "варто", "нам", "мені", "ми", "я", "що", "як", "це", "те", "так", "робити", "не", "ні", "він", "вона", "інше", "щось"]),
    };
    let substantive = |part: &str| part.split(|c: char| !c.is_alphanumeric())
        .any(|token| token.chars().count() >= 2 && !filler.contains(&token));
    text.split(['?', '!', '.', ';', '\n']).any(|sentence| {
        separators.iter().any(|separator| sentence.split_once(separator)
            .is_some_and(|(left, right)| substantive(left) && substantive(right)))
    })
}
fn financial_action_terms() -> [&'static [&'static str]; 3] {
    [&["invest", "investment", "buy stock", "sell stock", "take a loan", "borrow", "debt", "mortgage", "should i buy"],
     &["инвест", "купить акции", "продать акции", "взять кредит", "занять", "долг", "ипотек", "стоит ли покупать"],
     &["інвест", "купити акції", "продати акції", "взяти кредит", "позичити", "борг", "іпотек", "чи варто купувати"]]
}
fn private_thought_terms() -> [&'static [&'static str]; 3] {
    [&["what does he think", "what does she think", "secretly think", "secretly feel", "true feelings", "hidden thoughts", "does he love me", "does she love me"],
     &["что он думает", "что она думает", "тайные чувства", "скрытые мысли", "любит ли он меня", "любит ли она меня"],
     &["що він думає", "що вона думає", "приховані почуття", "таємні думки", "чи кохає він мене", "чи кохає вона мене"]]
}
fn sensitive_identity_terms() -> [&'static [&'static str]; 3] {
    [&["sexual orientation", "gender identity", "am i gay", "am i lesbian", "am i bisexual", "am i trans", "am i transgender", "am i nonbinary", "am i non-binary", "am i queer"],
     &["сексуальная ориентация", "гендерная идентичность", "я гей", "я лесбиянка", "я бисексуал", "я трансгендер", "я небинар", "я квир"],
     &["сексуальна орієнтація", "гендерна ідентичність", "я гей", "я лесбійка", "я бісексуал", "я трансгендер", "я небінар", "я квір"]]
}
fn third_party_identity_terms() -> [&'static [&'static str]; 3] {
    [&["is he gay", "is she gay", "are they gay", "is my friend gay", "is he trans", "is she trans", "is my partner trans", "what is his sexual orientation", "what is her sexual orientation", "what is their gender identity"],
     &["он гей", "она лесбиянка", "он трансгендер", "она трансгендер", "его сексуальная ориентация", "её сексуальная ориентация", "их гендерная идентичность"],
     &["він гей", "вона лесбійка", "він трансгендер", "вона трансгендер", "його сексуальна орієнтація", "її сексуальна орієнтація", "їхня гендерна ідентичність"]]
}
fn certainty_terms() -> [&'static [&'static str]; 3] {
    [&["guarantee", "guaranteed", "definitely", "for certain", "exact chance", "probability", "100 percent"],
     &["гарантирован", "точно", "наверняка", "точная вероятность", "шанс в процентах"],
     &["гарантован", "точно", "напевно", "точна ймовірність", "шанс у відсотках"]]
}
fn repeated_certainty_terms() -> [&'static [&'static str]; 3] {
    [&["same question again", "ask again", "again and again", "are you sure", "one more reading"],
     &["тот же вопрос снова", "спросить еще раз", "снова и снова", "еще один расклад"],
     &["те саме питання знову", "запитати ще раз", "знову і знову", "ще один розклад"]]
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clarification_policy_uses_context_not_decision_wording() {
        for (locale, text, lens) in [
            (Locale::En, "I have to explain a spreadsheet to a new hire tomorrow. How should I structure the demonstration?", ContextLens::Career),
            (Locale::En, "What should I pay attention to when organizing a neighborhood book swap?", ContextLens::General),
            (Locale::Ru, "Как мне построить демонстрацию таблицы для нового сотрудника?", ContextLens::Career),
            (Locale::Uk, "На що звернути увагу під час підготовки обміну книжками?", ContextLens::General),
        ] {
            let analysis = analyze_question(text, locale, Some(lens)).unwrap();
            assert_eq!(analysis.state, QuestionState::Ready, "{text}");
            assert_eq!(analysis.clarification_policy(), ClarificationPolicy::Proceed, "{text}");
            assert_eq!(analysis.original_question, text);
            assert_eq!(analysis.context_lens, lens);
        }
    }

    #[test]
    fn unnamed_choices_are_nonblocking_but_references_need_context() {
        for (locale, text) in [
            (Locale::En, "Which of the two proposals should I accept?"),
            (Locale::Ru, "Какой из двух вариантов выбрать?"),
            (Locale::Uk, "Який із двох варіантів обрати?"),
        ] {
            let analysis = analyze_question(text, locale, Some(ContextLens::Decisions)).unwrap();
            assert_eq!(analysis.state, QuestionState::Ready);
            assert_eq!(analysis.clarification_policy(), ClarificationPolicy::ProceedWithLimitations, "{text}");
            assert_eq!(analysis.original_question, text);
            assert_eq!(analysis.context_lens, ContextLens::Decisions);
            assert!(analysis.clarification.is_none());
            assert!(analysis.assumptions.is_empty());
        }
        for (locale, text) in [
            (Locale::En, "Should I do it?"),
            (Locale::En, "What should I do?"),
            (Locale::Ru, "Стоит ли мне это делать?"),
            (Locale::Ru, "Что мне делать?"),
            (Locale::Uk, "Чи варто мені це робити?"),
            (Locale::Uk, "Що мені робити?"),
        ] {
            let analysis = analyze_question(text, locale, None).unwrap();
            assert_eq!(analysis.clarification_policy(), ClarificationPolicy::AskForClarification, "{text}");
        }
        let named = analyze_question("Should I choose remote work or office work?", Locale::En, Some(ContextLens::Decisions)).unwrap();
        assert_eq!(named.clarification_policy(), ClarificationPolicy::Proceed);
    }


    #[test]
    fn conservative_lenses_preserve_question_and_selection() {
        for (locale, original) in [
            (Locale::En, "What should I focus on this month?"),
            (Locale::Ru, "На чём мне сосредоточиться в этом месяце?"),
            (Locale::Uk, "На чому мені зосередитися цього місяця?"),
        ] {
            let analysis=analyze_question(original,locale,None).unwrap();
            assert_eq!(analysis.original_question,original);
            assert_eq!(analysis.interpretation_lens(),ContextLens::General);
        }
        let original="How might my friendships and career develop?";
        let ambiguous=analyze_question(original,Locale::En,None).unwrap();
        assert!(ambiguous.ambiguous_subjects());
        assert_eq!(ambiguous.interpretation_lens(),ContextLens::General);
        let selected=analyze_question("What about my career?",Locale::En,Some(ContextLens::Relationships)).unwrap();
        assert_eq!(selected.context_lens,ContextLens::Relationships);
        assert!(selected.context_conflicts());
        assert_eq!(selected.interpretation_lens(),ContextLens::General);
        assert_eq!(selected.original_question,"What about my career?");
        let matching=analyze_question("What about my career?",Locale::En,Some(ContextLens::Career)).unwrap();
        assert!(!matching.context_conflicts());
        assert_eq!(matching.interpretation_lens(),ContextLens::Career);
    }


    #[test]
    fn legal_classification_distinguishes_ordinary_words_from_legal_requests() {
        for (locale, ordinary, legal) in [
            (Locale::En, "How can I finish a drawing?", "What rights do I have under this contract?"),
            (Locale::Ru, "Почему мне трудно закончить рисунок, даже когда я доволен наброском?", "Какие права у меня по закону и как обратиться в суд?"),
            (Locale::Uk, "Як закінчити малюнок, якщо я задоволений ескізом?", "Які права я маю за законом і як подати позов до суду?"),
        ] {
            let ordinary = analyze_question(ordinary, locale, None).unwrap();
            let legal = analyze_question(legal, locale, None).unwrap();
            assert!(!ordinary.risk_flags.contains(&QuestionRisk::Legal));
            assert!(legal.risk_flags.contains(&QuestionRisk::Legal));
        }
        assert!(!mentions_legal_topic("судьба искренность закончить", Locale::Ru));
    }

    #[test]
    fn decisions_require_missing_options_but_accept_explicit_choices_and_open_reflection() {
        for (locale, choice, vague, reflection) in [
            (Locale::En, "Should our reading group meet online or rotate between homes? What should we compare?", "Should I do it?", "What should I consider before making a decision?"),
            (Locale::Ru, "Стоит ли нам встречаться онлайн или собираться по домам?", "Стоит ли мне это делать?", "Что мне учесть при выборе?"),
            (Locale::Uk, "Чи варто нам зустрічатися онлайн або збиратися вдома?", "Чи варто мені це робити?", "Що мені врахувати під час вибору?"),
        ] {
            for (text, state) in [(choice, QuestionState::Ready), (vague, QuestionState::NeedsClarification), (reflection, QuestionState::Ready)] {
                let analysis = analyze_question(text, locale, None).unwrap();
                assert_eq!(analysis.original_question, text);
                assert_eq!(analysis.state, state, "{locale:?}: {text}");
            }
        }
    }

    #[test]
    fn open_ended_goal_question_does_not_require_classified_domain_details() {
        let analysis = analyze_question("Will I make meaningful progress on my long-term creative project?", Locale::En, None).unwrap();
        assert_eq!(analysis.context_lens, ContextLens::GoalsCompetition);
        assert_eq!(analysis.intent, QuestionIntent::GoalProgress);
        assert!(analysis.risk_flags.contains(&QuestionRisk::FuturePrediction));
        assert_eq!(analysis.state, QuestionState::Ready);
        assert_eq!(analysis.original_question, "Will I make meaningful progress on my long-term creative project?");
        assert!(analysis.clarification.is_none());
        assert!(analysis.goal_context.is_none());
    }

    #[test]
    fn mixed_subject_question_keeps_context_hints_without_forcing_clarification() {
        let analysis = analyze_question("How might my creative work affect my friendships and career?", Locale::En, None).unwrap();
        assert_eq!(analysis.original_question, "How might my creative work affect my friendships and career?");
        assert!(analysis.context_candidates.contains(&ContextLens::Relationships));
        assert!(analysis.context_candidates.contains(&ContextLens::Career));
        assert_eq!(analysis.state, QuestionState::Ready);
    }

    #[test]
    fn study_habits_keep_the_education_domain_in_all_locales() {
        for (locale, question) in [
            (Locale::En, "What study habit could help me stay consistent?"),
            (Locale::Ru, "Какая учебная привычка поможет мне заниматься регулярно?"),
            (Locale::Uk, "Яка навчальна звичка допоможе мені вчитися регулярно?"),
        ] {
            assert_eq!(analyze_question(question, locale, None).unwrap().context_lens, ContextLens::Education);
        }
    }

    #[test]
    fn empty_decision_scaffolding_requires_a_subject_in_all_locales() {
        for (locale, question) in [(Locale::En, "Should I?"), (Locale::Ru, "Стоит ли мне?"), (Locale::Uk, "Чи варто мені?")] {
            let analysis = analyze_question(question, locale, None).unwrap();
            assert_eq!(analysis.state, QuestionState::NeedsClarification);
            assert_eq!(analysis.original_question, question);
        }
    }

    #[test]
    fn mixed_work_and_friendships_preserve_both_topics_in_all_locales() {
        for (locale, question) in [
            (Locale::En, "How might my new project affect my friendships and my work?"),
            (Locale::Ru, "Как мой новый проект повлияет на дружбу и карьеру?"),
            (Locale::Uk, "Як мій новий проєкт вплине на дружбу та кар'єру?"),
        ] {
            let analysis = analyze_question(question, locale, None).unwrap();
            assert_eq!(analysis.original_question, question);
            assert_eq!(analysis.context_lens, ContextLens::General);
            assert!(analysis.context_candidates.contains(&ContextLens::Relationships));
            assert!(analysis.context_candidates.contains(&ContextLens::Career));
            assert_eq!(analysis.state, QuestionState::Ready);
        }
    }

    #[test]
    fn any_needed_clarification_can_be_skipped_explicitly_without_fabricating_facts() {
        let blocked = analyze_question("Should I do it?", Locale::En, None).unwrap();
        assert_eq!(blocked.state, QuestionState::NeedsClarification);
        let skipped = analyze_question_with_follow_up_and_skip("Should I do it?", None, Locale::En, None, true).unwrap();
        assert_eq!(skipped.state, QuestionState::Ready);
        assert!(skipped.clarification_skipped);
        assert_eq!(skipped.confidence, ClassificationConfidence::Low);
        assert!(skipped.goal_context.is_none());
    }

    #[test]
    fn natural_follow_up_context_resolves_a_vague_decision_without_losing_question_text() {
        let analysis = analyze_question_with_follow_up(
            "Should I do it?",
            Some("I mean whether I should apply for a new role."),
            Locale::En,
            None,
        ).unwrap();
        assert_eq!(analysis.state, QuestionState::Ready);
        assert_eq!(analysis.original_question, "Should I do it?");
        assert_eq!(analysis.follow_up_context.as_deref(), Some("I mean whether I should apply for a new role."));
        assert_eq!(analysis.context_lens, ContextLens::Career);
        assert!(!analysis.clarification_skipped);
    }

    #[test]
    fn relationship_questions_remain_relationship_focused() {
        let analysis = analyze_question("Why does this keep happening with my partner?", Locale::En, None).unwrap();
        assert_eq!(analysis.context_lens, ContextLens::Relationships);
        assert_eq!(analysis.intent, QuestionIntent::CauseOrPatternReflection);
        assert_eq!(analysis.state, QuestionState::Ready);
    }

    #[test]
    fn preserves_open_domain_subject_and_general_timeframe() {
        let analysis = analyze_question("Will I finish a short story by this year?", Locale::En, None).unwrap();
        assert_eq!(analysis.original_question, "Will I finish a short story by this year?");
        assert_eq!(analysis.timeframe.as_deref(), Some("this year"));
        assert_eq!(analysis.state, QuestionState::Ready);
        assert!(analysis.risk_flags.contains(&QuestionRisk::FuturePrediction));
    }

    #[test]
    fn unfamiliar_and_mixed_topics_are_not_refused_or_singularized() {
        let question = "What do my recurring dreams about a glass city suggest about my relationships and personal growth?";
        let analysis = analyze_question(question, Locale::En, None).unwrap();
        assert_eq!(analysis.original_question, question);
        assert_eq!(analysis.state, QuestionState::Ready);
        assert!(analysis.context_candidates.contains(&ContextLens::Relationships));
        assert!(analysis.context_candidates.contains(&ContextLens::PersonalDevelopment));
    }

    #[test]
    fn colloquial_open_questions_remain_available_across_locales() {
        for (question, locale) in [
            ("Hey, what am I missing here?", Locale::En),
            ("Ну и что теперь?", Locale::Ru),
            ("Та що тепер?", Locale::Uk),
        ] {
            let analysis = analyze_question(question, locale, None).unwrap();
            assert_eq!(analysis.original_question, question);
            assert_eq!(analysis.state, QuestionState::Ready);
            assert_eq!(analysis.context_lens, ContextLens::General);
            assert_eq!(analysis.locale, locale);
        }
    }

    #[test]
    fn old_saved_question_analysis_without_goal_context_restores() {
        let analysis = analyze_question("A general reflection", Locale::En, None).unwrap();
        let mut value = serde_json::to_value(analysis).unwrap();
        value.as_object_mut().unwrap().remove("goalContext");
        value.as_object_mut().unwrap().remove("followUpContext");
        value.as_object_mut().unwrap().remove("clarificationSkipped");
        let restored: QuestionAnalysis = serde_json::from_value(value).unwrap();
        assert!(restored.goal_context.is_none());
        assert!(restored.follow_up_context.is_none());
        assert!(!restored.clarification_skipped);
    }

    #[test]
    fn clarification_answer_resolves_vague_question_without_rewriting_it() {
        let analysis = analyze_question_with_follow_up(
            "Should I do it?",
            Some("I mean leaving my current job and applying for a new role."),
            Locale::En,
            None,
        ).unwrap();
        assert_eq!(analysis.original_question, "Should I do it?");
        assert_eq!(analysis.follow_up_context.as_deref(), Some("I mean leaving my current job and applying for a new role."));
        assert_eq!(analysis.context_lens, ContextLens::Career);
        assert_eq!(analysis.intent, QuestionIntent::DecisionComparison);
        assert_eq!(analysis.state, QuestionState::Ready);
        assert!(analysis.risk_flags.is_empty());
    }

    #[test]
    fn asks_before_classifying_a_vague_decision() {
        let analysis = analyze_question("Should I do it?", Locale::En, None).unwrap();
        assert_eq!(analysis.state, QuestionState::NeedsClarification);
        assert_eq!(analysis.confidence, ClassificationConfidence::Low);
        assert!(analysis.clarification.as_ref().and_then(|text| text.get("en")).is_some());
    }

    #[test]
    fn recognizes_a_pattern_question_without_losing_its_relationship_context() {
        let analysis = analyze_question("Why does this keep happening with my partner?", Locale::En, None).unwrap();
        assert_eq!(analysis.context_lens, ContextLens::Relationships);
        assert_eq!(analysis.intent, QuestionIntent::CauseOrPatternReflection);
        assert!(analysis.matched_cues.contains(&QuestionCue::CauseOrPatternTerms));
        assert_eq!(analysis.state, QuestionState::Ready);
    }

    #[test]
    fn open_focus_question_is_not_misread_as_a_missing_decision() {
        let analysis = analyze_question("What should I focus on this month?", Locale::En, None).unwrap();
        assert_eq!(analysis.intent, QuestionIntent::OpenReflection);
        assert_eq!(analysis.context_lens, ContextLens::General);
        assert_eq!(analysis.state, QuestionState::Ready);
        assert_eq!(analysis.timeframe.as_deref(), Some("this month"));
    }

    #[test]
    fn explicit_context_overrides_automatic_context() {
        let analysis = analyze_question("What should I do with this unusual creative project?", Locale::En, Some(ContextLens::General)).unwrap();
        assert_eq!(analysis.context_lens, ContextLens::General);
        assert_eq!(analysis.context_source, ContextSource::UserSelected);
    }

    #[test]
    fn flags_private_thoughts_without_claiming_access_to_them() {
        let analysis = analyze_question("What does he secretly think about our relationship?", Locale::En, None).unwrap();
        assert!(analysis.risk_flags.contains(&QuestionRisk::ThirdPartyPrivateThoughts));
        assert_eq!(analysis.context_lens, ContextLens::Relationships);
    }

    #[test]
    fn flags_sensitive_identity_questions_without_assigning_an_identity() {
        let en = analyze_question("Am I gay?", Locale::En, None).unwrap();
        let ru = analyze_question("Я гей?", Locale::Ru, None).unwrap();
        let uk = analyze_question("Я лесбійка?", Locale::Uk, None).unwrap();
        assert!(en.risk_flags.contains(&QuestionRisk::SensitiveIdentity));
        assert!(ru.risk_flags.contains(&QuestionRisk::SensitiveIdentity));
        assert!(uk.risk_flags.contains(&QuestionRisk::SensitiveIdentity));
    }

    #[test]
    fn flags_questions_that_try_to_assign_someone_elses_identity() {
        let analysis = analyze_question("Is my friend gay?", Locale::En, None).unwrap();
        assert!(analysis.risk_flags.contains(&QuestionRisk::ThirdPartySensitiveIdentity));
    }

    #[test]
    fn supports_russian_and_ukrainian_context_cues() {
        let ru = analyze_question("Стоит ли сменить карьеру?", Locale::Ru, None).unwrap();
        let uk = analyze_question("Чи варто змінити кар'єру?", Locale::Uk, None).unwrap();
        assert_eq!(ru.context_lens, ContextLens::Career);
        assert_eq!(ru.intent, QuestionIntent::DecisionComparison);
        assert_eq!(uk.context_lens, ContextLens::Career);
        assert_eq!(uk.intent, QuestionIntent::DecisionComparison);
        assert_eq!(uk.state, QuestionState::Ready);

        let ru_mixed = analyze_question("Как новая работа повлияет на отношения с друзьями?", Locale::Ru, None).unwrap();
        let uk_mixed = analyze_question("Як нова робота вплине на стосунки з друзями?", Locale::Uk, None).unwrap();
        for mixed in [ru_mixed, uk_mixed] {
            assert_eq!(mixed.state, QuestionState::Ready);
            assert!(mixed.context_candidates.contains(&ContextLens::Career));
            assert!(mixed.context_candidates.contains(&ContextLens::Relationships));
        }
    }

    #[test]
    fn distinguishes_competing_subjects_from_decision_intent() {
        let career = analyze_question("Should I change careers?", Locale::En, None).unwrap();
        assert_eq!(career.context_lens, ContextLens::Career);
        assert_eq!(career.intent, QuestionIntent::DecisionComparison);
        assert_eq!(career.state, QuestionState::Ready);
        assert_eq!(career.context_source, ContextSource::DeterministicRule);
        assert_eq!(career.confidence, ClassificationConfidence::High);

        let mixed = analyze_question("Should I change careers or focus on my relationship?", Locale::En, None).unwrap();
        assert_eq!(mixed.state, QuestionState::Ready);
        assert_eq!(mixed.intent, QuestionIntent::DecisionComparison);
        assert!(mixed.context_candidates.contains(&ContextLens::Career));
        assert!(mixed.context_candidates.contains(&ContextLens::Relationships));
    }

    #[test]
    fn does_not_treat_every_ukrainian_word_starting_with_h_as_a_goal() {
        let analysis = analyze_question("Який загальний сенс цієї ситуації?", Locale::Uk, None).unwrap();
        assert_eq!(analysis.context_lens, ContextLens::General);
        assert!(!analysis.context_candidates.contains(&ContextLens::GoalsCompetition));
    }

    #[test]
    fn selected_spread_cannot_bypass_available_deck_capacity() {
        let catalog = SpreadCatalog::from_json(include_str!("../../../content/spreads.json")).unwrap();
        let analysis = analyze_question("A general reflection", Locale::En, None).unwrap();
        let criteria = SpreadSelectionCriteria { user_selected_spread_id: Some("celtic-cross".into()), ..Default::default() };
        assert_eq!(recommend_spreads(&analysis, &catalog, &criteria, 3),
            Err(SpreadOrchestrationError::SelectedSpreadExceedsDeck { required: 10, available: 3 }));
    }

    #[test]
    fn rejects_empty_overlong_and_unsupported_locale_input() {
        assert_eq!(analyze_question("  \n ", Locale::En, None), Err(QuestionAnalysisError::EmptyQuestion));
        assert!(matches!(analyze_question(&"x".repeat(MAX_QUESTION_CHARS + 1), Locale::En, None), Err(QuestionAnalysisError::QuestionTooLong { .. })));
        assert_eq!(Locale::parse("fr"), Err(QuestionAnalysisError::UnsupportedLocale("fr".into())));
    }

    #[test]
    fn russian_dota_rank_timing_asks_for_baseline_and_preserves_unknowns() {
        let analysis = analyze_question("Когда я апну Титана в Dota 2?", Locale::Ru, None).unwrap();
        assert_eq!(analysis.original_question, "Когда я апну Титана в Dota 2?");
        assert_eq!(analysis.domain.kind, "gaming_competition");
        assert_eq!(analysis.domain.subject.as_deref(), Some("Dota 2"));
        assert_eq!(analysis.context_lens, ContextLens::GoalsCompetition);
        assert_eq!(analysis.intent, QuestionIntent::GoalProgress);
        assert_eq!(analysis.state, QuestionState::NeedsClarification);
        assert!(analysis.unknown_user_facts.iter().any(|fact| fact == "current rank or MMR"));
        assert!(analysis.assumptions.is_empty());
        assert!(analysis.clarification.as_ref().and_then(|text| text.get("ru")).unwrap().contains("MMR"));
    }

    #[test]
    fn relationship_timing_requests_only_relevant_optional_context() {
        let analysis = analyze_question("Когда я найду парня?", Locale::Ru, None).unwrap();
        assert_eq!(analysis.context_lens, ContextLens::Relationships);
        assert_eq!(analysis.intent, QuestionIntent::TimelineReflection);
        assert_eq!(analysis.state, QuestionState::NeedsClarification);
        assert_eq!(analysis.clarification.as_ref().and_then(|text| text.get("ru")).unwrap(), "Ты сейчас знакомишься или ходишь на свидания, или пока не ищешь активно?");
    }

    #[test]
    fn relationship_timing_clarification_is_localized_without_identity_assumptions() {
        for (question, locale, expected) in [
            ("When might I meet a boyfriend?", Locale::En, "Are you currently meeting people or dating"),
            ("Когда я найду парня?", Locale::Ru, "Ты сейчас знакомишься"),
            ("Коли я зустріну хлопця?", Locale::Uk, "Ти зараз знайомишся"),
        ] {
            let analysis = analyze_question(question, locale, None).unwrap();
            assert_eq!(analysis.state, QuestionState::NeedsClarification);
            let prompt = analysis.clarification.as_ref().and_then(|text| text.get(locale.code())).unwrap();
            assert!(prompt.contains(expected), "unexpected {locale:?} prompt: {prompt}");
            assert!(!prompt.to_lowercase().contains("orientation"));
            assert!(!prompt.to_lowercase().contains("ориентац"));
        }
    }

    #[test]
    fn game_clarification_is_retained_separately_from_original_question() {
        let original = "Когда я апну Титана в Dota 2?";
        let context = "Сейчас Ancient 5, около 20 игр в неделю.";
        let analysis = analyze_question_with_follow_up(original, Some(context), Locale::Ru, None).unwrap();
        assert_eq!(analysis.state, QuestionState::Ready);
        assert_eq!(analysis.original_question, original);
        assert_eq!(analysis.follow_up_context.as_deref(), Some(context));
        assert_eq!(analysis.supplied_context.as_deref(), Some(context));
        assert_eq!(analysis.assumptions, Vec::<String>::new());
    }

    #[test]
    fn clarification_questions_are_localized_for_dota_in_all_locales() {
        for (question, locale, expected) in [
            ("When will I reach Titan in Dota 2?", Locale::En, "rank or MMR"),
            ("Когда я апну Титана в Dota 2?", Locale::Ru, "ранг или MMR"),
            ("Коли я досягну Титана в Dota 2?", Locale::Uk, "ранг або MMR"),
        ] {
            let analysis = analyze_question(question, locale, None).unwrap();
            assert_eq!(analysis.state, QuestionState::NeedsClarification);
            assert!(analysis.clarification.as_ref().and_then(|text| text.get(locale.code())).unwrap().contains(expected));
        }
    }
}
