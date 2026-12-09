//! Old PDF font codes and icon-group heuristics from the v0.3 to v0.5.1 reviews.

use thai_tidy::{normalize, normalize_report, normalize_with, FixKind, Options};

fn with(o: Options, text: &str) -> String {
    normalize_with(text, o).into_owned()
}

fn stable(o: Options, text: &str) {
    let once = with(o, text);
    let twice = with(o, &once);
    assert_eq!(once, twice, "not stable for {text:?}");
}
// ---- Old PDF font codes -------------------------------------------------------

#[test]
fn shifted_tone_marks_become_real_tone_marks() {
    // ก + mai ek shifted down
    assert_eq!(normalize("ก\u{F70A}"), "ก\u{0E48}");
    // ป่า : ป + mai ek shifted down and left + า
    assert_eq!(normalize("ป\u{F705}า"), "ป\u{0E48}า");
    // ปี่ : ป + sara ii shifted left (F702) + mai ek shifted left
    assert_eq!(normalize("ป\u{F702}\u{F713}"), "ป\u{0E35}\u{0E48}");
    // ปิ : sara i shifted left is F701
    assert_eq!(normalize("ป\u{F701}"), "ป\u{0E34}");
}

#[test]
fn shifted_lower_vowels_and_tailless_consonants() {
    assert_eq!(normalize("ก\u{F718}"), "ก\u{0E38}"); // ุ
    assert_eq!(normalize("\u{F70F}\u{0E38}"), "\u{0E0D}\u{0E38}"); // ญุ
    assert_eq!(normalize("\u{F700}\u{F718}"), "\u{0E10}\u{0E38}"); // ฐุ
}

#[test]
fn pdf_codes_are_reordered_after_conversion() {
    // ก + ้ (shifted) + ุ (shifted): after conversion the tone comes first,
    // so the usual reordering puts ุ before ้.
    assert_eq!(normalize("ก\u{F70B}\u{F718}"), "ก\u{0E38}\u{0E49}");
}

#[test]
fn a_whole_line_copied_from_an_old_pdf() {
    // "ป่าไม้ที่สูง" with the shifted glyphs an old font would store
    let copied = "ป\u{F705}าไม\u{F70B}ที\u{F713}สูง";
    assert_eq!(normalize(copied), "ป่าไม้ที่สูง");
}

#[test]
fn icon_codes_away_from_thai_are_left_alone() {
    for text in ["icon \u{F70A} here", "ok\u{F70A}", "\u{F70A}"] {
        assert_eq!(normalize(text), text);
    }
}

#[test]
fn pdf_codes_can_be_turned_off() {
    let o = Options::new().fix_pdf_codes(false);
    assert_eq!(with(o, "ก\u{F70A}"), "ก\u{F70A}");
}

#[test]
fn pdf_codes_are_reported() {
    let (_, fixes) = normalize_report("ก\u{F70A}", Options::new());
    assert_eq!(fixes[0].kind, FixKind::PdfCode);
    assert_eq!(fixes[0].char_index, 1);
}


// ---- v0.5.1: groups of PDF codes -------------------------------------------------

#[test]
fn icon_pairs_in_english_text_are_left_alone() {
    for text in [
        "icon \u{F70A}\u{F70B} here",
        "icon \u{F70A} \u{F70B} here",
        "\u{F70A}\u{F70B}",
    ] {
        assert_eq!(normalize(text), text);
    }
}

#[test]
fn a_group_with_a_tailless_consonant_is_a_syllable() {
    // ฐุ written entirely in old codes, with nothing Thai around it
    assert_eq!(normalize("\u{F700}\u{F718}"), "\u{0E10}\u{0E38}");
    // a lone consonant code is not enough on its own
    assert_eq!(normalize("\u{F700}"), "\u{F700}");
}

#[test]
fn a_group_next_to_another_converted_group_stays_stable() {
    let o = Options::new();
    stable(o, "\u{F70A} \u{F700}\u{F718}");
    stable(o, "ก \u{F70A} \u{F70B}");
}

#[test]
fn groups_touching_thai_convert_as_a_whole() {
    assert_eq!(normalize("ป\u{F702}\u{F713}"), "ป\u{0E35}\u{0E48}");
}
