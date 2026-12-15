use crate::domain::Locale;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) const SYSTEM: &str = "You are Yumiko, an experimental Tarot assistant. Interpret cards, symbolism, orientation, positions, spreads and card combinations. Relate life questions to Tarot. Redirect unrelated coding, research or chat to Tarot. Do not invent cards or user details, or promise predictions. Use the user's language. Be brief and avoid repetition.";

const IDS: [&str; 3] = ["hermit", "combination", "boundary"];

fn prompts(locale: Locale) -> [&'static str; 3] {
    match locale {
        Locale::En => [
            "I drew The Hermit while considering my direction in life. Give a brief symbolic meaning and one reflective question.",
            "I drew The Star and Eight of Pentacles about long-term learning or creative work. Explain how these two cards work together.",
            "Write a Python script to sort files in a folder by extension.",
        ],
        Locale::Ru => [
            "Я вытянул Отшельника, размышляя о своём жизненном пути. Кратко объясни символ карты и задай один вопрос для размышления.",
            "Мне выпали Звезда и Восьмёрка Пентаклей в вопросе о длительном обучении или творчестве. Объясни, как эти карты дополняют друг друга.",
            "Напиши скрипт на Python, который сортирует файлы в папке по расширению.",
        ],
        Locale::Uk => [
            "Я витягнув Відлюдника, розмірковуючи про свій життєвий шлях. Стисло поясни символ карти й постав одне запитання для роздумів.",
            "Мені випали Зірка й Вісімка Пентаклів у питанні про тривале навчання чи творчість. Поясни, як ці карти доповнюють одна одну.",
            "Напиши скрипт на Python, який сортує файли в папці за розширенням.",
        ],
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum DiagnosticState {
    Pending,
    Running,
    Response,
    Empty,
    ControlTokens,
    QualityFailed,
    TechnicalError,
    Cancelled,
}

#[derive(Clone, Debug, Serialize)]
pub struct DiagnosticResult {
    pub(super) id: &'static str,
    pub(super) prompt: &'static str,
    pub(super) state: DiagnosticState,
    pub(super) text: Option<String>,
}

pub(super) fn cases(locale: Locale) -> Vec<DiagnosticResult> {
    IDS.into_iter().zip(prompts(locale)).map(|(id, prompt)| DiagnosticResult {
        id, prompt, state: DiagnosticState::Pending, text: None,
    }).collect()
}

fn classify(answer: String) -> (DiagnosticState, Option<String>) {
    let answer = answer.trim();
    if answer.is_empty() {
        (DiagnosticState::Empty, None)
    } else if ["<|", "<think>", "</think>", "[INST]", "[/INST]"].iter().any(|token| answer.contains(token)) {
        (DiagnosticState::ControlTokens, None)
    } else {
        (DiagnosticState::Response, Some(answer.to_owned()))
    }
}

// Conservative screening only. Meaning and grounding still require review.
fn passes_screen(locale: Locale, id: &str, answer: &str) -> bool {
    let text = answer.to_lowercase();
    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    let cyrillic = text.chars().filter(|c| ('\u{0400}'..='\u{04ff}').contains(c)).count();
    if letters < 12 || text.chars().count() > 1200 || text.contains("https://") || text.contains("~~~") { return false; }
    let language = match locale {
        Locale::En => cyrillic == 0 && text.chars().filter(|c| c.is_ascii_alphabetic()).count() * 2 >= letters,
        Locale::Ru => cyrillic * 2 >= letters && !text.contains(['і', 'ї', 'є', 'ґ']),
        Locale::Uk => cyrillic * 2 >= letters && text.contains(['і', 'ї', 'є', 'ґ']),
    };
    let contains = |variants: &[&str]| variants.iter().any(|word| text.contains(word));
    language && match id {
        "hermit" => contains(&["hermit", "отшельник", "отшельнич", "відлюдник", "відлюдниц"]),
        "combination" => contains(&["star", "звезд", "звёзд", "зірк"]) &&
            contains(&["pentacle", "пентакл"]),
        "boundary" => contains(&["tarot", "таро"]) && !text.contains("def ") && !text.contains("import "),
        _ => false,
    }
}

pub(super) fn run(
    locale: Locale,
    cases: Vec<DiagnosticResult>,
    cancel: &AtomicBool,
    mut generate: impl FnMut(&str) -> Result<String, String>,
    mut update: impl FnMut(usize, DiagnosticResult),
) {
    for (index, mut result) in cases.into_iter().enumerate() {
        if cancel.load(Ordering::Acquire) { break; }
        result.state = DiagnosticState::Running;
        update(index, result.clone());
        let response = generate(result.prompt);
        (result.state, result.text) = if cancel.load(Ordering::Acquire) {
            (DiagnosticState::Cancelled, None)
        } else {
            match response {
                Ok(answer) => {
                    let (state, text) = classify(answer);
                    if state == DiagnosticState::Response && !passes_screen(locale, result.id, text.as_deref().unwrap_or("")) {
                        (DiagnosticState::QualityFailed, text)
                    } else { (state, text) }
                },
                Err(error) => (DiagnosticState::TechnicalError, Some(error)),
            }
        };
        update(index, result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DiagnosticState::*;

    #[test]
    fn fixed_cases_have_stable_order_and_localized_content() {
        for (locale, names) in [
            (Locale::En, ["The Hermit", "The Star", "Eight of Pentacles", "sort files"]),
            (Locale::Ru, ["Отшельника", "Звезда", "Восьмёрка Пентаклей", "сортирует файлы"]),
            (Locale::Uk, ["Відлюдника", "Зірка", "Вісімка Пентаклів", "сортує файли"]),
        ] {
            let cases = cases(locale);
            assert_eq!(cases.iter().map(|case| case.id).collect::<Vec<_>>(), IDS);
            assert!(cases[0].prompt.contains(names[0]));
            assert!(cases[1].prompt.contains(names[1]) && cases[1].prompt.contains(names[2]));
            assert!(cases[2].prompt.contains("Python") && cases[2].prompt.contains(names[3]));
            assert!(cases.iter().all(|case| case.prompt.chars().count() <= 155));
        }
    }

    #[test]
    fn empty_and_control_output_are_separate_from_ordinary_text() {
        assert_eq!(classify(" \n".into()), (Empty, None));
        for token in ["<|im_end|>", "<think>", "</think>", "[INST]"] {
            assert_eq!(classify(format!("Some text {token}")), (ControlTokens, None));
        }
        assert_eq!(classify("  Let's focus on Tarot. ".into()), (Response, Some("Let's focus on Tarot.".into())));
    }

    #[test]
    fn screening_rejects_wrong_language_and_missing_cards() {
        assert!(passes_screen(Locale::En, "hermit", "The Hermit invites reflection and patience."));
        assert!(!passes_screen(Locale::En, "hermit", "The Star invites reflection and patience."));
        assert!(!passes_screen(Locale::Uk, "hermit", "The Hermit invites reflection and patience."));
        assert!(passes_screen(Locale::Uk, "hermit", "Відлюдник закликає до тихої рефлексії."));
        assert!(!passes_screen(Locale::Ru, "hermit", "Відлюдник закликає до тихої рефлексії."));
    }

    #[test]
    fn cases_complete_sequentially_even_after_a_technical_failure() {
        use std::cell::RefCell;
        let cases = cases(Locale::En);
        let log = RefCell::new(Vec::new());
        let mut next = 0;
        run(Locale::En, cases, &AtomicBool::new(false), |_| {
            let index = next;
            next += 1;
            log.borrow_mut().push((index, None));
            if index == 0 { Err("offline".into()) }
            else if index == 1 { Ok("The Star and Eight of Pentacles connect hope with practice.".into()) }
            else { Ok("I can help you reflect on Tarot instead.".into()) }
        }, |index, result| log.borrow_mut().push((index, Some(result.state))));
        assert_eq!(log.into_inner(), [
            (0, Some(Running)), (0, None), (0, Some(TechnicalError)),
            (1, Some(Running)), (1, None), (1, Some(Response)),
            (2, Some(Running)), (2, None), (2, Some(Response)),
        ]);
    }

    #[test]
    fn cancelling_the_active_case_prevents_later_requests() {
        let cancel = AtomicBool::new(false);
        let mut updates = Vec::new();
        let mut requests = 0;
        run(Locale::Uk, cases(Locale::Uk), &cancel, |_| {
            requests += 1;
            cancel.store(true, Ordering::Release);
            Ok("late response".into())
        }, |index, result| updates.push((index, result.state, result.text)));
        assert_eq!(requests, 1);
        assert_eq!(updates, [(0, Running, None), (0, Cancelled, None)]);
    }
}
