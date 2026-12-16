//! Fix common Thai typing and encoding mistakes, and optionally tidy the
//! writing style.
//!
//! **[Try it in your browser](https://sirawitphaopha.github.io/thai-tidy/demo/)**:
//! paste any Thai text and see every repair, with nothing to install.
//!
//! Full guides (with every option, tagged text, search keys, and version
//! history) are included right here in [`guide`] (English) and [`guide_th`]
//! (ไทย).
//!
//! # Part 1: encoding fixes (always on)
//!
//! Thai text that looks correct on screen is often stored in the wrong
//! character order, so search, comparison and sorting fail. These repairs
//! never change how correct text looks:
//!
//! | Mistake | Stored as | Fixed to |
//! | --- | --- | --- |
//! | Two sara e typed instead of sara ae | `เ` `เ` `ม` `่` | `แ` `ม` `่` |
//! | Tone mark before an upper vowel | `ข` `้` `ี` | `ข` `ี` `้` |
//! | Tone mark before a lower vowel | `ป` `่` `ู` | `ป` `ู` `่` |
//! | Sara am before the tone mark | `น` `ำ` `้` | `น` `้` `ำ` |
//! | Sara am built from nikhahit + sara aa | `น` `้` `ํ` `า` | `น` `้` `ำ` |
//! | The same mark typed twice | `ก` `่` `่` | `ก` `่` |
//! | Two different tone marks on one consonant | `ก` `่` `้` | `ก` `้` (the last one wins) |
//! | Old PDF font codes (Windows U+F700 to U+F71A, Mac U+F884 to U+F89E) next to Thai text | `ก` `U+F70A` | `ก` `่` |
//!
//! Only Thai consonant clusters are touched. Latin text, digits, emoji and
//! everything else pass through unchanged.
//!
//! # Part 2: style choices
//!
//! Two style choices are on by default: mai yamok (ๆ) is spaced the Royal
//! Institute way (`เด็ก ๆ ชอบ`), and a space is put between a time and AM
//! or PM (`10:30PM` to `10:30 PM`). Use [`Options::encoding_only`] to turn
//! every style choice off. The rest are off until you turn them on.
//!
//! | Option | What it does |
//! | --- | --- |
//! | [`Options::remove_invisible`] | Removes zero width spaces, joiners and soft hyphens (emoji joiners kept) |
//! | [`Options::drop_orphan_marks`] | Removes vowels and tone marks with no consonant in front |
//! | [`Options::unify_spaces`] | No-break and other odd spaces become a plain space |
//! | [`Options::collapse_spaces`] | Two or more spaces in a row become one |
//! | [`Options::yamok`] | Spacing around ๆ, Royal Institute style (on by default) |
//! | [`Options::ellipsis`] | `...` to `…`, or `…` to `...` |
//! | [`Options::spaced_dots`] | Reads `. . .` as an ellipsis, written in the chosen style |
//! | [`Options::quotes`] | Curly `“ ”` (wrong-way quotes turned around) or straight `"` |
//! | [`Options::tight_quotes`] | Removes spaces just inside quotes: `“ ไป ”` to `“ไป”` |
//! | [`Options::quote_scope`] | Pair quotes within each line (default) or across the whole text |
//! | [`Options::digits`] | Thai digits to Arabic, or Arabic to Thai (never inside `x265`, `COVID-19`, or `10:30 PM`) |
//! | [`Options::space_before_am_pm`] | Puts a space between a clock time and AM or PM (on by default) |
//! | [`Options::trim_trailing_spaces`] | Removes spaces, tabs and odd spaces at line ends and end of text (on in `subtitle`) |
//! | [`Options::paiyan_spacing`] | Spaces `ฯลฯ` and `ฯ` the Royal Institute way (`ฯพณฯ` untouched) |
//!
//! [`Options::novel`] turns on a set that suits Thai fiction manuscripts,
//! and [`Options::subtitle`] turns on a set for subtitles (one line at a
//! time, leaving ellipses, quotes and digits to the team's own style).
//!
//! # Example
//!
//! ```
//! use thai_tidy::{normalize, normalize_with, Options};
//!
//! assert_eq!(normalize("เเม่"), "แม่");
//! assert_eq!(normalize("Hello น้ำ"), "Hello น้ำ"); // already correct: unchanged
//! assert_eq!(normalize("เด็กๆชอบ"), "เด็ก ๆ ชอบ"); // ๆ spaced by default
//!
//! let novel = Options::novel();
//! assert_eq!(
//!     normalize_with("\" ไปๆ มาๆ... \"  เขาว่า", novel),
//!     "“ไป ๆ มา ๆ…” เขาว่า"
//! );
//! ```
//!
//! # Text with tags
//!
//! The crate knows nothing about tags of any file type: it only sees the
//! text a person sees. A program that shows formatted text (a subtitle
//! editor, a Markdown or HTML viewer) hides its own tags, passes the visible
//! text as the pieces between the tags to [`normalize_pieces`], and puts the
//! tags back between the pieces it gets back.
//!
//! # Three warning levels
//!
//! Every repair has a [`Level`]: [`Level::Sure`] fixed for certain,
//! [`Level::Check`] fixed but worth a look (a guess, or a tag that moved),
//! [`Level::Unfixed`] wrong but left as it is (a tone mark with no
//! consonant in front of it).
//!
//! # Features
//!
//! The crate is `no_std` (it needs `alloc`). Turn on the `serde` feature to
//! save and load [`Options`] and [`Fix`] with serde.
//!
//! # What is deliberately not fixed
//!
//! A leading vowel (เ แ โ ใ ไ) typed after its consonant cannot be moved
//! back safely: `ชาวโลก` legitimately has a consonant followed by `โ`, and
//! telling the two cases apart needs a dictionary. Misspelled words are not
//! fixed either. This crate leaves such text alone rather than risk breaking
//! correct words.
//!
//! An English `'` that starts a word, such as `'cause` or `'90s`, cannot be
//! told apart from an opening single quote, and is treated as one only when
//! another single quote follows on the line (otherwise it is left as typed).


