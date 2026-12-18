//! Linear-time KMP matching on search keys, mapped back to byte ranges in the
//! original haystack.

use alloc::vec::Vec;
use core::ops::Range;

use crate::glyphs::is_invisible;

use super::{key_with_origin, SearchOptions};

/// Find `needle` in `haystack` by their search keys (see [`super::search_key`]), and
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
