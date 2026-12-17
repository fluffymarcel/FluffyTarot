use crate::domain::{
    analyze_question_with_follow_up_and_skip as classify_question,
    drawing::{DrawError, DrawService, OrientationPolicy},
    interpretation::{interpret_reading, InterpretationError, InterpretationOutcome, ReadingInterpretation},
    knowledge::KnowledgeCatalog,
    recommend_spreads as rank_spreads,
    spreads::{SpreadCatalog, SpreadCatalogError},
    CardCatalog, ContextLens, DeckDefinition, Locale, QuestionAnalysis, QuestionAnalysisError,
    QuestionState, ReadingSnapshot, VisualDeckIdentity, SpreadDifficulty, SpreadRecommendation,
};
use serde::Serialize;
use serde_json::Value;
use super::reading_history::{HistoryEntry, HistoryError, ReadingHistoryRepository, Reservation, StoredReading, UnknownReservation};
use super::{ai_contract::{validate_and_resolve_response, AiInterpretationResponseV2, ResolvedAiInterpretation, AI_RESPONSE_SCHEMA_V2, AI_SYSTEM_PROMPT_V2}, local_ai::LocalAiManager};
use std::{
    collections::{BTreeMap, HashSet, VecDeque},
    path::PathBuf,
    sync::{atomic::{AtomicU64, Ordering}, Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

const FOUNDATION_DECK_JSON: &str = include_str!("../../../content/examples/foundation.json");
const SPREAD_CATALOG_JSON: &str = include_str!("../../../content/spreads.json");
const KNOWLEDGE_JSON: &str = include_str!("../../../content/knowledge/rider_waite_smith.json");
const SOURCE_CATALOG_JSON: &str = include_str!("../../../content/sources/tarot-reference-sources.json");
const DEFAULT_REVERSED_PERCENT: u8 = 50;
const MAX_IN_MEMORY_READINGS: usize = 24;
const HEARTSPUN_VISUAL_DECK_ID: &str = "heartspun_tarot";
const HEARTSPUN_VISUAL_DECK_VERSION: u32 = 1;
const CYBERPUNK_VISUAL_DECK_ID: &str = "heartspun_cyberpunk";
const CYBERPUNK_VISUAL_DECK_VERSION: u32 = 1;
const CYBERPUNK_GAME_VISUAL_DECK_ID: &str = "cyberpunk_2077_game";
const RWS_VISUAL_DECK_ID: &str = "rider_waite_smith";
const RWS_VISUAL_DECK_VERSION: u32 = 1;
static NEXT_READING_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpreadRecommendations {
    pub analysis: QuestionAnalysis,
    pub recommendations: Vec<SpreadRecommendation>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingSessionView {
    pub request_id: String,
    pub analysis: QuestionAnalysis,
    pub snapshot: ReadingSnapshot,
    pub spread: crate::domain::SpreadDefinition,
    pub persistence_status: String,
    pub save_error: Option<IpcError>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub code: String,
    pub messages: BTreeMap<String, String>,
}

impl IpcError {
    fn localized(code: &str, en: &str, ru: &str, uk: &str) -> Self {
        Self { code: code.into(), messages: [("en".into(), en.into()), ("ru".into(), ru.into()), ("uk".into(), uk.into())].into() }
    }

    fn for_locale(code: &str, locale: Locale, en: &str, ru: &str, uk: &str) -> Self {
        let _ = locale;
        Self::localized(code, en, ru, uk)
    }
}

#[derive(Clone)]
struct CachedReading {
    request_id: String,
    analysis: QuestionAnalysis,
    snapshot: ReadingSnapshot,
    spread: crate::domain::SpreadDefinition,
    persisted: bool,
    reservation_owner: String,
}

pub struct ReadingFlowService {
    cards: CardCatalog,
    deck: DeckDefinition,
    spreads: SpreadCatalog,
    knowledge: KnowledgeCatalog,
    source_ids: HashSet<String>,
    readings: Mutex<VecDeque<CachedReading>>,
    history: Option<ReadingHistoryRepository>,
    history_startup_error: Option<IpcError>,
}

impl ReadingFlowService {
    pub fn load(database_path: PathBuf) -> Result<Self, String> {
        let started = std::time::Instant::now();
        let cards = CardCatalog::standard();
        let foundation: Value = serde_json::from_str(FOUNDATION_DECK_JSON).map_err(|error| format!("foundation content JSON: {error}"))?;
        let mut deck: DeckDefinition = serde_json::from_value(foundation.get("deck").cloned().ok_or("foundation deck is missing")?)
            .map_err(|error| format!("foundation deck definition: {error}"))?;
        // The foundation fixture uses a typographic dash in its display label. The
        // domain adapter stores the canonical supported tradition identifier.
        deck.tradition = "Rider-Waite-Smith".into();
        deck.validate(&cards).map_err(|error| format!("foundation deck validation: {error}"))?;

        let spreads = SpreadCatalog::from_json(SPREAD_CATALOG_JSON).map_err(|error: SpreadCatalogError| error.to_string())?;
        let sources: Value = serde_json::from_str(SOURCE_CATALOG_JSON).map_err(|error| format!("source catalog JSON: {error}"))?;
        let source_ids = sources.get("sources").and_then(Value::as_array).ok_or("source catalog has no sources array")?
            .iter().filter_map(|source| source.get("id").and_then(Value::as_str).map(str::to_owned)).collect::<HashSet<_>>();
        let knowledge = KnowledgeCatalog::from_json(KNOWLEDGE_JSON, &cards, &source_ids).map_err(|error| error.to_string())?;
        crate::startup_checkpoint("classic-catalogs", started);
        let started = std::time::Instant::now();
        let (history, history_startup_error) = match ReadingHistoryRepository::open(&database_path) {
            Ok(repository) => (Some(repository), None),
            Err(error) => {
                let unsupported = matches!(error, HistoryError::UnsupportedSchema(_));
                let startup_error = if unsupported {
                    IpcError::localized(
                        "unsupported_history_schema",
                        "Reading history was created by a newer app version. It was left untouched; history and saving are disabled.",
                        "История создана более новой версией приложения. База не изменена; история и сохранение отключены.",
                        "Історію створено новішою версією застосунку. Базу не змінено; історію та збереження вимкнено.",
                    )
                } else {
                    IpcError::localized(
                        "history_unavailable",
                        "Local reading history is unavailable. History and saving are disabled.",
                        "Локальная история недоступна. История и сохранение отключены.",
                        "Локальна історія недоступна. Історію та збереження вимкнено.",
                    )
                };
                (None, Some(startup_error))
            }
        };
        crate::startup_checkpoint("sqlite", started);
        Ok(Self { cards, deck, spreads, knowledge, source_ids, readings: Mutex::new(VecDeque::new()), history, history_startup_error })
    }

    fn history(&self,locale:Locale)->Result<&ReadingHistoryRepository,IpcError>{self.history.as_ref().ok_or_else(||self.history_startup_error.clone().unwrap_or_else(||storage_error("history_unavailable",locale)))}

    fn cache(&self) -> Result<std::sync::MutexGuard<'_, VecDeque<CachedReading>>, IpcError> {
        self.readings.lock().map_err(|_| IpcError::localized("session_unavailable",
            "The in-memory reading session is unavailable. Start a new reading.",
            "Сеанс чтения в памяти недоступен. Начните новый расклад.",
            "Сеанс читання в пам'яті недоступний. Почніть новий розклад."))
    }
}

fn parse_locale(value: &str) -> Result<Locale, IpcError> {
    Locale::parse(value).map_err(|error| {
        let messages = error.localized_message();
        IpcError { code: "unsupported_locale".into(), messages }
    })
}

fn analysis_for(question: String, follow_up_context: Option<String>, locale: Locale, context: Option<ContextLens>, skip_clarification: bool) -> Result<QuestionAnalysis, IpcError> {
    classify_question(&question, follow_up_context.as_deref(), locale, context, skip_clarification).map_err(|error: QuestionAnalysisError| {
        IpcError { code: "invalid_question".into(), messages: error.localized_message() }
    })
}

fn unknown_spread_error(locale: Locale) -> IpcError {
    IpcError::for_locale("unknown_spread", locale,
        "That spread is no longer available. Choose one of the listed spreads.",
        "Этот расклад больше недоступен. Выберите расклад из списка.",
        "Цей розклад більше недоступний. Виберіть розклад зі списку.")
}

#[tauri::command]
pub fn analyze_question(question: String, follow_up_context: Option<String>, locale: String, selected_context: Option<ContextLens>, skip_clarification: Option<bool>) -> Result<QuestionAnalysis, IpcError> {
    analysis_for(question, follow_up_context, parse_locale(&locale)?, selected_context, skip_clarification.unwrap_or(false))
}

#[tauri::command]
pub fn get_spread_catalog(state: tauri::State<'_, Arc<ReadingFlowService>>) -> Result<SpreadCatalog, IpcError> {
    Ok(state.spreads.clone())
}

#[tauri::command]
pub fn get_card_catalog(state: tauri::State<'_, Arc<ReadingFlowService>>) -> Result<CardCatalog, IpcError> {
    Ok(state.cards.clone())
}

#[tauri::command]
pub fn recommend_spreads(
    state: tauri::State<'_, Arc<ReadingFlowService>>,
    question: String,
    follow_up_context: Option<String>,
    locale: String,
    selected_context: Option<ContextLens>,
    maximum_card_count: Option<usize>,
    available_minutes: Option<u8>,
    preferred_difficulty: Option<SpreadDifficulty>,
    skip_clarification: Option<bool>,
) -> Result<SpreadRecommendations, IpcError> {
    let locale = parse_locale(&locale)?;
    let analysis = analysis_for(question, follow_up_context, locale, selected_context, skip_clarification.unwrap_or(false))?;
    if analysis.state != QuestionState::Ready {
        return Ok(SpreadRecommendations { analysis, recommendations: vec![] });
    }
    let criteria = analysis.selection_criteria(preferred_difficulty, maximum_card_count, available_minutes, None);
    let recommendations = rank_spreads(&analysis, &state.spreads, &criteria, state.deck.card_ids.len())
        .map_err(|_| IpcError::for_locale("no_recommendation", locale,
            "No spread fits those limits. Adjust the time or card-count preference.",
            "Ни один расклад не подходит под эти ограничения. Измените время или число карт.",
            "Жоден розклад не відповідає цим обмеженням. Змініть час або кількість карт."))?;
    Ok(SpreadRecommendations { analysis, recommendations })
}

#[tauri::command]
pub async fn create_reading(
    state: tauri::State<'_, Arc<ReadingFlowService>>,
    request_id: String,
    question: String,
    follow_up_context: Option<String>,
    locale: String,
    selected_context: Option<ContextLens>,
    spread_id: String,
    selected_visual_deck_id: String,
    skip_clarification: Option<bool>,
) -> Result<ReadingSessionView, IpcError> {
    let service = Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || create_reading_blocking(&service, request_id, question, follow_up_context, locale, selected_context, spread_id, selected_visual_deck_id, skip_clarification.unwrap_or(false)))
        .await.map_err(|_| storage_error("history_worker", Locale::En))?
}

fn create_reading_blocking(
    state: &ReadingFlowService,
    request_id: String,
    question: String,
    follow_up_context: Option<String>,
    locale_text: String,
    selected_context: Option<ContextLens>,
    spread_id: String,
    selected_visual_deck_id: String,
    skip_clarification: bool,
) -> Result<ReadingSessionView, IpcError> {
    let locale = parse_locale(&locale_text)?;
    let visual_deck = match selected_visual_deck_id.as_str() {
        HEARTSPUN_VISUAL_DECK_ID => VisualDeckIdentity { id: HEARTSPUN_VISUAL_DECK_ID.into(), version: HEARTSPUN_VISUAL_DECK_VERSION },
        CYBERPUNK_GAME_VISUAL_DECK_ID => VisualDeckIdentity { id: CYBERPUNK_GAME_VISUAL_DECK_ID.into(), version: 1 },
        RWS_VISUAL_DECK_ID => VisualDeckIdentity { id: RWS_VISUAL_DECK_ID.into(), version: RWS_VISUAL_DECK_VERSION },
        // Existing saved preferences may still create a legacy snapshot; the UI now stores this frame separately.
        CYBERPUNK_VISUAL_DECK_ID => VisualDeckIdentity { id: CYBERPUNK_VISUAL_DECK_ID.into(), version: CYBERPUNK_VISUAL_DECK_VERSION },
        _ => return Err(IpcError::for_locale("unsupported_visual_deck",locale,"The selected visual deck is not available.","Выбранная визуальная колода недоступна.","Вибрана візуальна колода недоступна.")),
    };
    let analysis = analysis_for(question, follow_up_context, locale, selected_context, skip_clarification)?;
    if analysis.state != QuestionState::Ready {
        return Err(IpcError::for_locale("clarification_required", locale,
            "Please clarify the question before drawing.",
            "Уточните вопрос перед тем, как вытягивать карты.",
            "Уточніть запитання перед тим, як витягувати карти."));
    }
    if request_id.trim().is_empty() || request_id.len() > 160 {
        return Err(IpcError::for_locale("invalid_request_id", locale,
            "The reading request is invalid. Return to the confirmation step.",
            "Запрос на расклад недействителен. Вернитесь к подтверждению.",
            "Запит на розклад недійсний. Поверніться до підтвердження."));
    }
    let spread = state.spreads.get(&spread_id).ok_or_else(|| unknown_spread_error(locale))?;
    if spread.card_count > state.deck.card_ids.len() {
        return Err(IpcError::for_locale("spread_exceeds_deck", locale,
            "This spread needs more cards than the selected deck contains.",
            "Для этого расклада нужно больше карт, чем есть в выбранной колоде.",
            "Для цього розкладу потрібно більше карт, ніж є у вибраній колоді."));
    }
    if spread.tradition_id.as_deref().is_some_and(|id| id != state.knowledge.tradition_id.as_str()) {
        return Err(IpcError::for_locale("unsupported_configuration", locale,
            "This spread is not supported by the available local card knowledge.",
            "Этот расклад несовместим с доступными локальными знаниями о картах.",
            "Цей розклад несумісний із доступними локальними знаннями про карти."));
    }

    // Hold the cache lock across the draw so two IPC calls with the same request
    // token cannot produce two different results. Interpretation retries reuse it.
    let mut readings = state.cache()?;
    if let Some(existing) = readings.iter().find(|reading| reading.request_id == request_id) {
        if existing.analysis.original_question != analysis.original_question
            || existing.analysis.follow_up_context != analysis.follow_up_context
            || existing.analysis.context_lens != analysis.context_lens
            || existing.snapshot.spread_id != spread_id
        {
            return Err(IpcError::for_locale("request_conflict", locale,
                "This reading request was already used with different choices. Start a new reading.",
                "Этот запрос уже использован с другими параметрами. Начните новый расклад.",
                "Цей запит уже використано з іншими параметрами. Почніть новий розклад."));
        }
        if !existing.persisted { return Ok(session_view(existing, None)); }
        return Ok(session_view(existing, None));
    }

    let history=state.history(locale)?;
    if let Some(saved) = history.load(&request_id).map_err(|error| history_operation_error(error, "history_unavailable", locale))? {
        if saved.analysis.original_question != analysis.original_question || saved.analysis.context_lens != analysis.context_lens || saved.snapshot.spread_id != spread_id {
            return Err(IpcError::for_locale("request_conflict", locale, "This request ID already belongs to different reading choices.", "Этот идентификатор уже связан с другим выбором расклада.", "Цей ідентифікатор уже пов’язаний з іншим вибором розкладу."));
        }
        validate_saved_reading(&saved,&state.deck,&state.cards,locale)?;
        let cached = CachedReading { request_id: saved.request_id, analysis: saved.analysis, snapshot: saved.snapshot, spread: saved.spread, persisted: true, reservation_owner:String::new() };
        let view = session_view(&cached, None);
        readings.push_back(cached);
        trim_cache(&mut readings);
        return Ok(view);
    }

    let reservation_owner=format!("{}-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos(),NEXT_READING_ID.fetch_add(1,Ordering::Relaxed));
    match history.reserve(&request_id,&reservation_owner,&analysis,spread).map_err(|error|history_operation_error(error,"history_unavailable",locale))? {
        Reservation::Owner=>{},
        Reservation::Existing(saved)=>{
            if saved.analysis.original_question!=analysis.original_question||saved.analysis.follow_up_context!=analysis.follow_up_context||saved.analysis.context_lens!=analysis.context_lens||saved.snapshot.spread_id!=spread_id{return Err(IpcError::for_locale("request_conflict",locale,"This request ID already belongs to different reading choices.","Этот идентификатор уже связан с другим выбором расклада.","Цей ідентифікатор уже пов’язаний з іншим вибором розкладу."));}
            validate_saved_reading(&saved,&state.deck,&state.cards,locale)?;
            let cached=CachedReading{request_id:saved.request_id,analysis:saved.analysis,snapshot:saved.snapshot,spread:saved.spread,persisted:true,reservation_owner:String::new()};
            let view=session_view(&cached,None);readings.push_back(cached);trim_cache(&mut readings);return Ok(view);
        },
        Reservation::Busy|Reservation::Interrupted=>return Err(IpcError::for_locale("reservation_unknown",locale,"This request ID has an unfinished or unknown draw attempt. It will not draw again. Start a new reading to create a new request ID.","Для этого идентификатора есть незавершённая попытка. Карты не будут вытягиваться повторно. Начните новый расклад, чтобы создать новый запрос.","Для цього ідентифікатора є незавершена спроба. Карти не витягуватимуться знову. Почніть новий розклад, щоб створити новий запит.")),
    }

    let sequence = NEXT_READING_ID.fetch_add(1, Ordering::Relaxed);
    let now_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| IpcError::for_locale("clock_unavailable", locale,
        "The system clock is unavailable, so no reading was drawn.",
        "Системные часы недоступны, поэтому расклад не создан.",
        "Системний годинник недоступний, тому розклад не створено."))?.as_millis();
    let reading_id = format!("reading-{now_ms}-{sequence}");
    let mut drawer = DrawService::default();
    let mut snapshot = drawer.draw(&state.cards, &state.deck, spread, reading_id, OrientationPolicy { reversed_percent: DEFAULT_REVERSED_PERCENT })
        .map_err(|error: DrawError| draw_error(error, locale))?;
    snapshot.original_question = analysis.original_question.clone();
    snapshot.visual_deck = Some(visual_deck);
    snapshot.validate_for_spread(spread).map_err(|_| IpcError::for_locale("snapshot_invalid", locale,
        "The saved draw could not be validated. No interpretation was started.",
        "Не удалось проверить сохранённый расклад. Толкование не начато.",
        "Не вдалося перевірити збережений розклад. Тлумачення не розпочато."))?;

    let mut cached = CachedReading { request_id: request_id.clone(), analysis: analysis.clone(), snapshot: snapshot.clone(), spread: spread.clone(), persisted: false, reservation_owner:reservation_owner.clone() };
    // Keep the exact draw in memory before touching SQLite. A failed write can be retried without drawing again.
    readings.push_back(cached.clone());
    trim_cache(&mut readings);
    let record = StoredReading { request_id: request_id.clone(), analysis: analysis.clone(), snapshot: snapshot.clone(), spread: spread.clone(), title: analysis.original_question.chars().take(96).collect(), status: "draw_saved".into() };
    match history.create(&record,&reservation_owner) {
        Ok(saved) => {
            cached.persisted = true;
            if let Some(item) = readings.iter_mut().find(|item| item.request_id == request_id) { item.persisted = true; }
            Ok(session_view(&CachedReading { request_id, analysis: saved.analysis, snapshot: saved.snapshot, spread: saved.spread, persisted: true, reservation_owner:String::new() }, None))
        }
        Err(_) => {
            let error = storage_error("history_save_failed", locale);
            Ok(session_view(&cached, Some(error)))
        }
    }
}

#[tauri::command]
pub async fn restore_reading_state(state: tauri::State<'_, Arc<ReadingFlowService>>, request_id: String) -> Result<ReadingSessionView, IpcError> {
    let service=Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || {
        let history=service.history(Locale::En)?;
        let saved=history.load_by_reading_id(&request_id).map_err(|error|history_operation_error(error,"history_unavailable",Locale::En))?
            .or(history.load(&request_id).map_err(|error|history_operation_error(error,"history_unavailable",Locale::En))?);
        if let Some(saved)=saved {
            validate_saved_reading(&saved,&service.deck,&service.cards,saved.analysis.locale)?;
            let view=ReadingSessionView{request_id:saved.request_id.clone(),analysis:saved.analysis.clone(),snapshot:saved.snapshot.clone(),spread:saved.spread.clone(),persistence_status:"saved".into(),save_error:None};
            let mut cache=service.cache()?;
            if let Some(item)=cache.iter_mut().find(|item|item.request_id==saved.request_id){item.analysis=saved.analysis;item.snapshot=saved.snapshot;item.spread=saved.spread;item.persisted=true;}
            else {cache.push_back(CachedReading{request_id:saved.request_id,analysis:saved.analysis,snapshot:saved.snapshot,spread:saved.spread,persisted:true,reservation_owner:String::new()});trim_cache(&mut cache);}
            return Ok(view);
        }
        let cache=service.cache()?;
        cache.iter().find(|item|item.request_id==request_id&&!item.persisted).map(|item|session_view(item,None)).ok_or_else(||historical_error(Locale::En))
    }).await.map_err(|_|storage_error("history_worker",Locale::En))?
}

