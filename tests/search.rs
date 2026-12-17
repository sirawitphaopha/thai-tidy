//! Search keys and finding text by them.

use proptest::prelude::*;
use thai_tidy::{
    find_all, find_all_with, normalize_with, search_key, search_key_with, Ellipsis, Options,
    SearchOptions,
};

fn found<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    find_all(text, needle)
        .into_iter()
        .map(|r| &text[r])
        .collect()
}

// ---- search_key ----------------------------------------------------------------

#[test]
fn texts_that_look_the_same_get_the_same_key() {
    let pairs = [
        ("เเม่", "แม่"),                              // two sara e for sara ae
        ("น\u{0E33}\u{0E49}", "น\u{0E49}\u{0E33}"), // sara am typed before mai tho
        ("ก\u{0E48}\u{0E34}", "ก\u{0E34}\u{0E48}"), // tone mark before the vowel
        ("ท\u{0E4D}\u{0E32}งาน", "ทำงาน"),          // nikhahit + sara aa
        ("แม่\u{200B}น้ำ", "แม่น้ำ"),                   // zero width space
        ("ชื่อ\u{00A0}  เรื่อง", "ชื่อ เรื่อง"),            // no-break and repeated spaces
        ("ตอนที่ ๑๒", "ตอนที่ 12"),                     // Thai digits
        ("“ไป”", "\"ไป\""),                         // curly quotes
        ("รอก่อน…", "รอก่อน..."),                     // ellipsis
        ("Shin GODZILLA", "shin godzilla"),         // case
    ];
    for (a, b) in pairs {
        assert_eq!(search_key(a), search_key(b), "{a:?} vs {b:?}");
    }
}

#[test]
fn different_words_keep_different_keys() {
    assert_ne!(search_key("ไม่"), search_key("ไม้"));
    assert_ne!(search_key("แม่"), search_key("แม"));
    assert_ne!(search_key("ข้าว"), search_key("ขาว"));
}

#[test]
fn key_of_clean_lower_case_text_is_the_text() {
    for s in ["แม่น้ำ", "shin godzilla 2016", "ภาษาไทยๆ"] {
        assert_eq!(search_key(s), s);
    }
}

#[test]
fn mai_yamok_spaced_either_way_gets_one_key() {
    assert_eq!(search_key("เด็กๆชอบ"), search_key("เด็ก ๆ ชอบ"));
    assert_eq!(found("เด็ก ๆ ชอบเล่น", "เด็กๆ"), ["เด็ก ๆ"]);
    assert_eq!(found("เด็กๆชอบเล่น", "เด็ก ๆ ชอบ"), ["เด็กๆชอบ"]);
}

// ---- find_all --------------------------------------------------------------------

#[test]
fn finds_text_typed_with_the_wrong_codes() {
    let text = "ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
    assert_eq!(found(text, "แม่"), ["เเม่", "แม่"]);
}

#[test]
fn a_wrongly_typed_needle_finds_correct_text() {
    assert_eq!(found("วันนี้ฝนตก น้ำท่วม", "น\u{0E33}\u{0E49}"), ["น้ำ"]);
}

#[test]
fn a_match_covers_the_whole_syllable_as_typed() {
    // Marks typed in the wrong order still sit inside the highlighted range.
    let text = "น\u{0E33}\u{0E49}ตาไหล";
    assert_eq!(found(text, "น้ำ"), ["น\u{0E33}\u{0E49}"]);
}

#[test]
fn matches_across_invisible_characters_and_spaces() {
    assert_eq!(found("แม่\u{200B}น้ำ", "แม่น้ำ"), ["แม่\u{200B}น้ำ"]);
    assert_eq!(found("ชื่อ\u{00A0}เรื่อง", "ชื่อ เรื่อง"), ["ชื่อ\u{00A0}เรื่อง"]);
}

#[test]
fn digits_and_case_match_either_way() {
    assert_eq!(found("ตอนที่ ๑๒ จบ", "12"), ["๑๒"]);
    assert_eq!(found("Shin Godzilla", "GODZILLA"), ["Godzilla"]);
}

#[test]
fn matches_do_not_overlap_and_come_in_order() {
    assert_eq!(found("ๆๆๆๆ", "ๆๆ"), ["ๆๆ", "ๆๆ"]);
    let text = "อาาาา";
    let ranges = find_all(text, "าา");
    assert_eq!(ranges.len(), 2);
    assert!(ranges[0].end <= ranges[1].start);
}

