//! Property-based tests for search keys and `find_all` byte ranges.

use proptest::prelude::*;
use thai_tidy::{
    find_all_with, normalize_with, search_key, search_key_with, Options, SearchOptions,
};

const POOL: &[char] = &[
    'ก', 'น', 'ม', 'อ', 'ฤ', 'เ', 'แ', 'า', 'ำ', '\u{0E34}', '\u{0E35}', '\u{0E38}', '\u{0E48}',
    '\u{0E49}', '\u{0E4D}', 'ๆ', 'ฯ', '๑', '1', 'a', 'B', ' ', ' ', '\u{00A0}', '\u{200B}', '"',
    '\u{201C}', '.', '…', '\u{F70A}', '\u{F88B}',
];

fn is_pdf_code(c: char) -> bool {
    ('\u{F700}'..='\u{F71A}').contains(&c) || ('\u{F884}'..='\u{F89E}').contains(&c)
}

/// A full stop next to a space somewhere in the text: `. . .` may be read
/// as one run there.
fn has_spaced_dot(s: &str) -> bool {
    let v: Vec<char> = s.chars().collect();
    v.windows(2)
        .any(|w| (w[0] == '.' && w[1].is_whitespace()) || (w[0].is_whitespace() && w[1] == '.'))
}

/// The option sets the randomised tests run with: the default, everything
/// off, all opt-in search folds on, and repairs with no style at all.
fn option_sets() -> [SearchOptions; 4] {
    let all = SearchOptions::new();
    [
        all,
        all.same_quotes(false)
            .same_digits(false)
            .ignore_case(false)
            .ignore_yamok_spaces(false)
            .ignore_paiyan_spaces(false)
            .ignore_am_pm_spaces(false),
        all.ignore_tonemarks(true),
        all.repairs(Options::encoding_only()),
    ]
}

fn text(max: usize) -> impl Strategy<Value = String> {
    proptest::collection::vec(proptest::sample::select(POOL), 0..max)
        .prop_map(|v| v.into_iter().collect())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: std::env::var("PROPTEST_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(3000), .. ProptestConfig::default() })]

    /// The key of a key is itself, and repairing the encoding first changes
    /// nothing.
    #[test]
    fn key_is_stable(s in text(30)) {
        let k = search_key(&s);
        prop_assert_eq!(search_key(&k), k.clone());
        let repaired = normalize_with(&s, Options::encoding_only().remove_invisible(true));
        prop_assert_eq!(search_key(&repaired), k);
    }

    /// Every match is a real stretch of the haystack, in order, without
    /// overlaps, and its own key holds the needle's key.
    #[test]
    fn matches_are_real_and_hold_the_needle(s in text(40), n in text(4)) {
        for o in option_sets() {
            let ranges = find_all_with(&s, &n, o);
            let needle = search_key_with(&n, o);
            let mut last_end = 0;
            for r in &ranges {
                prop_assert!(s.is_char_boundary(r.start) && s.is_char_boundary(r.end));
                prop_assert!(r.start >= last_end && r.start < r.end, "{:?}", ranges);
                // Old PDF codes convert only next to Thai text, and `. . .`
                // only as a whole run, so a piece cut out on its own may
                // read differently; such pieces are not compared.
                let piece = &s[r.clone()];
                if !piece.chars().any(is_pdf_code) && !(piece.contains('.') && has_spaced_dot(&s)) {
                    prop_assert!(search_key_with(piece, o).contains(&needle), "{:?} in {:?}: {:?} with {:?}", n, s, piece, o);
                }
                last_end = r.end;
            }
            if needle.is_empty() {
                prop_assert!(ranges.is_empty());
            }
        }
    }

    /// A piece of the fixed text is always found again in the original.
    #[test]
    fn a_piece_of_the_key_is_found(s in text(40), from in 0usize..40, len in 1usize..5) {
        for o in option_sets() {
            let key: Vec<char> = search_key_with(&s, o).chars().collect();
            let start = from.min(key.len());
            let end = (start + len).min(key.len());
            let piece: String = key[start..end].iter().collect();
            if !search_key_with(&piece, o).is_empty() && search_key_with(&piece, o) == piece {
                prop_assert!(!find_all_with(&s, &piece, o).is_empty(), "{:?} not found in {:?} with {:?}", piece, s, o);
            }
        }
    }
}
