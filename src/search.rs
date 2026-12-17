//! Search keys: one form of a text for searching and comparing, so that text
//! typed with the wrong codes is still found.

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

use crate::engine::process;
use crate::glyphs::{is_double_quote, is_invisible, is_single_quote, thai_digit_to_arabic, YAMOK};
use crate::style::Ellipsis;
use crate::Options;

/// What counts as the same when searching: the options of [`search_key_with`]
/// and [`find_all_with`].
///
/// A key is made in two steps. First the text is repaired with
/// [`SearchOptions::repairs`], an [`Options`] like any other. Then, one
/// character at a time and whatever its neighbours, the folds that are on
/// are applied. [`SearchOptions::new`] (what [`search_key`] and [`find_all`]
/// use) has everything on; turn off what should stay apart.
///
/// ```
/// use thai_tidy::{search_key, search_key_with, SearchOptions};
/// // by default Thai and Arabic digits meet
/// assert_eq!(search_key("ตอนที่ ๑๒"), search_key("ตอนที่ 12"));
/// // keep them apart
/// let apart = SearchOptions::new().same_digits(false);
/// assert_ne!(search_key_with("ตอนที่ ๑๒", apart), search_key_with("ตอนที่ 12", apart));
/// ```
///
/// Repairs that look at neighbours (an inch mark after a number, quotes that
/// pair up) can give the same character different keys in different places,
/// so a needle may miss text it would match elsewhere. The default repairs
/// leave the quote and digit rules out (the folds below do that work without
/// the risk) and keep one such rule on purpose: `. . .` reads as an
/// ellipsis, so `...` finds it, while a needle of only part of the run
/// (`. .`) does not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
#[non_exhaustive]
pub struct SearchOptions {
    /// The repairs made first. Default: every encoding fix, invisible
    /// characters removed, spaces made plain and single, `…` written as
    /// three dots, and `. . .` read as an ellipsis.
    pub repairs: Options,
    /// Every double quote becomes `"` and every single quote `'`. Default on.
    pub same_quotes: bool,
    /// Every Thai digit becomes an Arabic one. Default on.
    pub same_digits: bool,
    /// Upper and lower case meet. Default on.
    pub ignore_case: bool,
    /// Spaces next to mai yamok (ๆ) are dropped, so `เด็กๆ` and `เด็ก ๆ`
    /// meet. Default on.
    pub ignore_yamok_spaces: bool,
}

impl SearchOptions {
    /// Everything on, as described on each field.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            repairs: Options::encoding_only()
                .remove_invisible(true)
                .unify_spaces(true)
                .collapse_spaces(true)
                .ellipsis(Ellipsis::Dots)
                .spaced_dots(true),
            same_quotes: true,
            same_digits: true,
            ignore_case: true,
            ignore_yamok_spaces: true,
        }
    }

    /// Choose the repairs made before the folds.
    #[must_use]
    pub const fn repairs(mut self, repairs: Options) -> Self {
        self.repairs = repairs;
        self
    }

    /// Make all double quotes one and all single quotes one, or not.
    #[must_use]
    pub const fn same_quotes(mut self, on: bool) -> Self {
        self.same_quotes = on;
        self
    }

    /// Make Thai digits meet Arabic ones, or not.
    #[must_use]
    pub const fn same_digits(mut self, on: bool) -> Self {
        self.same_digits = on;
        self
    }

    /// Make upper and lower case meet, or not.
    #[must_use]
    pub const fn ignore_case(mut self, on: bool) -> Self {
        self.ignore_case = on;
        self
    }

    /// Drop spaces next to mai yamok (ๆ), or not.
    #[must_use]
    pub const fn ignore_yamok_spaces(mut self, on: bool) -> Self {
        self.ignore_yamok_spaces = on;
        self
    }
}

