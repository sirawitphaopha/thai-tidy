//! Mai yamok (ๆ) spacing, novel brackets, and unpaired quotes next to ๆ.

use thai_tidy::{is_normalized_with, normalize_with, Options, Yamok};

fn with(o: Options, text: &str) -> String {
    normalize_with(text, o).into_owned()
}
// ---- Mai yamok ---------------------------------------------------------------

#[test]
fn yamok_spaced_adds_spaces_both_sides() {
    let o = Options::new().yamok(Yamok::Spaced);
    assert_eq!(with(o, "เด็กๆชอบ"), "เด็ก ๆ ชอบ");
    assert_eq!(with(o, "เด็กๆ ชอบ"), "เด็ก ๆ ชอบ");
    assert_eq!(with(o, "เด็ก   ๆ ชอบ"), "เด็ก ๆ ชอบ");
}

#[test]
fn yamok_spaced_already_correct_is_unchanged() {
    let o = Options::new().yamok(Yamok::Spaced);
    let text = "วันหนึ่ง ๆ เขาทำอะไรบ้าง";
    assert!(is_normalized_with(text, o));
}

#[test]
fn yamok_spaced_no_space_before_closing_punctuation_or_line_end() {
    let o = Options::new().yamok(Yamok::Spaced);
    assert_eq!(with(o, "ไปๆ"), "ไป ๆ");
    assert_eq!(with(o, "“ไปๆ”"), "“ไป ๆ”");
    assert_eq!(with(o, "ช้าๆ!"), "ช้า ๆ!");
    assert_eq!(with(o, "ช้าๆ…"), "ช้า ๆ…");
    assert_eq!(with(o, "เร็วๆ\nบรรทัดใหม่"), "เร็ว ๆ\nบรรทัดใหม่");
}

#[test]
fn yamok_spaced_two_in_a_row() {
    let o = Options::new().yamok(Yamok::Spaced);
    assert_eq!(with(o, "ไปๆมาๆ"), "ไป ๆ มา ๆ");
}

#[test]
fn yamok_keep_leaves_spacing_alone() {
    let o = Options::new().yamok(Yamok::Keep);
    assert_eq!(with(o, "เด็ก ๆ ชอบ"), "เด็ก ๆ ชอบ");
    assert_eq!(with(o, "เด็กๆชอบ"), "เด็กๆชอบ");
}

#[test]
fn yamok_at_line_start_is_left_alone() {
    let o = Options::new().yamok(Yamok::Spaced);
    assert_eq!(with(o, "ๆ"), "ๆ");
}

#[test]
fn yamok_next_to_unpaired_quotes() {
    let novel = Options::novel();
    assert_eq!(with(novel, "\"ไปกัน\nเร็วๆ\""), "\"ไปกัน\nเร็ว ๆ\"");
    assert_eq!(with(novel, "\"ไปกัน\nเร็วๆ\u{201D}"), "\"ไปกัน\nเร็ว ๆ\u{201D}");
    assert_eq!(with(Options::new(), "เร็วๆ\u{201D}"), "เร็ว ๆ\u{201D}");
    assert_eq!(with(novel, "\"ๆ"), "\"ๆ");
    assert_eq!(with(novel, "\"เร็วๆ\""), "\u{201C}เร็ว ๆ\u{201D}");
}

#[test]
fn yamok_inside_novel_brackets() {
    let o = Options::novel();
    for (typed, want) in [
        ("「ไปๆ」", "「ไป ๆ」"),
        ("『ไปๆ』", "『ไป ๆ』"),
        ("【ไปๆ】", "【ไป ๆ】"),
        ("《ไปๆ》", "《ไป ๆ》"),
        ("〈ไปๆ〉", "〈ไป ๆ〉"),
        ("「ๆ」", "「ๆ」"),
        ("【ๆ】", "【ๆ】"),
    ] {
        assert_eq!(with(o, typed), want, "{typed}");
    }
}
