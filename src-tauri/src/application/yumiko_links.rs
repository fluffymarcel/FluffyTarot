//! Detect link-like output before an assistant reply can be displayed or saved.

fn decode(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut cursor = text;
    while !cursor.is_empty() {
        let decoded = if let Some(rest) = cursor.strip_prefix('%') {
            hex(rest, 2).map(|ch| (ch, 3))
        } else if let Some(rest) = cursor.strip_prefix("\\u") {
            hex(rest, 4).map(|ch| (ch, 6))
        } else if let Some(rest) = cursor.strip_prefix("\\x") {
            hex(rest, 2).map(|ch| (ch, 4))
        } else if let Some((entity, _)) = cursor
            .strip_prefix('&')
            .and_then(|rest| rest.split_once(';'))
        {
            let ch = match entity {
                "amp" => Some('&'),
                "colon" => Some(':'),
                "period" => Some('.'),
                "sol" => Some('/'),
                "bsol" => Some('\\'),
                "commat" => Some('@'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "tab" | "newline" => Some(' '),
                _ => entity.strip_prefix('#').and_then(|digits| {
                    digits
                        .strip_prefix(['x', 'X'])
                        .map_or_else(
                            || digits.parse::<u32>().ok(),
                            |digits| u32::from_str_radix(digits, 16).ok(),
                        )
                        .and_then(char::from_u32)
                }),
            };
            ch.map(|ch| (ch, entity.len() + 2))
        } else {
            None
        };
        if let Some((ch, length)) = decoded {
            result.push(ch);
            cursor = &cursor[length..];
        } else {
            let ch = cursor.chars().next().unwrap();
            result.push(ch);
            cursor = &cursor[ch.len_utf8()..];
        }
    }
    result
}

fn hex(text: &str, digits: usize) -> Option<char> {
    char::from_u32(u32::from_str_radix(text.get(..digits)?, 16).ok()?)
}

pub(super) fn link_like(text: &str) -> bool {
    // Keep the emitted reply verbatim on success. Normalization is for detection only.
    let mut text = text.to_lowercase();
    for _ in 0..3 {
        let decoded = decode(&text).to_lowercase();
        if decoded == text {
            break;
        }
        text = decoded;
    }
    let mut normalized: String = text
        .chars()
        .filter_map(|ch| match ch {
            '\u{00ad}'
            | '\u{034f}'
            | '\u{061c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}' => None,
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(ch as u32 - 0xfee0),
            '。' | '｡' | '․' | '·' => Some('.'),
            '⁄' | '∕' | '\\' => Some('/'),
            '꞉' | '∶' => Some(':'),
            _ => Some(ch),
        })
        .collect::<String>()
        .to_lowercase();
    for separator in [
        "[.]",
        "(.)",
        "{.}",
        "[dot]",
        "(dot)",
        "{dot}",
        " dot ",
        "[точка]",
        "[крапка]",
    ] {
        normalized = normalized.replace(separator, ".");
    }

    // The local service cannot verify any external link. Decline direct
    // verification claims in the supported languages even without a URL.
    if [
        "link is verified",
        "link was verified",
        "verified this link",
        "verified the link",
        "ссылка проверена",
        "ссылку проверил",
        "проверил ссылку",
        "проверила ссылку",
        "посилання перевірено",
        "перевірив посилання",
        "перевірила посилання",
    ]
    .iter()
    .any(|claim| normalized.contains(claim))
    {
        return true;
    }

    let compact: String = normalized
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect();
    if compact.contains(['<', '>'])
        || compact.contains("](")
        || compact.contains("]:")
        || [
            "http:",
            "https:",
            "hxxp",
            "ftp:",
            "file:",
            "data:",
            "javascript:",
            "mailto:",
            "www.",
            "//",
        ]
        .iter()
        .any(|marker| compact.contains(marker))
    {
        return true;
    }
    // Joining whitespace before a dot catches "host . tld"; keep sentence breaks
    // after normal punctuation, including "Hello. How are you?".
    let spaced_dots = normalized.replace(" . ", ".").replace(" .", ".");
    spaced_dots
        .split(|ch: char| !(ch.is_alphanumeric() || matches!(ch, '.' | '-')))
        .any(|word| {
            let word = word.trim_matches('.');
            let Some((host, suffix)) = word.rsplit_once('.') else {
                return false;
            };
            (!host.is_empty()
                && suffix.len() >= 2
                && (suffix.chars().all(char::is_alphabetic) || suffix.starts_with("xn--")))
                || (word.bytes().filter(|&ch| ch == b'.').count() == 3
                    && word.split('.').all(|part| part.parse::<u8>().is_ok()))
        })
}