#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

// What the caller sees: settings, the repair report, writing styles.
mod changes;
mod options;
mod pieces;
mod report;
mod search;
mod style;

// How the text is read and fixed.
mod engine;
mod glyphs;
mod old_pdf;
mod syllable;

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use engine::{needs_work, process};

pub use changes::{normalize_changes, Change};
pub use options::Options;
pub use pieces::{normalize_pieces, normalize_pieces_changes};
pub use report::{Fix, FixKind, Level};
pub use search::{find_all, find_all_with, search_key, search_key_with, SearchOptions};
pub use style::{Digits, Ellipsis, QuoteScope, Quotes, Yamok};

/// Fix Thai encoding mistakes and space mai yamok (ๆ) the Royal Institute
/// way, using [`Options::new`].
///
/// Returns the input unchanged (borrowed, no copy) when nothing needed fixing.
///
/// ```
/// use thai_tidy::normalize;
/// // น + ำ + ้ (sara am typed first)  ->  น + ้ + ำ
/// assert_eq!(normalize("\u{0E19}\u{0E33}\u{0E49}"), "\u{0E19}\u{0E49}\u{0E33}");
/// ```
#[must_use]
pub fn normalize(text: &str) -> Cow<'_, str> {
    normalize_with(text, Options::new())
}

/// Fix Thai encoding mistakes and apply the style choices in `options`.
///
/// ```
/// use thai_tidy::{normalize_with, Options, Quotes};
/// let opts = Options::new().quotes(Quotes::Curly);
/// assert_eq!(normalize_with("เขาว่า\"ไป\"", opts), "เขาว่า“ไป”");
/// ```
#[must_use]
pub fn normalize_with(text: &str, options: Options) -> Cow<'_, str> {
    if !needs_work(text, options) {
        return Cow::Borrowed(text);
    }
    let out = process(text, options, None, None, None);
    if out == text {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(out)
    }
}

/// Fix the text and list every repair that was made, in the order the
/// repairs appear in the text.
///
/// Useful for showing the user what changed, for example in a subtitle
/// checker. Problems that could not be fixed safely (see [`Level::Unfixed`])
/// are listed too, while the text stays as it is.
///
/// ```
/// use thai_tidy::{normalize_report, FixKind, Options};
/// let (fixed, fixes) = normalize_report("เเม่", Options::new());
/// assert_eq!(fixed, "แม่");
/// assert_eq!(fixes[0].kind, FixKind::DoubleSaraE);
/// assert_eq!(fixes[0].char_index, 0);
/// ```
#[must_use]
pub fn normalize_report(text: &str, options: Options) -> (String, Vec<Fix>) {
    let mut fixes = Vec::new();
    let out = process(text, options, Some(&mut fixes), None, None);
    fixes.sort_by_key(|f| f.byte_index);
    (out, fixes)
}

/// `true` when [`normalize`] would leave the text exactly as it is.
///
/// ```
/// use thai_tidy::is_normalized;
/// assert!(is_normalized("แม่น้ำ"));
/// assert!(!is_normalized("เเม่"));
/// assert!(!is_normalized("เด็กๆ")); // ๆ is spaced by default
/// ```
#[must_use]
pub fn is_normalized(text: &str) -> bool {
    is_normalized_with(text, Options::new())
}

/// `true` when [`normalize_with`] would leave the text exactly as it is.
#[must_use]
pub fn is_normalized_with(text: &str, options: Options) -> bool {
    matches!(normalize_with(text, options), Cow::Borrowed(_))
}

/// The full English guide (embedded from `GUIDE.md`). Every code example runs
/// as a doctest whenever `cargo test` runs, so the guide cannot drift away
/// from the code.
#[cfg(any(doc, doctest))]
#[doc = include_str!("../GUIDE.md")]
pub mod guide {}

/// The full Thai guide (embedded from `GUIDE.th.md`). Every code example runs
/// as a doctest whenever `cargo test` runs.
#[cfg(any(doc, doctest))]
#[doc = include_str!("../GUIDE.th.md")]
pub mod guide_th {}
