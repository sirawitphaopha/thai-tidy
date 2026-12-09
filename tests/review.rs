//! Cases found in the v0.3.0 review, plus PDF codes and byte positions.

use thai_tidy::{
    is_normalized_with, normalize, normalize_report, normalize_with, FixKind, Options,
};

fn with(o: Options, text: &str) -> String {
    normalize_with(text, o).into_owned()
}

fn stable(o: Options, text: &str) {
    let once = with(o, text);
    let twice = with(o, &once);
    assert_eq!(once, twice, "not stable for {text:?}");
}

// ---- Invisible characters between characters that belong together ------------

#[test]
fn sara_e_split_by_invisible_is_fixed_in_one_pass() {
    let o = Options::novel();
    assert_eq!(with(o, "เ\u{200B}เม่"), "แม่");
    stable(o, "เ\u{200B}เม่");
}

#[test]
fn ellipsis_split_by_invisible_is_fixed_in_one_pass() {
    let o = Options::novel();
    assert_eq!(with(o, "..\u{200B}."), "…");
    stable(o, "..\u{200B}.");
}

#[test]
fn yamok_before_invisible_gets_one_space_only() {
    let o = Options::novel().collapse_spaces(false);
    assert_eq!(with(o, "ไป ๆ\u{200B} มา"), "ไป ๆ มา");
    stable(o, "ไป ๆ\u{200B} มา");
}

#[test]
fn invisible_inside_a_cluster_is_removed_and_marks_reordered() {
    let o = Options::encoding_only().remove_invisible(true);
    // ข + ้ + ZWSP + ี  ->  ข + ี + ้
    assert_eq!(with(o, "ข\u{0E49}\u{200B}\u{0E35}"), "ข\u{0E35}\u{0E49}");
}

// ---- English apostrophes ---------------------------------------------------

#[test]
fn plural_possessive_is_an_apostrophe_not_a_quote() {
    let o = Options::novel();
    assert_eq!(with(o, "students' books 'ไป'"), "students’ books ‘ไป’");
    assert_eq!(with(o, "James' car"), "James’ car");
    stable(o, "students' books 'ไป'");
}

#[test]
fn closing_quote_after_a_letter_still_closes() {
    let o = Options::novel();
    assert_eq!(with(o, "'hello' she said"), "‘hello’ she said");
}

#[test]
fn word_initial_apostrophe_is_a_known_limit() {
    // '90s and 'cause look exactly like an opening single quote. With no
    // quote after it on the line nothing could close it, so it is left as
    // typed. With another single quote later on the line it is still taken
    // as opening; either way the result is stable.
    let o = Options::novel();
    assert_eq!(with(o, "the '90s songs"), "the '90s songs");
    stable(o, "the '90s songs");
    assert_eq!(with(o, "the '90s and 'cause"), "the ‘90s and ’cause");
    stable(o, "the '90s and 'cause");
}

#[test]
fn tight_quotes_never_swallow_a_space_after_an_apostrophe() {
    let o = Options::encoding_only().tight_quotes(true);
    let text = "students' books";
    assert!(is_normalized_with(text, o));
}

// ---- Nikhahit on top of sara am -----------------------------------------------

#[test]
fn nikhahit_before_sara_am_is_dropped() {
    let (out, fixes) = normalize_report("ก\u{0E4D}\u{0E33}", Options::encoding_only());
    assert_eq!(out, "ก\u{0E33}");
    assert!(fixes.iter().any(|f| f.kind == FixKind::DuplicateMark));
}