impl Default for SearchOptions {
    /// Same as [`SearchOptions::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// One character of the key, the same wherever it stands.
fn key_char(c: char, o: SearchOptions) -> char {
    if o.same_quotes && is_double_quote(c) {
        '"'
    } else if o.same_quotes && is_single_quote(c) {
        '\''
    } else if o.same_digits {
        thai_digit_to_arabic(c).unwrap_or(c)
    } else {
        c
    }
}

/// The key, with the input character each key character came from.
fn key_with_origin(text: &str, o: SearchOptions) -> (Vec<char>, Vec<usize>) {
    let mut origin = Vec::new();
    let fixed = process(text, o.repairs, None, None, Some(&mut origin));
    let all: Vec<(char, usize)> = fixed.chars().zip(origin).collect();
    let mut chars = Vec::with_capacity(all.len());
    let mut from = Vec::with_capacity(all.len());
    for (k, &(c, src)) in all.iter().enumerate() {
        if o.ignore_yamok_spaces && c == ' ' {
            let next_is_yamok = all
                .get(k + 1..)
                .and_then(|rest| rest.iter().find(|&&(n, _)| n != ' '))
                .is_some_and(|&(n, _)| n == YAMOK);
            if chars.last() == Some(&YAMOK) || next_is_yamok {
                continue;
            }
        }
        let c = key_char(c, o);
        if o.ignore_case {
            for lower in c.to_lowercase() {
                chars.push(lower);
                from.push(src);
            }
        } else {
            chars.push(c);
            from.push(src);
        }
    }
    (chars, from)
}

/// One form of `text` for searching and comparing, never for showing.
///
/// Two texts that look the same on screen get the same key even when their
/// characters differ underneath: `เเ` typed for `แ`, marks in the wrong order,
/// invisible characters, odd or repeated spaces, `เด็กๆ` or `เด็ก ๆ`, Thai or
/// Arabic digits, curly or straight quotes, `…`, `...` or `. . .`, upper or
/// lower case. To choose what counts as the same, use [`search_key_with`].
///
/// ```
/// use thai_tidy::search_key;
/// assert_eq!(search_key("เเม่"), search_key("แม่"));            // two sara e for sara ae
/// assert_eq!(search_key("น\u{0E33}\u{0E49}"), search_key("น้ำ")); // sara am typed first
/// assert_eq!(search_key("ตอนที่ ๑๒"), search_key("ตอนที่ 12"));
/// assert_eq!(search_key("ไปนอน. . ."), search_key("ไปนอน…"));
/// assert_eq!(search_key("Shin  GODZILLA"), "shin godzilla");
/// ```
#[must_use]
pub fn search_key(text: &str) -> String {
    search_key_with(text, SearchOptions::new())
}

/// [`search_key`] with your own idea of what counts as the same.
#[must_use]
pub fn search_key_with(text: &str, options: SearchOptions) -> String {
    key_with_origin(text, options).0.into_iter().collect()
}

/// Find `needle` in `haystack` by their search keys (see [`search_key`]), and
/// return where each match sits in `haystack` itself, as byte ranges, in
/// order and without overlaps.
///
/// A search for `แม่` also finds `เเม่` typed with two sara e (เ), and each
/// range covers the text as it was typed, so `&haystack[range]` is the part
/// to highlight. An empty needle finds nothing. To choose what counts as the
/// same, use [`find_all_with`].
///
/// ```
/// use thai_tidy::find_all;
/// let text = "ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
/// let found: Vec<&str> = find_all(text, "แม่").into_iter().map(|r| &text[r]).collect();
/// assert_eq!(found, ["เเม่", "แม่"]);
/// ```
#[must_use]
pub fn find_all(haystack: &str, needle: &str) -> Vec<Range<usize>> {
    find_all_with(haystack, needle, SearchOptions::new())
}

/// Longest proper prefix-suffix lengths for linear-time KMP matching.
fn kmp_lps(needle: &[char]) -> Vec<usize> {
    let mut lps = alloc::vec![0; needle.len()];
    let mut len = 0;
    let mut i = 1;
    while let Some(&ch) = needle.get(i) {
        if needle.get(len) == Some(&ch) {
            len += 1;
            if let Some(slot) = lps.get_mut(i) {
                *slot = len;
            }
            i += 1;
        } else if len > 0 {
            len = lps.get(len - 1).copied().unwrap_or(0);
        } else {
            i += 1;
        }
    }
    lps
}

/// [`find_all`] with your own idea of what counts as the same.
///
/// ```
/// use thai_tidy::{find_all_with, SearchOptions};
/// let text = "Shin GODZILLA, shin godzilla";
/// let exact = SearchOptions::new().ignore_case(false);
/// let found: Vec<&str> = find_all_with(text, "shin", exact).into_iter().map(|r| &text[r]).collect();
/// assert_eq!(found, ["shin"]);
/// ```
#[must_use]
pub fn find_all_with(haystack: &str, needle: &str, options: SearchOptions) -> Vec<Range<usize>> {
    let needle_key: Vec<char> = key_with_origin(needle, options).0;
    if needle_key.is_empty() {
        return Vec::new();
    }
    let (key, from) = key_with_origin(haystack, options);
    let typed: Vec<(usize, char)> = haystack.char_indices().collect();
    let char_count = typed.len();
    let byte_at = |k: usize| typed.get(k).map_or(haystack.len(), |&(b, _)| b);
    // Typed characters that gave no key character of their own were folded
    // into the one before them (the second เ of เเ, marks moved inside a
    // syllable, a mark that lost to another, the rest of `. . .`).
    let mut has_own = alloc::vec![false; char_count];
    for &o in &from {
        if let Some(h) = has_own.get_mut(o) {
            *h = true;
        }
    }
    let folded = |k: usize| {
        typed
            .get(k)
            .is_some_and(|&(_, c)| !c.is_whitespace() && !is_invisible(c))
            && has_own.get(k) == Some(&false)
    };
    // Invisible characters, and spaces that gave no key character, are
    // crossed only on the way to a folded character.
    let crossable = |k: usize| {
        typed.get(k).is_some_and(|&(_, c)| {
            is_invisible(c) || (c.is_whitespace() && has_own.get(k) == Some(&false))
        })
    };

    let lps = kmp_lps(&needle_key);
    let mut found: Vec<Range<usize>> = Vec::new();
    let mut prev_stop = 0;
    let mut matched = 0;
    for (k, &ch) in key.iter().enumerate() {
        while matched > 0 && needle_key.get(matched) != Some(&ch) {
            matched = lps.get(matched - 1).copied().unwrap_or(0);
        }
        if needle_key.get(matched) == Some(&ch) {
            matched += 1;
        }
        if matched < needle_key.len() {
            continue;
        }
        let end = k + 1;
        let i = end - needle_key.len();
        matched = 0;
        // The match covers every typed character its key characters came
        // from, plus the folded ones after it.
        let first = from.get(i).copied().unwrap_or(0);
        let last = from
            .get(i..end)
            .and_then(|s| s.iter().max())
            .copied()
            .unwrap_or(first);
        let mut stop = (last + 1).min(char_count);
        let mut j = stop;
        while folded(j) || crossable(j) {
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
    }
    found
}