#[tauri::command]
pub async fn interpret_snapshot(
    state: tauri::State<'_, Arc<ReadingFlowService>>,
    request_id: String,
    snapshot: ReadingSnapshot,
    locale: String,
    create_if_missing: Option<bool>,
) -> Result<ReadingInterpretation, IpcError> {
    let locale = parse_locale(&locale)?;
    let service=Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move || interpret_saved(&service, &request_id, snapshot, locale, create_if_missing == Some(true)))
        .await.map_err(|_| storage_error("history_worker", locale))?
}

fn interpret_saved(service: &ReadingFlowService, request_id: &str, snapshot: ReadingSnapshot, locale: Locale, create_if_missing: bool) -> Result<ReadingInterpretation, IpcError> {
        let history=service.history(locale)?;
        let saved=history.load(request_id).map_err(|error|history_operation_error(error,"history_unavailable",locale))?.ok_or_else(||historical_error(locale))?;
        if saved.snapshot!=snapshot{return Err(IpcError::for_locale("snapshot_mismatch",locale,"The requested reading does not match its immutable saved snapshot. No new cards were drawn.","Запрошенный расклад не совпадает с неизменным сохранённым снимком. Новые карты не вытягивались.","Запитаний розклад не збігається з незмінним збереженим знімком. Нові карти не витягувалися."));}
        validate_saved_reading(&saved,&service.deck,&service.cards,locale)?;
        let knowledge_version=service.knowledge.catalog_version;
        let engine_version=crate::domain::interpretation::INTERPRETATION_ENGINE_VERSION;
        let cached = history.saved_interpretation(&saved.snapshot.reading_id, locale.code())
            .map_err(|error| match error {
                HistoryError::Data(_) => interpretation_compatibility_error(locale),
                other => history_operation_error(other, "interpretation_load_failed", locale),
            })?;
        if let Some(existing) = cached {
            if existing.locale != locale || existing.knowledge_catalog_version != knowledge_version
                || ![engine_version, "local-interpretation-v8", "local-interpretation-v7", "local-interpretation-v6"].contains(&existing.engine_version.as_str()) {
                return Err(interpretation_compatibility_error(locale));
            }
            validate_cached_interpretation(&existing,&saved,locale,&existing.engine_version,knowledge_version,&service.knowledge.tradition_id)
                .map_err(|_| interpretation_compatibility_error(locale))?;
            return Ok(existing);
        }
        if !create_if_missing { return Err(interpretation_compatibility_error(locale)); }
        let mut analysis=saved.analysis.clone(); analysis.locale=locale;
        let result=interpret_reading(&analysis,&saved.snapshot,&saved.spread,&service.deck,&service.cards,&service.knowledge,&service.source_ids,locale).map_err(|error:InterpretationError|interpretation_error(error,locale))?;
        history.save_interpretation(&result).map_err(|_|storage_error("interpretation_save_failed",locale))?;
        Ok(result)
}

