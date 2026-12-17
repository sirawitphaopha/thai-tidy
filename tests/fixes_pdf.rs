//! Old Thai PDF font codes from Windows and Mac fonts.

use thai_tidy::{normalize, normalize_report, normalize_with, FixKind, Options};
// ---- Old PDF codes from Mac fonts -------------------------------------------------

/// The Windows and Mac codes of the same 27 glyphs (HarfBuzz and
/// linux.thai.net agree on every pair).
const WIN_MAC: [(char, char); 27] = [
    ('\u{F70A}', '\u{F88B}'),
    ('\u{F70B}', '\u{F88E}'),
    ('\u{F70C}', '\u{F891}'),
    ('\u{F70D}', '\u{F894}'),
    ('\u{F70E}', '\u{F897}'),
    ('\u{F705}', '\u{F88C}'),
    ('\u{F706}', '\u{F88F}'),
    ('\u{F707}', '\u{F892}'),
    ('\u{F708}', '\u{F895}'),
    ('\u{F709}', '\u{F898}'),
    ('\u{F713}', '\u{F88A}'),
    ('\u{F714}', '\u{F88D}'),
    ('\u{F715}', '\u{F890}'),
    ('\u{F716}', '\u{F893}'),
    ('\u{F717}', '\u{F896}'),
    ('\u{F710}', '\u{F884}'),
    ('\u{F701}', '\u{F885}'),
    ('\u{F702}', '\u{F886}'),
    ('\u{F703}', '\u{F887}'),
    ('\u{F704}', '\u{F888}'),
    ('\u{F712}', '\u{F889}'),
    ('\u{F711}', '\u{F899}'),
    ('\u{F718}', '\u{F89B}'),
    ('\u{F719}', '\u{F89C}'),
    ('\u{F71A}', '\u{F89D}'),
    ('\u{F70F}', '\u{F89A}'),
    ('\u{F700}', '\u{F89E}'),
];

#[test]
fn every_mac_code_means_what_its_windows_twin_means() {
    for (win, mac) in WIN_MAC {
        // Next to a Thai consonant both codes become the same Thai text.
        let (with_win, with_mac) = (format!("ก{win}"), format!("ก{mac}"));
        let a = normalize(&with_win);
        let b = normalize(&with_mac);
        assert_eq!(a, b, "{win:?} {mac:?}");
        assert!(
            !b.chars().any(|c| ('\u{F700}'..='\u{F8FF}').contains(&c)),
            "{b:?}"
        );
    }
}

#[test]
fn mac_codes_follow_the_same_group_rules() {
    assert_eq!(normalize("ป\u{F88C}าไม\u{F88E}ที\u{F88A}สูง"), "ป่าไม้ที่สูง");
    // ฐุ written entirely in Mac codes converts, a tail-less consonant plus another code
    assert_eq!(normalize("\u{F89E}\u{F89B}"), "ฐุ");
    // alone in English text they may be icons, so they stay
    assert_eq!(
        normalize("icon \u{F88B}\u{F88E} here"),
        "icon \u{F88B}\u{F88E} here"
    );
    // Windows and Mac codes mixed in one word
    assert_eq!(normalize("ป\u{F705}าไม\u{F88E}"), "ป่าไม้");
    // codes outside the two sets are not Thai and stay
    assert_eq!(normalize("ก\u{F883}"), "ก\u{F883}");
    assert_eq!(normalize("ก\u{F89F}"), "ก\u{F89F}");
    let (_, fixes) = normalize_report("ก\u{F88B}", Options::new());
    assert_eq!(fixes[0].kind, FixKind::PdfCode);
}

#[test]
fn pdf_codes_after_a_space_are_not_turned_into_loose_marks() {
    // a tone mark after a space would belong to no consonant
    for code in ['\u{F70A}', '\u{F88B}'] {
        assert_eq!(normalize(&format!("ก {code}")), format!("ก {code}"));
        assert_eq!(normalize(&format!("{code} ก")), format!("{code} ก"));
        // right next to the consonant they still convert
        assert_eq!(normalize(&format!("ก{code}")), "ก\u{0E48}");
    }
    // a word with codes, then a space, then more Thai: each word on its own
    assert_eq!(normalize("ป\u{F705}า ไม\u{F70B}"), "ป่า ไม้");
    // ๆ ฯ ฿ carry no marks, so a code next to them stays
    for sign in ['ๆ', 'ฯ', '฿'] {
        let text = format!("{sign}\u{F70A}");
        assert_eq!(normalize_with(&text, Options::encoding_only()), text);
    }
}

#[test]
fn pdf_tone_mark_before_consonant_is_not_turned_into_orphan() {
    let o = Options::encoding_only();
    assert_eq!(normalize_with(" \u{F70A}ก", o), " \u{F70A}ก");
    assert_eq!(normalize_with(" \u{F88B}ก", o), " \u{F88B}ก");
    // tail-less consonants touching Thai on the right still convert
    assert_eq!(normalize_with("\u{F70F}า", o), "ญา");
    assert_eq!(normalize_with("\u{F700}าน", o), "ฐาน");
}
