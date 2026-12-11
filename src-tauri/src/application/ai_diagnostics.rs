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

pub(super) fn run(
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
                Ok(answer) => classify(answer),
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
    fn cases_complete_sequentially_even_after_a_technical_failure() {
        use std::cell::RefCell;
        let cases = cases(Locale::En);
        let log = RefCell::new(Vec::new());
        let mut next = 0;
        run(cases, &AtomicBool::new(false), |_| {
            let index = next;
            next += 1;
            log.borrow_mut().push((index, None));
            if index == 0 { Err("offline".into()) } else { Ok("reply".into()) }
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
        run(cases(Locale::Uk), &cancel, |_| {
            requests += 1;
            cancel.store(true, Ordering::Release);
            Ok("late response".into())
        }, |index, result| updates.push((index, result.state, result.text)));
        assert_eq!(requests, 1);
        assert_eq!(updates, [(0, Running, None), (0, Cancelled, None)]);
    }
}
