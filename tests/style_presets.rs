//! Default options, presets, and orphan-mark removal.

use std::borrow::Cow;
use thai_tidy::{
    is_normalized_with, normalize, normalize_report, normalize_with, Digits, Ellipsis, FixKind,
    Options, Quotes, Yamok,
};

fn with(o: Options, text: &str) -> String {
    normalize_with(text, o).into_owned()
}

// ---- Defaults ----------------------------------------------------------------

#[test]
fn default_spaces_yamok_and_nothing_else() {
    let text = "เด็กๆ  \"ไป\"... ๑๒๓\u{00A0}x";
    assert_eq!(normalize(text), "เด็ก ๆ  \"ไป\"... ๑๒๓\u{00A0}x");
}

#[test]
fn encoding_only_leaves_all_style_alone() {
    let text = "เด็กๆ  \"ไป\"... ๑๒๓\u{00A0}x";
    assert!(matches!(
        normalize_with(text, Options::encoding_only()),
        Cow::Borrowed(_)
    ));
}

#[test]
fn subtitle_preset_repairs_but_keeps_the_team_style() {
    let o = Options::subtitle();
    assert!(o.fix_pdf_codes && o.remove_invisible && o.unify_spaces && o.collapse_spaces);
    assert!(!o.tight_quotes && !o.drop_orphan_marks);
    assert_eq!(o.yamok, Yamok::Spaced);
    assert_eq!(
        (o.ellipsis, o.quotes, o.digits),
        (Ellipsis::Keep, Quotes::Keep, Digits::Keep)
    );
    // Encoding repaired, invisible and odd spaces cleaned, spaces single,
    // ๆ spaced; three dots, straight quotes and Thai digits stay.
    let line = "ตอน ๑ เเม่\u{200B}บอกว่า\u{00A0}เด็กๆ  \"ไปนอน...\"";
    assert_eq!(with(o, line), "ตอน ๑ แม่บอกว่า เด็ก ๆ \"ไปนอน...\"");
}

#[test]
fn every_preset_takes_every_option() {
    // The sets differ only in which options start on; each one can turn on
    // the rest.
    let subtitle = Options::subtitle()
        .ellipsis(Ellipsis::Char)
        .quotes(Quotes::Curly)
        .digits(Digits::Arabic);
    assert_eq!(with(subtitle, "ตอน ๑ \"ไป...\""), "ตอน 1 “ไป…”");
    let novel = Options::novel().collapse_spaces(false).quotes(Quotes::Keep);
    assert_eq!(with(novel, "ไป  \"มา\""), "ไป  \"มา\"");
}

#[test]
fn default_and_new_are_the_same() {
    assert_eq!(Options::default(), Options::new());
    assert_eq!(Options::new().yamok, Yamok::Spaced);
}

// ---- The novel preset on a real-looking passage ------------------------------

#[test]
fn novel_preset_on_a_manuscript_passage() {
    let wrong = concat!(
        "\" เเม่คะ... \" เสียงเล็กๆ ดังมาจากหน้าประตู\n",
        "หญิงสาวหันไปช้าๆ  ”ว่าไงจ๊ะ“\n",
        "ร่างเล็กก้มหน้า\u{00A0}ก่อนกระซิบ \"หนูนำ้ตาไหล....\"",
    );
    let right = concat!(
        "“แม่คะ…” เสียงเล็ก ๆ ดังมาจากหน้าประตู\n",
        "หญิงสาวหันไปช้า ๆ “ว่าไงจ๊ะ”\n",
        "ร่างเล็กก้มหน้า ก่อนกระซิบ “หนูน้ำตาไหล…”",
    );
    assert_eq!(with(Options::novel(), wrong), right);
    // And running it again changes nothing.
    assert!(is_normalized_with(right, Options::novel()));
}

#[test]
fn novel_preset_report_lists_each_kind() {
    let (_, fixes) = normalize_report("\"เเม่ๆ...\"", Options::novel());
    let kinds: Vec<FixKind> = fixes.iter().map(|f| f.kind).collect();
    for k in [
        FixKind::Quote,
        FixKind::DoubleSaraE,
        FixKind::YamokSpacing,
        FixKind::Ellipsis,
    ] {
        assert!(kinds.contains(&k), "missing {k:?} in {kinds:?}");
    }
}