/// Explicit, optional model action. The saved Classic reading is always produced first and remains authoritative.
#[tauri::command]
pub async fn run_experimental_reading_interpretation(
    state: tauri::State<'_, Arc<ReadingFlowService>>,
    local_ai: tauri::State<'_, LocalAiManager>,
    request_id: String,
    snapshot: ReadingSnapshot,
    locale: String,
    operation_id: String,
) -> Result<ResolvedAiInterpretation, IpcError> {
    let locale = parse_locale(&locale)?;
    let authorization = local_ai.authorization().map_err(|_| experimental_ai_error(locale))?;
    let service = Arc::clone(&state);
    let local_ai = local_ai.inner().clone();
    let operation = local_ai.claim_experimental(&operation_id).map_err(|_| experimental_ai_error(locale))?;
    tauri::async_runtime::spawn_blocking(move || {
        let operation = operation;
        if operation.is_cancelled() { return Err(experimental_ai_error(locale)); }
        let history = service.history(locale)?;
        let saved = history.load(&request_id).map_err(|error| history_operation_error(error, "history_unavailable", locale))?
            .ok_or_else(|| historical_error(locale))?;
        if saved.snapshot != snapshot {
            return Err(IpcError::for_locale("snapshot_mismatch", locale,
                "The experimental request does not match the saved draw. No new cards were drawn.",
                "Экспериментальный запрос не совпадает с сохранённым раскладом. Новые карты не вытягивались.",
                "Експериментальний запит не збігається зі збереженим розкладом. Нові карти не витягувалися."));
        }
        validate_saved_reading(&saved, &service.deck, &service.cards, locale)?;
        let mut analysis = saved.analysis.clone();
        analysis.locale = locale;
        let classic = interpret_reading(&analysis, &saved.snapshot, &saved.spread, &service.deck, &service.cards, &service.knowledge, &service.source_ids, locale)
            .map_err(|_| experimental_ai_error(locale))?;
        if classic.outcome != crate::domain::InterpretationOutcome::Complete {
            return Err(experimental_ai_error(locale));
        }
        let prompt = super::tarot_context::build(&analysis, &saved.snapshot, &saved.spread, &service.knowledge)
            .map_err(|_| experimental_ai_error(locale))?;
        let user_json = prompt.user_message_json().map_err(|_| experimental_ai_error(locale))?;
        let mut schema: Value = serde_json::from_str(AI_RESPONSE_SCHEMA_V2).map_err(|_| experimental_ai_error(locale))?;
        let items = &mut schema["properties"]["references"]["items"]["properties"];
        items["positionId"] = serde_json::json!({
            "enum": prompt.positions.iter().map(|p| &p.position_id).collect::<Vec<_>>()
        });
        items["cardId"] = serde_json::json!({
            "enum": prompt.positions.iter().map(|p| &p.card_id).collect::<Vec<_>>()
        });
        schema["properties"]["references"]["maxItems"] = prompt.positions.len().min(3).into();
        local_ai.generate_experimental_interpretation(
            authorization,
            &operation,
            AI_SYSTEM_PROMPT_V2,
            &user_json,
            &schema.to_string(),
            |raw| {
                let response: AiInterpretationResponseV2 = serde_json::from_str(raw)
                    .map_err(|_| "The local model did not return a valid response.".to_owned())?;
                validate_and_resolve_response(&prompt, &saved.snapshot, &classic, response)
                    .map_err(|error| format!("Local response rejected: {error:?}"))
            },
        ).map_err(|_| experimental_ai_error(locale))
    }).await.map_err(|_| experimental_ai_error(locale))?
}

