//! Search keys: one form of a text for searching and comparing, so that text
//! typed with the wrong codes is still found.

mod find;

use alloc::string::String;
use alloc::vec::Vec;

use crate::engine::process;
use crate::glyphs::{is_double_quote, is_single_quote, thai_digit_to_arabic, PAIYAN, YAMOK};
use crate::style::Ellipsis;
use crate::Options;

pub use find::{find_all, find_all_with};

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
    /// Spaces next to paiyan (ฯ and ฯลฯ) are dropped, so `ขนมฯลฯมากมาย` meets
    /// `ขนม ฯลฯ มากมาย` and `กรุงเทพฯ` meets `กรุงเทพ ฯ`. Default on.
    pub ignore_paiyan_spaces: bool,
    /// Normalise the space before AM/PM on clock times so `10:30PM` meets
    /// `10:30 PM` (and `9am` meets `9 AM`). Default on.
    pub ignore_am_pm_spaces: bool,
    /// Drop Thai tone marks (`่`, `้`, `๊`, `๋`) so `ว่ากล่าว` meets `วากล่าว`
    /// and `แม่น้ำ` meets `แมนำ`. Default off.
    pub ignore_tonemarks: bool,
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
            ignore_paiyan_spaces: true,
            ignore_am_pm_spaces: true,
            ignore_tonemarks: false,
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

    /// Drop spaces next to paiyan (ฯ and ฯลฯ), or not.
    #[must_use]
    pub const fn ignore_paiyan_spaces(mut self, on: bool) -> Self {
        self.ignore_paiyan_spaces = on;
        self
    }

    /// Normalise the space before AM/PM on clock times, or not.
    #[must_use]
    pub const fn ignore_am_pm_spaces(mut self, on: bool) -> Self {
        self.ignore_am_pm_spaces = on;
        self
    }

    /// Drop Thai tone marks (`่`, `้`, `๊`, `๋`) when building the key, or not.
    #[must_use]
    pub const fn ignore_tonemarks(mut self, on: bool) -> Self {
        self.ignore_tonemarks = on;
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
    let repairs = if o.ignore_am_pm_spaces {
        o.repairs.space_before_am_pm(true)
    } else {
        o.repairs
    };
    let fixed = process(text, repairs, None, None, Some(&mut origin));
    let all: Vec<(char, usize)> = fixed.chars().zip(origin).collect();
    let mut chars = Vec::with_capacity(all.len());
    let mut from = Vec::with_capacity(all.len());
    for (k, &(c, src)) in all.iter().enumerate() {
        if o.ignore_tonemarks && matches!(c, '\u{0E48}'..='\u{0E4B}') {
            continue;
        }
        if c == ' ' && (o.ignore_yamok_spaces || o.ignore_paiyan_spaces) {
            let next_non_space = all
                .get(k + 1..)
                .and_then(|rest| rest.iter().find(|&&(n, _)| n != ' '))
                .map(|&(n, _)| n);
            let skip_yamok = o.ignore_yamok_spaces
                && (chars.last() == Some(&YAMOK) || next_non_space == Some(YAMOK));
            let skip_paiyan = o.ignore_paiyan_spaces
                && (chars.last() == Some(&PAIYAN) || next_non_space == Some(PAIYAN));
            if skip_yamok || skip_paiyan {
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