#[test]
fn nikhahit_after_sara_am_is_dropped() {
    assert_eq!(normalize("ก\u{0E33}\u{0E4D}"), "ก\u{0E33}");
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

// ---- Byte positions -------------------------------------------------------------

#[test]
fn byte_index_points_into_the_input() {
    let text = "แม่เเม่";
    let (_, fixes) = normalize_report(text, Options::new());
    let f = fixes
        .iter()
        .find(|f| f.kind == FixKind::DoubleSaraE)
        .unwrap();
    assert_eq!(f.char_index, 3);
    assert_eq!(f.byte_index, 9); // three Thai characters, 3 bytes each
    assert!(text[f.byte_index..].starts_with("เเ"));
}

#[test]
fn byte_index_after_removed_invisible_characters() {
    let text = "a\u{200B}เเ";
    let (_, fixes) = normalize_report(text, Options::encoding_only().remove_invisible(true));
    let f = fixes
        .iter()
        .find(|f| f.kind == FixKind::DoubleSaraE)
        .unwrap();
    assert_eq!(f.char_index, 2);
    assert_eq!(f.byte_index, 4); // a = 1 byte, zero width space = 3 bytes
}

// ---- serde ------------------------------------------------------------------------

#[cfg(feature = "serde")]
#[test]
fn options_round_trip_through_json() {
    let o = Options::novel();
    let json = serde_json::to_string(&o).unwrap();
    let back: Options = serde_json::from_str(&json).unwrap();
    assert_eq!(o, back);
}

#[cfg(feature = "serde")]
#[test]
fn partial_json_fills_in_defaults() {
    let o: Options = serde_json::from_str(r#"{"yamok":"Keep"}"#).unwrap();
    assert_eq!(o, Options::new().yamok(thai_tidy::Yamok::Keep));
}

// ---- Found by the randomized tests while building v0.4.0 ---------------------------

#[test]
fn found_by_random_tests_stay_stable() {
    let novel = Options::novel();
    let other = Options::novel()
        .yamok(thai_tidy::Yamok::Keep)
        .ellipsis(thai_tidy::Ellipsis::Dots)
        .quotes(thai_tidy::Quotes::Straight)
        .digits(thai_tidy::Digits::Thai);
    let arabic = Options::novel()
        .digits(thai_tidy::Digits::Arabic)
        .collapse_spaces(false)
        .remove_invisible(false);
    for (o, text) in [
        (novel, "\u{F70A}\u{200B}ก"), // PDF code next to Thai behind an invisible
        (arabic, "ก'๑"),              // apostrophe before a Thai digit
        (arabic, "๑'"),               // apostrophe after a Thai digit
        (other, "1\u{F70A} "),        // PDF code next to a digit that turns Thai
        (novel, "' 1"),               // quote whose inner space is removed
        (other, "‘๑ก‘ "),             // opening-shaped quotes turned straight
        (other, "\u{F70A} ๆ"),        // PDF code whose neighbouring space goes away
        (novel, "'a 'aก'"),           // closing quote that would land between letters
    ] {
        stable(o, text);
    }
}

#[test]
fn quote_spaces_kept_when_removing_them_would_make_an_apostrophe() {
    let o = Options::encoding_only()
        .tight_quotes(true)
        .quotes(thai_tidy::Quotes::Curly);
    assert_eq!(with(o, "'a 'b"), "‘a ’b");
}

// ---- Ideas taken from a trial rewrite of v0.3.0 (v0.5.0) ------------------------------

#[test]
fn soft_hyphen_counts_as_invisible() {
    let o = Options::encoding_only().remove_invisible(true);
    assert_eq!(with(o, "แม่\u{00AD}น้ำ"), "แม่น้ำ");
    // kept when invisible characters are kept
    assert_eq!(
        with(Options::encoding_only(), "แม่\u{00AD}น้ำ"),
        "แม่\u{00AD}น้ำ"
    );
}

#[test]
fn yamok_gets_a_space_before_an_opening_quote() {
    let o = Options::novel();
    assert_eq!(with(o, "ไปๆ\"เขาว่า\""), "ไป ๆ “เขาว่า”");
    stable(o, "ไปๆ\"เขาว่า\"");
}

#[test]
fn yamok_gets_no_space_before_a_closing_quote() {
    let o = Options::novel();
    assert_eq!(with(o, "\"ไปๆ\" เขาว่า"), "“ไป ๆ” เขาว่า");
}

#[test]
fn yamok_pairs_quotes_even_without_quote_options() {
    // Quotes are always paired for mai yamok (since the 0.5.1 review), so an
    // opening quote gets a space before it whatever the quote options are,
    // and a closing quote does not.
    let o = Options::new();
    assert_eq!(with(o, "ไปๆ\"เขาว่า\""), "ไป ๆ \"เขาว่า\"");
    assert_eq!(with(o, "\"ไปๆ\" เขาว่า"), "\"ไป ๆ\" เขาว่า");
}

#[test]
fn yamok_after_an_opening_bracket_or_quote_gets_no_space_before() {
    let o = Options::novel();
    assert_eq!(with(o, "(ๆ)"), "(ๆ)");
    assert_eq!(with(o, "“ๆ”"), "“ๆ”");
    assert_eq!(with(o, "( ๆ)"), "(ๆ)");
    let (_, fixes) = normalize_report("“ๆ”", o);
    assert!(fixes.is_empty(), "{fixes:?}");
}

#[test]
fn two_full_stops_do_not_trigger_work() {
    // Plain text with ".." and no other trigger comes back borrowed.
    let o = Options::encoding_only().ellipsis(thai_tidy::Ellipsis::Char);
    assert!(matches!(
        normalize_with("จบ.. ok", o),
        std::borrow::Cow::Borrowed(_)
    ));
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
