//! What kind of character this is (a space, a quote, a digit, an emoji),
//! and rules that look at the characters around it.

pub(crate) const YAMOK: char = '\u{0E46}';
pub(crate) const ELLIPSIS: char = '\u{2026}';
pub(crate) const ZWJ: char = '\u{200D}';

/// Emoji and other pictographs, roughly the blocks that zero width joiner
/// sequences are built from (people, flags, hearts, symbols, skin tones).
pub(crate) fn is_pictographic(c: char) -> bool {
    matches!(c as u32,
        0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2300..=0x23FF | 0x2B00..=0x2BFF)
}

/// Is the zero width joiner at `k` gluing two emoji together? A variation
/// selector right before it (as in 🏳️‍🌈) is looked past.
pub(crate) fn joins_emoji(raw: &[char], k: usize) -> bool {
    let before = raw
        .get(..k)
        .and_then(|b| b.iter().rev().find(|&&c| c != '\u{FE0F}' && c != '\u{FE0E}'));
    let after = raw.get(k + 1);
    before.is_some_and(|&c| is_pictographic(c)) && after.is_some_and(|&c| is_pictographic(c))
}

/// An Arabic or a Thai digit.
pub(crate) fn is_any_digit(c: char) -> bool {
    c.is_ascii_digit() || thai_digit_to_arabic(c).is_some()
}

/// Is the digit at `i` part of an English word or code such as `x265`,
/// `1080p`, `COVID-19` or `H.264`? Such digits are never converted.
pub(crate) fn in_latin_word(chars: &[char], i: usize) -> bool {
    let part = |c: char| {
        c.is_ascii_alphanumeric() || is_any_digit(c) || matches!(c, '-' | '_' | '.' | ':' | '/' | '+')
    };
    let left = chars.get(..i).unwrap_or(&[]).iter().rev().take_while(|&&c| part(c));
    let right = chars.get(i + 1..).unwrap_or(&[]).iter().take_while(|&&c| part(c));
    left.chain(right).any(|c| c.is_ascii_alphabetic())
}

pub(crate) fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' // soft hyphen
            | '\u{200B}' // zero width space
            | '\u{200C}' // zero width non-joiner
            | '\u{200D}' // zero width joiner
            | '\u{2060}' // word joiner
            | '\u{FEFF}' // byte order mark / zero width no-break space
    )
}

/// Space characters that look like an ordinary space but are not one.
pub(crate) fn is_odd_space(c: char) -> bool {
    matches!(
        c,
        '\u{00A0}' // no-break space
            | '\u{2000}'
            ..='\u{200A}' // en quad .. hair space
            | '\u{202F}' // narrow no-break space
            | '\u{205F}' // medium mathematical space
            | '\u{3000}' // ideographic space
    )
}

pub(crate) fn is_double_quote(c: char) -> bool {
    matches!(c, '"' | '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}')
}

pub(crate) fn is_single_quote(c: char) -> bool {
    matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}')
}

pub(crate) fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// Characters after which no space is added before ๆ: line starts, tabs,
/// opening brackets and opening curly quotes, as in `(ๆ)` or `“ๆ”`.
pub(crate) fn opens_phrase(c: char) -> bool {
    is_line_break(c) || matches!(c, '\t' | '(' | '[' | '{' | '\u{201C}' | '\u{2018}')
}

/// Characters before which no space is added after ๆ. Every quotation mark
/// counts, open or close, curly or straight, so the answer does not change
/// when another option later turns a straight quote curly.
pub(crate) fn closes_phrase(c: char) -> bool {
    is_line_break(c)
        || c.is_whitespace()
        || is_double_quote(c)
        || is_single_quote(c)
        || matches!(
            c,
            ')' | ']' | '}' | '.' | ',' | '!' | '?' | ':' | ';' | ELLIPSIS | '\u{0E2F}' // ฯ
        )
}

pub(crate) fn thai_digit_to_arabic(c: char) -> Option<char> {
    if ('\u{0E50}'..='\u{0E59}').contains(&c) {
        char::from_u32(c as u32 - 0x0E50 + '0' as u32)
    } else {
        None
    }
}

pub(crate) fn arabic_digit_to_thai(c: char) -> Option<char> {
    if c.is_ascii_digit() {
        char::from_u32(c as u32 - '0' as u32 + 0x0E50)
    } else {
        None
    }
}

/// An English letter or a digit (Thai digits count too, so the answer does
/// not change when the digit option converts them).
pub(crate) fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || thai_digit_to_arabic(c).is_some()
}