#[test]
fn quotes_and_digits_get_one_key_wherever_they_stand() {
    // After a number “ reads as an inch mark when no quote is open, and as
    // a closing quote when one is; the key must not depend on that.
    assert_eq!(found("\"๑“", "๑\""), ["๑“"]);
    assert_eq!(search_key("จอ 24“"), search_key("จอ 24\""));
    assert_eq!(search_key("x๑"), search_key("x1"));
}

#[test]
fn matches_on_the_same_typed_character_join() {
    // … gives three dots in the key, so two matches can share one typed
    // character; they become one range that still holds the needle.
    assert_eq!(found("………", ".…"), ["………"]);
    assert_eq!(found("รอ…", "."), ["…"]);
}

#[test]
fn empty_or_missing_needle_finds_nothing() {
    assert!(find_all("แม่น้ำ", "").is_empty());
    assert!(find_all("แม่น้ำ", "\u{200B}").is_empty());
    assert!(find_all("แม่น้ำ", "ภูเขา").is_empty());
    assert!(find_all("", "แม่").is_empty());
}

#[test]
fn spaced_dots_are_found_by_an_ellipsis_and_covered_whole() {
    assert_eq!(found("ไปนอน. . . แล้ว", "ไปนอน..."), ["ไปนอน. . ."]);
    assert_eq!(found("ไปนอน. . . แล้ว", "ไปนอน…"), ["ไปนอน. . ."]);
    assert_eq!(found("ไปนอน… แล้ว", "ไปนอน. . ."), ["ไปนอน…"]);
    // lists stay lists
    assert!(found("1. 2. 3.", "...").is_empty());
}

#[test]
fn every_fold_can_be_turned_off() {
    let all = SearchOptions::new();
    let pairs = [
        ("ตอนที่ ๑๒", "ตอนที่ 12", all.same_digits(false)),
        ("Shin", "shin", all.ignore_case(false)),
        ("\u{201C}ไป\u{201D}", "\"ไป\"", all.same_quotes(false)),
        ("เด็กๆ", "เด็ก ๆ", all.ignore_yamok_spaces(false)),
        (
            "ไปนอน. . .",
            "ไปนอน...",
            all.repairs(all.repairs.spaced_dots(false)),
        ),
        (
            "ไปนอน…",
            "ไปนอน...",
            all.repairs(all.repairs.ellipsis(Ellipsis::Keep)),
        ),
        (
            "แม่",
            "แม่\u{200B}",
            all.repairs(all.repairs.remove_invisible(false)),
        ),
    ];
    for (a, b, off) in pairs {
        assert_eq!(search_key(a), search_key(b), "{a:?} {b:?} meet by default");
        assert_ne!(
            search_key_with(a, off),
            search_key_with(b, off),
            "{a:?} {b:?} stay apart"
        );
        assert!(find_all_with(a, b, off).is_empty() || a == b, "{a:?} {b:?}");
    }
}

#[test]
fn search_options_default_is_new() {
    assert_eq!(SearchOptions::default(), SearchOptions::new());
    assert_eq!(
        search_key_with("เเม่ ๑", SearchOptions::new()),
        search_key("เเม่ ๑")
    );
}

// ---- randomised ------------------------------------------------------------------

const POOL: &[char] = &[
    'ก', 'น', 'ม', 'อ', 'เ', 'แ', 'า', 'ำ', '\u{0E34}', '\u{0E35}', '\u{0E38}', '\u{0E48}',
    '\u{0E49}', '\u{0E4D}', 'ๆ', '๑', '1', 'a', 'B', ' ', ' ', '\u{00A0}', '\u{200B}', '"',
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
/// off, and repairs with no style at all.
fn option_sets() -> [SearchOptions; 3] {
    let all = SearchOptions::new();
    [
        all,
        all.same_quotes(false)
            .same_digits(false)
            .ignore_case(false)
            .ignore_yamok_spaces(false),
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

#[test]
fn find_all_handles_repetitive_patterns_in_linear_time() {
    // Non-overlapping KMP matches on repeating prefixes.
    let hits = find_all("กากากากาก", "กาก");
    assert_eq!(hits.len(), 2);
    assert_eq!(&"กากากากาก"[hits[0].clone()], "กาก");
    assert_eq!(&"กากากากาก"[hits[1].clone()], "กาก");

    // Worst-case input for naive O(N*M) matching: 50,000 'ก's followed by 'ข'
    // with a 1,000-'ก' + 'ข' needle (50M naive comparisons vs 50K KMP steps).
    let mut haystack = "ก".repeat(50_000);
    haystack.push('ข');
    let mut needle = "ก".repeat(1_000);
    needle.push('ข');
    let found = find_all(&haystack, &needle);
    assert_eq!(found.len(), 1);
    assert_eq!(&haystack[found[0].clone()], needle);
}