#[tauri::command]
pub fn reserve_experimental_reading_interpretation(local_ai: tauri::State<'_, LocalAiManager>) -> Result<String, String> {
    local_ai.reserve_experimental()
}

#[tauri::command]
pub fn cancel_experimental_reading_interpretation(local_ai: tauri::State<'_, LocalAiManager>, operation_id: String) {
    local_ai.cancel_experimental_interpretation(&operation_id);
}

#[tauri::command]
pub fn cancel_local_ai_diagnostics(local_ai: tauri::State<'_, LocalAiManager>, operation_id: String) {
    local_ai.cancel_diagnostics(&operation_id);
}

#[tauri::command]
pub fn reserve_local_ai_diagnostics(local_ai: tauri::State<'_, LocalAiManager>) -> Result<String, String> {
    local_ai.reserve_diagnostics()
}

fn experimental_ai_error(locale: Locale) -> IpcError {
    IpcError::for_locale("experimental_ai_unavailable", locale,
        "The experimental local model could not provide a validated interpretation. Your Classic reading remains unchanged.",
        "Экспериментальная локальная модель не смогла подготовить проверенное толкование. Результат Classic остаётся без изменений.",
        "Експериментальна локальна модель не змогла надати перевірене тлумачення. Результат Classic не змінено.")
}