#[test]
fn novel_preset_is_stable_on_many_inputs() {
    let samples = [
        "\"ไป\"\"มา\"",
        "ๆๆๆ",
        "a ๆ b",
        "...\"...\"...",
        "  ๆ  ",
        "'a'b'c'",
        "ไปๆ\u{200B}มาๆ",
        "“”“”",
    ];
    for s in samples {
        let once = normalize_with(s, Options::novel()).into_owned();
        let twice = normalize_with(&once, Options::novel()).into_owned();
        assert_eq!(once, twice, "not stable for {s:?}");
    }
}

// ---- Orphan marks ------------------------------------------------------------

fn drop_on() -> Options {
    Options::new().drop_orphan_marks(true)
}

#[test]
fn orphan_marks_are_kept_unless_asked() {
    for o in [Options::encoding_only(), Options::new(), Options::novel()] {
        assert!(!o.drop_orphan_marks);
    }
    let (out, fixes) = normalize_report("\u{0E34}กา", Options::new());
    assert_eq!(out, "\u{0E34}กา");
    assert_eq!(fixes[0].kind, FixKind::OrphanMark);
}

#[test]
fn orphan_mark_at_line_start_is_removed_and_reported() {
    let text = "\u{0E34}กา\n\u{0E48}\u{0E49}ไป";
    let (out, fixes) = normalize_report(text, drop_on());
    assert_eq!(out, "กา\nไป");
    assert_eq!(fixes.len(), 2);
    assert!(fixes.iter().all(|f| f.kind == FixKind::OrphanMarkRemoved));
    assert_eq!(fixes[0].kind.level(), thai_tidy::Level::Check);
    assert_eq!((fixes[0].char_index, fixes[0].char_len), (0, 1));
    // The two tone marks in a row are one repair.
    assert_eq!((fixes[1].char_index, fixes[1].char_len), (4, 2));
}

#[test]
fn orphan_marks_after_space_digit_and_leading_vowel() {
    assert_eq!(with(drop_on(), "เขา \u{0E48}ไป"), "เขา ไป");
    assert_eq!(with(drop_on(), "12\u{0E38}3"), "123");
    assert_eq!(with(drop_on(), "เ\u{0E34}ก"), "เก");
    assert_eq!(with(drop_on(), "\u{0E33}"), "");
}

#[test]
fn marks_on_a_consonant_are_never_removed() {
    // Out of order, doubled, or ํ + า: all belong to the consonant.
    for s in [
        "ก\u{0E48}\u{0E34}",
        "ก\u{0E48}\u{0E48}",
        "ก\u{0E4D}า\u{0E48}",
        "น\u{0E49}\u{0E33}",
    ] {
        let (_, fixes) = normalize_report(s, drop_on());
        assert!(
            fixes.iter().all(|f| f.kind != FixKind::OrphanMarkRemoved),
            "{s:?}: {fixes:?}"
        );
    }
}

#[test]
fn removing_a_mark_lets_neighbour_rules_see_the_final_text() {
    // Once the mark is gone the quote follows a digit: a prime, not an
    // opening quote. Fixing again changes nothing.
    let o = Options::novel().drop_orphan_marks(true);
    let once = with(o, "จอ 24\u{0E34}\" นิ้ว");
    assert_eq!(once, "จอ 24\" นิ้ว");
    assert_eq!(with(o, &once), once);
    // Spaces on both sides of the removed mark collapse to one.
    assert_eq!(with(o, "ไป \u{0E48} มา"), "ไป มา");
}

#[test]
fn orphan_marks_make_text_not_normalized_only_when_dropping() {
    assert!(is_normalized_with("\u{0E34}กา", Options::new()));
    assert!(!is_normalized_with("\u{0E34}กา", drop_on()));
    assert!(is_normalized_with("กา", drop_on()));
}
