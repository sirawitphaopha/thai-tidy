//! What kind of character this is (a space, a quote, a digit, an emoji),
//! and rules that look at the characters around it.

use crate::Options;

pub(crate) const YAMOK: char = '\u{0E46}';
pub(crate) const PAIYAN: char = '\u{0E2F}';
pub(crate) const ELLIPSIS: char = '\u{2026}';
pub(crate) const ZWJ: char = '\u{200D}';

/// Emoji and other pictographs, roughly the blocks that zero width joiner
/// sequences are built from (people, flags, hearts, symbols, skin tones,
/// arrows).
pub(crate) fn is_pictographic(c: char) -> bool {
    matches!(
        c as u32,
        0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2300..=0x23FF | 0x2B00..=0x2BFF | 0x2190..=0x21FF
    )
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
pub(crate) fn in_latin_word(chars: &[char], i: usize, o: Options) -> bool {
    let left = (0..i).rev().take_while(|&k| is_code_part_at(chars, k, o));
    let right = (i + 1..chars.len()).take_while(|&k| is_code_part_at(chars, k, o));
    left.chain(right)
        .any(|k| chars.get(k).is_some_and(char::is_ascii_alphabetic))
        || time_before_am_pm(chars, i, o)
}

/// Characters that hold an English word or code together.
fn is_code_part(c: char) -> bool {
    c.is_ascii_alphanumeric() || is_any_digit(c) || matches!(c, '-' | '_' | '.' | ':' | '/' | '+')
}

/// Is the character at `k` part of a run of 3 or more dots (`...`), or of a
/// spaced-dot ellipsis (`. . .`) when `o.spaced_dots` is on, which is an
/// ellipsis (a word boundary) rather than a decimal point or code separator?
fn is_ellipsis_dot(chars: &[char], k: usize, o: Options) -> bool {
    if chars.get(k) != Some(&'.') {
        return false;
    }
    let left = chars.get(..k).unwrap_or(&[]).iter().rev().take_while(|&&c| c == '.').count();
    let right = chars.get(k + 1..).unwrap_or(&[]).iter().take_while(|&&c| c == '.').count();
    if left + 1 + right >= 3 {
        return true;
    }
    if !o.spaced_dots || left > 0 || right > 0 {
        return false;
    }
    is_spaced_ellipsis_dot(chars, k, o)
}

/// Is the single dot at `k` part of a spaced-dot ellipsis (`. . .`, 3 or more
/// dots separated by spaces matching the `spaced_dots` rules)?
fn is_spaced_ellipsis_dot(chars: &[char], k: usize, o: Options) -> bool {
    let gap_char = |c: char| c == ' ' || (o.unify_spaces && is_odd_space(c));
    let gap_ok = |g: usize| g == 1 || (g > 1 && o.collapse_spaces);
    let mut dots = 1usize;

    let mut first = k;
    loop {
        let gap = chars
            .get(..first)
            .unwrap_or(&[])
            .iter()
            .rev()
            .take_while(|&&c| gap_char(c))
            .count();
        if !gap_ok(gap) {
            break;
        }
        let Some(prev_dot) = first.checked_sub(gap + 1) else {
            break;
        };
        if chars.get(prev_dot) != Some(&'.') {
            break;
        }
        first = prev_dot;
        dots += 1;
    }
    if first > 0 && chars.get(first - 1) == Some(&'.') {
        return false;
    }

    let mut last = k;
    loop {
        let gap = chars
            .get(last + 1..)
            .unwrap_or(&[])
            .iter()
            .take_while(|&&c| gap_char(c))
            .count();
        if !gap_ok(gap) {
            break;
        }
        let next_dot = last + 1 + gap;
        if chars.get(next_dot) != Some(&'.') {
            break;
        }
        last = next_dot;
        dots += 1;
    }
    if chars.get(last + 1) == Some(&'.') {
        return false;
    }

    dots >= 3
}

/// Is the character at `k` part of an English word, code, or clock time
/// (treating `...` and spaced-dot runs as a boundary, like `…`)?
fn is_code_part_at(chars: &[char], k: usize, o: Options) -> bool {
    chars.get(k).is_some_and(|&c| is_code_part(c) && !is_ellipsis_dot(chars, k, o))
}

/// How many characters the AM or PM at `i` takes: `am` `pm` `a.m.` `p.m.`
/// (`a.m` too), all lower case or all upper case (`Am` is more likely a
/// word), with no letter or digit right after.
pub(crate) fn am_pm_len(chars: &[char], i: usize) -> Option<usize> {
    let at = |k: usize| chars.get(k).copied().unwrap_or('\0');
    let first = at(i);
    let m = if first.is_ascii_uppercase() { 'M' } else { 'm' };
    if !matches!(first, 'a' | 'p' | 'A' | 'P') {
        return None;
    }
    let len = if at(i + 1) == m {
        2
    } else if at(i + 1) == '.' && at(i + 2) == m {
        if at(i + 3) == '.' { 4 } else { 3 }
    } else {
        return None;
    };
    (!at(i + len).is_ascii_alphanumeric()).then_some(len)
}

/// Numeric value of an Arabic or Thai digit.
fn digit_value(c: char) -> Option<u32> {
    if c.is_ascii_digit() {
        Some(c as u32 - '0' as u32)
    } else if ('\u{0E50}'..='\u{0E59}').contains(&c) {
        Some(c as u32 - 0x0E50)
    } else {
        None
    }
}

/// Parse two digits at `s[i..i + 2]` into a value.
fn two_digits(s: &[char], i: usize) -> Option<u32> {
    let a = digit_value(*s.get(i)?)?;
    let b = digit_value(*s.get(i + 1)?)?;
    Some(a * 10 + b)
}

/// Does `s` look like a clock time: 1 or 2 digit hour (0 to 23), optionally
/// followed by `:` or `.` and 2-digit minutes (00 to 59), optionally followed
/// by the same separator and 2-digit seconds (00 to 59)?
fn is_clock_time(s: &[char]) -> bool {
    let hour_len = s.iter().take_while(|&&c| is_any_digit(c)).count();
    let hour = match hour_len {
        1 => digit_value(s[0]),
        2 => two_digits(s, 0),
        _ => None,
    };
    if !hour.is_some_and(|h| h <= 23) {
        return false;
    }
    let Some(&sep) = s.get(hour_len) else {
        return true;
    };
    if !matches!(sep, ':' | '.') {
        return false;
    }
    let min_at = hour_len + 1;
    if !two_digits(s, min_at).is_some_and(|m| m <= 59) {
        return false;
    }
    let after_min = min_at + 2;
    let Some(&sep2) = s.get(after_min) else {
        return true;
    };
    if sep2 != sep {
        return false;
    }
    let sec_at = after_min + 1;
    after_min + 3 == s.len() && two_digits(s, sec_at).is_some_and(|sec| sec <= 59)
}

/// Is the digit at `i` part of a time followed by spaces and AM or PM, as
/// in `10:30 PM`? The time belongs to the English words after it.
fn time_before_am_pm(chars: &[char], i: usize, o: Options) -> bool {
    let start = i - (0..i).rev().take_while(|&k| is_code_part_at(chars, k, o)).count();
    let end = i + 1 + (i + 1..chars.len()).take_while(|&k| is_code_part_at(chars, k, o)).count();
    let Some(token) = chars.get(start..end) else {
        return false;
    };
    if !is_clock_time(token) {
        return false;
    }
    let spaces = chars
        .get(end..)
        .unwrap_or(&[])
        .iter()
        .take_while(|&&c| c == ' ' || is_odd_space(c))
        .count();
    spaces > 0 && am_pm_len(chars, end + spaces).is_some()
}

/// Is the AM or PM at `i` written right after a clock time, as in `10:30PM`?
/// Only a real clock time counts, so codes such as `x265pm` and plain numbers
/// such as `1000pm` are left alone. Returns how many characters the AM or PM
/// takes.
pub(crate) fn am_pm_after_time(chars: &[char], i: usize, o: Options) -> Option<usize> {
    let before = chars.get(..i).unwrap_or(&[]);
    let time = (0..before.len())
        .rev()
        .take_while(|&k| {
            before
                .get(k)
                .is_some_and(|&c| (is_any_digit(c) || c == ':' || c == '.') && !is_ellipsis_dot(chars, k, o))
        })
        .count();
    let joined_to_code = i.checked_sub(time + 1).is_some_and(|k| is_code_part_at(chars, k, o));
    let token = before.get(i - time..i)?;
    if joined_to_code || !is_clock_time(token) {
        return None;
    }
    am_pm_len(chars, i)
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
/// opening brackets and opening curly quotes, as in `(ๆ)`, `「ๆ」` or `“ๆ”`.
pub(crate) fn opens_phrase(c: char) -> bool {
    is_line_break(c)
        || matches!(
            c,
            '\t' | '(' | '[' | '{' | '\u{201C}' | '\u{2018}' | '「' | '『' | '【' | '《' | '〈'
        )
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
            ')' | ']'
                | '}'
                | '.'
                | ','
                | '!'
                | '?'
                | ':'
                | ';'
                | ELLIPSIS
                | '\u{0E2F}' // ฯ
                | '」'
                | '』'
                | '】'
                | '》'
                | '〉'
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