#[tauri::command]
pub async fn retry_save_reading(state:tauri::State<'_,Arc<ReadingFlowService>>,request_id:String)->Result<ReadingSessionView,IpcError>{
    let service=Arc::clone(&state);
    tauri::async_runtime::spawn_blocking(move||{
        let mut cache=service.cache()?;
        let item=cache.iter_mut().find(|r|r.request_id==request_id).ok_or_else(||historical_error(Locale::En))?;
        let record=StoredReading{request_id:item.request_id.clone(),analysis:item.analysis.clone(),snapshot:item.snapshot.clone(),spread:item.spread.clone(),title:item.analysis.original_question.chars().take(96).collect(),status:"draw_saved".into()};
        service.history(item.analysis.locale)?.create(&record,&item.reservation_owner).map_err(|_|storage_error("history_save_failed",item.analysis.locale))?;
        item.persisted=true;
        Ok(session_view(item,None))
    }).await.map_err(|_|storage_error("history_worker",Locale::En))?
}

#[tauri::command]
pub async fn list_reading_history(state:tauri::State<'_,Arc<ReadingFlowService>>,locale:String)->Result<Vec<HistoryEntry>,IpcError>{let locale=parse_locale(&locale)?;let repo=state.history(locale)?.clone();tauri::async_runtime::spawn_blocking(move||repo.list(locale.code()).map_err(|_|storage_error("history_unavailable",locale))).await.map_err(|_|storage_error("history_worker",locale))?}
#[tauri::command]
pub async fn list_unknown_reading_reservations(state:tauri::State<'_,Arc<ReadingFlowService>>,locale:String)->Result<Vec<UnknownReservation>,IpcError>{let locale=parse_locale(&locale)?;let repo=state.history(locale)?.clone();tauri::async_runtime::spawn_blocking(move||repo.list_unknown_reservations(locale.code()).map_err(|_|storage_error("history_unavailable",locale))).await.map_err(|_|storage_error("history_worker",locale))?}
#[tauri::command]
pub async fn rename_reading(state:tauri::State<'_,Arc<ReadingFlowService>>,reading_id:String,title:String)->Result<(),IpcError>{let repo=state.history(Locale::En)?.clone();tauri::async_runtime::spawn_blocking(move||{let clean=title.trim();if clean.is_empty()||clean.chars().count()>120{return Err(storage_error("invalid_title",Locale::En))}repo.rename(&reading_id,clean).map_err(|_|historical_error(Locale::En))}).await.map_err(|_|storage_error("history_worker",Locale::En))?}
#[tauri::command]
pub async fn delete_reading(state:tauri::State<'_,Arc<ReadingFlowService>>,reading_id:String)->Result<(),IpcError>{let service=Arc::clone(&state);let repo=service.history(Locale::En)?.clone();tauri::async_runtime::spawn_blocking(move||{repo.delete(&reading_id).map_err(|_|historical_error(Locale::En))?;if let Ok(mut cache)=service.readings.lock(){cache.retain(|item|item.snapshot.reading_id!=reading_id);}Ok(())}).await.map_err(|_|storage_error("history_worker",Locale::En))?}

#[tauri::command]
pub fn get_history_storage_status(state:tauri::State<'_,Arc<ReadingFlowService>>)->Result<(),IpcError>{match &state.history_startup_error{Some(error)=>Err(error.clone()),None=>Ok(())}}

fn session_view(item:&CachedReading,save_error:Option<IpcError>)->ReadingSessionView{ReadingSessionView{request_id:item.request_id.clone(),analysis:item.analysis.clone(),snapshot:item.snapshot.clone(),spread:item.spread.clone(),persistence_status:if item.persisted{"saved"}else{"pending"}.into(),save_error}}
fn validate_saved_reading(saved:&StoredReading,deck:&DeckDefinition,cards:&CardCatalog,locale:Locale)->Result<(),IpcError>{
    deck.validate(cards).map_err(|_|historical_error(locale))?;
    saved.snapshot.validate_for_spread(&saved.spread).map_err(|_|historical_error(locale))?;
    if !saved.snapshot.original_question.is_empty() && saved.snapshot.original_question != saved.analysis.original_question {
        return Err(historical_error(locale));
    }
    if saved.snapshot.deck_id!=deck.id||saved.snapshot.deck_version!=deck.version||saved.snapshot.drawn_cards.iter().any(|drawn|!deck.card_ids.contains(&drawn.card_id))||saved.snapshot.visual_deck.as_ref().is_some_and(|visual|!((visual.id==HEARTSPUN_VISUAL_DECK_ID&&visual.version==HEARTSPUN_VISUAL_DECK_VERSION)||(visual.id==CYBERPUNK_VISUAL_DECK_ID&&visual.version==CYBERPUNK_VISUAL_DECK_VERSION)||(visual.id==RWS_VISUAL_DECK_ID&&visual.version==RWS_VISUAL_DECK_VERSION)||((visual.id==CYBERPUNK_GAME_VISUAL_DECK_ID||visual.id=="neutral-card-fallback")&&visual.version==1))){return Err(historical_error(locale));}
    Ok(())
}
fn validate_cached_interpretation(result:&ReadingInterpretation,saved:&StoredReading,locale:Locale,engine:&str,knowledge:u32,tradition:&str)->Result<(),IpcError>{
    let invalid = || historical_error(locale);
    let text = |value: &str| !value.trim().is_empty();
    let evidence_valid = |e: &crate::domain::interpretation::EvidenceReference|
        text(&e.source_kind) && text(&e.source_id) && e.source_version > 0 && text(&e.field);
    if result.response_schema_version != 1 || result.engine_version != engine
        || result.knowledge_catalog_version != knowledge || result.locale != locale
        || result.reading_id != saved.snapshot.reading_id || result.deck_id != saved.snapshot.deck_id
        || result.deck_version != saved.snapshot.deck_version || result.spread_id != saved.snapshot.spread_id
        || result.spread_version != saved.snapshot.spread_version
        || result.question_analysis_version != saved.analysis.analysis_version
        || result.question_context != saved.analysis.context_lens || result.tradition_id != tradition
        || !text(&result.summary) {
        return Err(invalid());
    }
    // Explicit non-complete outcomes are safe to display as such, without
    // treating partial card text as a completed reading.
    if result.outcome != InterpretationOutcome::Complete {
        if !result.positions.is_empty() || !result.relationships.is_empty()
            || !result.observations.is_empty() || !result.practical_guidance.is_empty()
            || (result.outcome == InterpretationOutcome::Incomplete && result.incomplete_reasons.is_empty()) {
            return Err(invalid());
        }
        return Ok(());
    }
    if result.positions.len() != saved.snapshot.drawn_cards.len() || result.positions.is_empty()
        || !result.incomplete_reasons.is_empty() || result.practical_guidance.is_empty()
        || !result.practical_guidance.iter().all(|value| text(value)) {
        return Err(invalid());
    }
    for (position, drawn) in result.positions.iter().zip(&saved.snapshot.drawn_cards) {
        if position.position_id != drawn.position_id || position.position_index != drawn.position_index
            || position.card_id != drawn.card_id || position.orientation != drawn.orientation
            || ![&position.position_name, &position.card_name, &position.archetype, &position.meaning,
                &position.contextual_meaning, &position.position_guidance, &position.practical_advice,
                &position.reflection, &position.psychology].iter().all(|value| text(value))
            || position.sources.is_empty() || !position.sources.iter().all(|value| text(value))
            || position.evidence.is_empty() || !position.evidence.iter().all(&evidence_valid) {
            return Err(invalid());
        }
    }
    if result.relationships.iter().any(|relation|
        !result.positions.iter().any(|p| p.position_id == relation.from_position_id)
        || !result.positions.iter().any(|p| p.position_id == relation.to_position_id)
        || !text(&relation.kind_code) || !text(&relation.relationship_kind)
        || !text(&relation.explanation) || !evidence_valid(&relation.evidence)) {
        return Err(invalid());
    }
    Ok(())
}

fn trim_cache(readings:&mut VecDeque<CachedReading>){while readings.len()>MAX_IN_MEMORY_READINGS{if let Some(index)=readings.iter().position(|item|item.persisted){readings.remove(index);}else{break}}}
fn storage_error(code:&str,locale:Locale)->IpcError{let _=locale;IpcError::localized(code,"Local reading history could not be accessed or saved. The current drawn cards remain in memory; retry saving before closing the app.","Не удалось сохранить или открыть локальную историю. Вытянутые карты остаются в памяти; повторите сохранение до закрытия приложения.","Не вдалося зберегти або відкрити локальну історію. Витягнуті карти залишаються в пам’яті; повторіть збереження до закриття застосунку.")}
fn history_operation_error(error:HistoryError,code:&str,locale:Locale)->IpcError{match error{HistoryError::Data(_)=>historical_error(locale),HistoryError::UnsupportedSchema(_)=>IpcError::for_locale("unsupported_history_schema",locale,"Reading history was created by a newer app version. It was left untouched; history and saving are disabled.","История создана более новой версией приложения. База не изменена; история и сохранение отключены.","Історію створено новішою версією застосунку. Базу не змінено; історію та збереження вимкнено."),_=>storage_error(code,locale)}}
fn interpretation_compatibility_error(locale: Locale) -> IpcError {
    IpcError::for_locale("historical_interpretation_unavailable", locale,
        "The saved interpretation is unavailable in this language or uses an unsupported format. The original reading was preserved and was not regenerated.",
        "Сохранённая интерпретация недоступна на этом языке или имеет неподдерживаемый формат. Исходный расклад сохранён и не пересоздавался.",
        "Збережене тлумачення недоступне цією мовою або має непідтримуваний формат. Початковий розклад збережено й не створено повторно.")
}
fn historical_error(locale:Locale)->IpcError{IpcError::for_locale("historical_reading_invalid",locale,"This saved reading is missing or uses unsupported historical data. It was not redrawn.","Сохранённый расклад отсутствует или содержит неподдерживаемые исторические данные. Карты не вытягивались повторно.","Збережений розклад відсутній або містить непідтримувані історичні дані. Карти не витягувалися повторно.")}

fn draw_error(error: DrawError, locale: Locale) -> IpcError {
    let (code, en, ru, uk) = match error {
        DrawError::RandomSource => ("random_source", "Secure randomness is unavailable. No reading was created.", "Криптографическая случайность недоступна. Расклад не создан.", "Криптографічна випадковість недоступна. Розклад не створено."),
        DrawError::Snapshot => ("snapshot_invalid", "The draw could not be saved as a valid snapshot.", "Не удалось сохранить вытянутые карты в корректный снимок.", "Не вдалося зберегти витягнуті карти у коректний знімок."),
        _ => ("draw_failed", "The cards could not be drawn from the selected spread.", "Не удалось вытянуть карты для выбранного расклада.", "Не вдалося витягнути карти для вибраного розкладу."),
    };
    IpcError::for_locale(code, locale, en, ru, uk)
}

fn interpretation_error(error: InterpretationError, locale: Locale) -> IpcError {
    let (code, en, ru, uk) = match error {
        InterpretationError::DeckVersionMismatch | InterpretationError::SpreadVersionMismatch | InterpretationError::InvalidSnapshot(_) =>
            ("snapshot_mismatch", "The saved reading no longer matches its deck or spread version.", "Сохранённый расклад не соответствует версии колоды или расклада.", "Збережений розклад не відповідає версії колоди або розкладу."),
        InterpretationError::UnsupportedTradition(_) =>
            ("unsupported_configuration", "This tarot tradition is not supported by the local knowledge catalog.", "Эта традиция таро не поддерживается локальным каталогом знаний.", "Ця традиція таро не підтримується локальним каталогом знань."),
        InterpretationError::QuestionSnapshotMismatch =>
            ("question_mismatch", "The question does not match this saved reading.", "Вопрос не соответствует этому сохранённому раскладу.", "Запитання не відповідає цьому збереженому розкладу."),
        _ => ("interpretation_failed", "The saved cards remain available, but this reading could not be interpreted.", "Сохранённые карты доступны, но истолковать расклад не удалось.", "Збережені карти доступні, але витлумачити розклад не вдалося."),
    };
    IpcError::for_locale(code, locale, en, ru, uk)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        analyze_question,
        interpretation::{InterpretationOutcome, PositionInterpretation},
        CardOrientation, DrawnCard, SpreadCatalog,
    };

    fn temporary_database(label:&str)->PathBuf{
        std::env::temp_dir().join(format!("furry-arcana-flow-{label}-{}-{}.sqlite3",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()))
    }

    #[test]
    fn unsupported_future_schema_keeps_local_reading_services_available() {
        let path=temporary_database("degraded-startup");
        let connection=rusqlite::Connection::open(&path).expect("temporary database should open");
        connection.pragma_update(None,"user_version",3_i64).expect("future schema marker should be set");
        drop(connection);
        let service=ReadingFlowService::load(path.clone()).expect("storage failure should not prevent service startup");
        assert!(!service.spreads.spreads.is_empty());
        assert!(service.history(Locale::En).is_err());
        let _=std::fs::remove_file(path);
    }

    #[test]
    fn unresolved_vague_question_cannot_create_or_reserve_a_reading() {
        let path = temporary_database("vague-clarification-gate");
        let service = ReadingFlowService::load(path.clone()).expect("isolated test service should load");
        let error = create_reading_blocking(
            &service,
            "vague-clarification-request".into(),
            "Стоит ли мне это делать?".into(),
            None,
            "ru".into(),
            None,
            "goal-progress".into(),
            HEARTSPUN_VISUAL_DECK_ID.into(),
            false,
        ).expect_err("an unresolved vague decision must stop before drawing");
        assert_eq!(error.code, "clarification_required");
        assert!(service.history(Locale::Ru).unwrap().list("ru").unwrap().is_empty());
        drop(service);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn reopened_interpretation_matches_persisted_draw_in_each_locale() {
        let path = temporary_database("journal-reopen");
        let request = "journal-reopen";
        let service = ReadingFlowService::load(path.clone()).unwrap();
        let view = create_reading_blocking(&service, request.into(), "What can help with my studies?".into(),
            None, "en".into(), None, "single-card-reflection".into(), HEARTSPUN_VISUAL_DECK_ID.into(), true).unwrap();
        let expected = vec![interpret_saved(&service, request, view.snapshot.clone(), Locale::En, true).unwrap()];
        assert!(interpret_saved(&service, request, view.snapshot.clone(), Locale::Ru, false).is_err());
        drop(service);
        let reopened = ReadingFlowService::load(path.clone()).unwrap();
        let saved = reopened.history(Locale::En).unwrap().load_by_reading_id(&view.snapshot.reading_id).unwrap().unwrap();
        assert_eq!(saved.snapshot, view.snapshot);
        for original in expected {
            let restored = interpret_saved(&reopened, request, saved.snapshot.clone(), original.locale, false).unwrap();
            assert_eq!(restored, original);
        }
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn historical_cache_versions_and_malformed_records_are_read_only() {
        let path = temporary_database("cache-versions");
        let service = ReadingFlowService::load(path.clone()).unwrap();
        let request = "cache-versions";
        let view = create_reading_blocking(&service, request.into(), "What can help with my studies?".into(),
            None, "en".into(), None, "single-card-reflection".into(), HEARTSPUN_VISUAL_DECK_ID.into(), true).unwrap();
        let read = |create| interpret_saved(&service, request, view.snapshot.clone(), Locale::En, create);
        assert!(read(false).is_err()); // No cache is not permission to regenerate.
        let original = read(true).unwrap();
        assert_eq!(read(false).unwrap(), original);
        let connection = rusqlite::Connection::open(&path).unwrap();
        let change = |engine: &str, json: &str| {
            connection.execute("UPDATE interpretations SET engine_version=?1,result_json=?2 WHERE reading_id=?3",
                rusqlite::params![engine,json,view.snapshot.reading_id]).unwrap();
        };
        let mut older = original.clone();
        older.engine_version = "local-interpretation-v6".into();
        let legacy = serde_json::to_string(&older).unwrap();
        change(&older.engine_version, &legacy);
        assert_eq!(read(false).unwrap(), older);
        assert_eq!(read(false).unwrap(), older);
        let stored: String = connection.query_row("SELECT result_json FROM interpretations WHERE reading_id=?1",
            [&view.snapshot.reading_id], |r| r.get(0)).unwrap();
        assert_eq!(stored, legacy);
        older.engine_version = "unknown-engine".into();
        let unknown = serde_json::to_string(&older).unwrap();
        change(&older.engine_version, &unknown);
        assert_eq!(read(false).unwrap_err().code, "historical_interpretation_unavailable");
        change("unknown-engine", "{broken");
        assert_eq!(read(false).unwrap_err().code, "historical_interpretation_unavailable");
        let malformed: String = connection.query_row("SELECT result_json FROM interpretations WHERE reading_id=?1",
            [&view.snapshot.reading_id], |r| r.get(0)).unwrap();
        assert_eq!(malformed, "{broken");
        assert_eq!(service.history(Locale::En).unwrap().load(request).unwrap().unwrap().snapshot, view.snapshot);
        drop(connection); drop(service);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn cached_interpretation_must_match_each_saved_position() {
        let analysis=analyze_question("What should I reflect on?",Locale::En,None).expect("test question should classify");
        let catalog=SpreadCatalog::from_json(SPREAD_CATALOG_JSON).expect("bundled spreads should parse");
        let spread=catalog.spreads.into_iter().find(|spread|spread.card_count>0).expect("spread should exist");
        let cards=CardCatalog::standard();
        let drawn_cards=spread.positions.iter().enumerate().map(|(index,position)|DrawnCard{card_id:cards.cards[index].id.clone(),position_id:position.id.clone(),position_index:index,orientation:CardOrientation::Upright}).collect::<Vec<_>>();
        let snapshot=ReadingSnapshot{schema_version:1,reading_id:"reading-cache-test".into(),deck_id:"foundation-deck".into(),deck_version:1,visual_deck:None,spread_id:spread.id.clone(),spread_version:spread.version,created_at_utc_unix_ms:1,drawing_algorithm_version:"test".into(),original_question:analysis.original_question.clone(),drawn_cards};
        let saved=StoredReading{request_id:"request-cache-test".into(),analysis:analysis.clone(),snapshot:snapshot.clone(),spread:spread.clone(),title:"test".into(),status:"draw_saved".into()};
        let result=ReadingInterpretation{
            response_schema_version:1,engine_version:"local-interpretation-v6".into(),outcome:InterpretationOutcome::Complete,locale:Locale::En,
            reading_id:snapshot.reading_id.clone(),deck_id:snapshot.deck_id.clone(),deck_version:snapshot.deck_version,spread_id:snapshot.spread_id.clone(),spread_version:snapshot.spread_version,
            question_analysis_version:analysis.analysis_version.clone(),tradition_id:"rider_waite_smith".into(),knowledge_catalog_version:1,question_context:analysis.context_lens,summary:"Summary".into(),spread_synthesis:String::new(),
            positions:snapshot.drawn_cards.iter().map(|drawn|PositionInterpretation{
                position_id:drawn.position_id.clone(),position_index:drawn.position_index,position_name:"Position".into(),card_id:drawn.card_id.clone(),card_name:"Card".into(),archetype:"Archetype".into(),orientation:drawn.orientation,
                meaning:"Meaning".into(),contextual_meaning:"Context".into(),question_link:String::new(),position_guidance:"Guidance".into(),practical_advice:"Advice".into(),reflection:"Reflection".into(),visual_symbolism:vec![],psychology:"Psychology".into(),cautions:vec![],sources:vec!["source".into()],
                evidence:vec![crate::domain::interpretation::EvidenceReference{source_kind:"cardKnowledge".into(),source_id:"card".into(),source_version:1,field:"upright".into()}]
            }).collect(),
            relationships:vec![],observations:vec![],practical_guidance:vec!["Next step".into()],follow_up_questions:vec![],notices:vec![],incomplete_reasons:vec![],
        };
        let valid = |r: &ReadingInterpretation| validate_cached_interpretation(r,&saved,Locale::En,"local-interpretation-v6",1,"rider_waite_smith").is_ok();
        assert!(valid(&result));
        // Optional fields introduced later may be absent from v6.
        let mut json=serde_json::to_value(&result).unwrap();
        let object=json.as_object_mut().unwrap();
        for key in ["spreadSynthesis","relationships","observations","followUpQuestions","notices","incompleteReasons"] { object.remove(key); }
        for position in object.get_mut("positions").unwrap().as_array_mut().unwrap() {
            position.as_object_mut().unwrap().remove("questionLink");
        }
        let legacy:ReadingInterpretation=serde_json::from_value(json).unwrap();
        assert!(valid(&legacy));
        let mut incomplete=result.clone();
        incomplete.positions[0].contextual_meaning="  ".into();
        assert!(!valid(&incomplete));
        incomplete=result.clone();
        incomplete.positions[0].card_id=cards.cards[77].id.clone();
        assert!(!valid(&incomplete));
        incomplete=result.clone();
        incomplete.outcome=InterpretationOutcome::Incomplete;
        incomplete.incomplete_reasons=vec!["Missing knowledge".into()];
        assert!(!valid(&incomplete));
        incomplete.positions.clear();
        incomplete.practical_guidance.clear();
        assert!(valid(&incomplete));
    }
}
