//! Search keys: one form of a text for searching and comparing, so that text
//! typed with the wrong codes is still found.

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

use crate::engine::process;
use crate::glyphs::{is_double_quote, is_invisible, is_single_quote, thai_digit_to_arabic, YAMOK};
use crate::style::Ellipsis;
use crate::Options;

/// The repairs a search key makes: every encoding fix, invisible characters
/// removed, spaces made plain and single, three-dot ellipses. Afterwards,
/// one character at a time and whatever its neighbours: every double quote
/// becomes `"`, every single quote `'`, every Thai digit an Arabic one, and
/// spaces next to mai yamok (ๆ) are dropped, so `เด็กๆ` and `เด็ก ๆ` meet.
/// (The style rules that look at neighbours, such as an inch mark after a
/// number, would give the same character different keys in different
/// places, so they are not used here.)
const KEY: Options = Options::encoding_only()
    .remove_invisible(true)
    .unify_spaces(true)
    .collapse_spaces(true)
    .ellipsis(Ellipsis::Dots);

/// One character of the key, the same wherever it stands.
fn key_char(c: char) -> char {
    if is_double_quote(c) {
        '"'
    } else if is_single_quote(c) {
        '\''
    } else {
        thai_digit_to_arabic(c).unwrap_or(c)
    }
}

/// The fixed text in lower case, with the input character each key character
/// came from.
fn key_with_origin(text: &str) -> (Vec<char>, Vec<usize>) {
    let mut origin = Vec::new();
    let fixed = process(text, KEY, None, None, Some(&mut origin));
    let all: Vec<(char, usize)> = fixed.chars().zip(origin).collect();
    let mut chars = Vec::with_capacity(all.len());
    let mut from = Vec::with_capacity(all.len());
    for (k, &(c, o)) in all.iter().enumerate() {
        // After collapsing, at most one space sits on each side of ๆ.
        let next_is_yamok = all.get(k + 1).is_some_and(|&(n, _)| n == YAMOK);
        if c == ' ' && (chars.last() == Some(&YAMOK) || next_is_yamok) {
            continue;
        }
        for lower in key_char(c).to_lowercase() {
            chars.push(lower);
            from.push(o);
        }
    }
    (chars, from)
}

/// One form of `text` for searching and comparing, never for showing.
///
/// Two texts that look the same on screen get the same key even when their
/// characters differ underneath: `เเ` typed for `แ`, marks in the wrong order,
/// invisible characters, odd or repeated spaces, `เด็กๆ` or `เด็ก ๆ`, Thai or
/// Arabic digits,
/// curly or straight quotes, `…` or `...`, upper or lower case.
///
/// ```
/// use thai_tidy::search_key;
/// assert_eq!(search_key("เเม่"), search_key("แม่"));            // two sara e for sara ae
/// assert_eq!(search_key("น\u{0E33}\u{0E49}"), search_key("น้ำ")); // sara am typed first
/// assert_eq!(search_key("ตอนที่ ๑๒"), search_key("ตอนที่ 12"));
/// assert_eq!(search_key("Shin  GODZILLA"), "shin godzilla");
/// ```
pub fn search_key(text: &str) -> String {
    key_with_origin(text).0.into_iter().collect()
}

/// Find `needle` in `haystack` by their search keys (see [`search_key`]), and
/// return where each match sits in `haystack` itself, as byte ranges, in
/// order and without overlaps.
///
/// A search for `แม่` also finds `เเม่` typed with two sara e (เ), and each
/// range covers the text as it was typed, so `&haystack[range]` is the part
/// to highlight. An empty needle finds nothing.
///
/// ```
/// use thai_tidy::find_all;
/// let text = "ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
/// let found: Vec<&str> = find_all(text, "แม่").into_iter().map(|r| &text[r]).collect();
/// assert_eq!(found, ["เเม่", "แม่"]);
/// ```
pub fn find_all(haystack: &str, needle: &str) -> Vec<Range<usize>> {
    let needle_key: Vec<char> = key_with_origin(needle).0;
    if needle_key.is_empty() {
        return Vec::new();
    }
    let (key, from) = key_with_origin(haystack);
    let typed: Vec<(usize, char)> = haystack.char_indices().collect();
    let char_count = typed.len();
    let byte_at = |k: usize| typed.get(k).map_or(haystack.len(), |&(b, _)| b);
    // Typed characters that gave no key character of their own were folded
    // into the one before them (the second เ of เเ, marks moved inside a
    // syllable, a mark that lost to another).
    let mut has_own = alloc::vec![false; char_count];
    for &o in &from {
        if let Some(h) = has_own.get_mut(o) {
            *h = true;
        }
    }
    let folded = |k: usize| {
        typed.get(k).is_some_and(|&(_, c)| !c.is_whitespace() && !is_invisible(c))
            && has_own.get(k) == Some(&false)
    };
    let is_invisible_at = |k: usize| typed.get(k).is_some_and(|&(_, c)| is_invisible(c));

    let mut found: Vec<Range<usize>> = Vec::new();
    let mut prev_stop = 0;
    let mut i = 0;
    while i + needle_key.len() <= key.len() {
        let end = i + needle_key.len();
        if key.get(i..end) != Some(needle_key.as_slice()) {
            i += 1;
            continue;
        }
        // The match covers every typed character its key characters came
        // from, plus the folded ones after it. Spaces are never taken;
        // invisible characters only when a folded one follows them.
        let first = from.get(i).copied().unwrap_or(0);
        let last = from.get(i..end).and_then(|s| s.iter().max()).copied().unwrap_or(first);
        let mut stop = (last + 1).min(char_count);
        let mut j = stop;
        while folded(j) || is_invisible_at(j) {
            j += 1;
            if folded(j - 1) {
                stop = j;
            }
        }
        // One typed character can give several key characters (… gives
        // three dots): a match that lands on typed text already found joins
        // the previous range, so every range still holds the needle.
        match found.last_mut() {
            Some(prev) if first < prev_stop => {
                prev.end = prev.end.max(byte_at(stop));
                prev_stop = prev_stop.max(stop);
            }
            _ => {
                found.push(byte_at(first)..byte_at(stop));
                prev_stop = stop;
            }
        }
        i = end;
    }
    found
}
