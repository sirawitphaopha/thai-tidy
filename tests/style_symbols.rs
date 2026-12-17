//! Ellipsis, spaced dots, digits, and clock times with AM/PM.

use thai_tidy::{
    is_normalized_with, normalize_report, normalize_with, Digits, Ellipsis, FixKind, Options,
};

fn with(o: Options, text: &str) -> String {
    normalize_with(text, o).into_owned()
}
// ---- Spaced dots ---------------------------------------------------------------

#[test]
fn spaced_dots_are_off_in_every_preset() {
    for o in [
        Options::encoding_only(),
        Options::new(),
        Options::novel(),
        Options::subtitle(),
    ] {
        assert!(!o.spaced_dots);
    }
    assert_eq!(with(Options::novel(), "รอก่อน. . ."), "รอก่อน. . .");
}

#[test]
fn spaced_dots_become_one_ellipsis_in_the_chosen_style() {
    let text = "รอก่อน. . . แล้วค่อยไป";
    assert_eq!(
        with(Options::new().spaced_dots(true), text),
        "รอก่อน... แล้วค่อยไป"
    );
    assert_eq!(
        with(Options::novel().spaced_dots(true), text),
        "รอก่อน… แล้วค่อยไป"
    );
    assert_eq!(
        with(Options::new().spaced_dots(true), "ไป . . . . มา"),
        "ไป ... มา"
    );
    let (_, fixes) = normalize_report(text, Options::new().spaced_dots(true));
    assert_eq!(fixes[0].kind, FixKind::Ellipsis);
    assert_eq!((fixes[0].char_index, fixes[0].char_len), (6, 5));
}

#[test]
fn spaced_dots_leave_lists_initials_and_pairs_alone() {
    let o = Options::novel().spaced_dots(true).ellipsis(Ellipsis::Keep);
    for s in [
        "ข้อ 1. 2. 3. จบ",
        "Mr. A. B. C. Smith",
        "จบ. .",
        "ไป. . ..",
        "ไป.. . .",
    ] {
        assert_eq!(with(o, s), s, "{s:?}");
    }
}

#[test]
fn spaced_dots_with_wide_gaps_follow_the_space_options() {
    let text = "รอ.  .  .";
    // Gaps of two spaces count only when spaces are being collapsed.
    assert_eq!(with(Options::new().spaced_dots(true), text), text);
    assert_eq!(
        with(Options::new().spaced_dots(true).collapse_spaces(true), text),
        "รอ..."
    );
    // A no-break space counts only when look-alike spaces are made plain.
    let nbsp = "รอ.\u{00A0}.\u{00A0}.";
    assert_eq!(with(Options::new().spaced_dots(true), nbsp), nbsp);
    assert_eq!(
        with(Options::new().spaced_dots(true).unify_spaces(true), nbsp),
        "รอ..."
    );
}

// ---- AM and PM -----------------------------------------------------------------

#[test]
fn a_space_goes_between_a_time_and_am_or_pm() {
    let o = Options::new();
    assert_eq!(with(o, "นัด 10:30PM นะ"), "นัด 10:30 PM นะ");
    assert_eq!(with(o, "ตื่น 9am"), "ตื่น 9 am");
    assert_eq!(with(o, "10.30p.m. และ 7a.m."), "10.30 p.m. และ 7 a.m.");
    assert_eq!(with(o, "๑๐:๓๐PM"), "๑๐:๓๐ PM");
    // already spaced, nothing to do
    assert!(is_normalized_with("นัด 10:30 PM นะ", o));
    let (_, fixes) = normalize_report("10:30PM", o);
    assert_eq!(fixes.len(), 1);
    assert_eq!(fixes[0].kind, FixKind::AmPmSpace);
    assert_eq!((fixes[0].char_index, fixes[0].char_len), (5, 2));
}

#[test]
fn codes_and_words_that_only_look_like_am_or_pm_are_left_alone() {
    let o = Options::new();
    for text in [
        "x265pm",
        "H.264am",
        "10pmx",
        "10amp",
        "3apple",
        "COVID-19pm",
        "10:30PMS",
        ":30pm",
        "0Am",
        "9pM",
    ] {
        assert_eq!(with(o, text), text, "{text}");
    }
}

#[test]
fn space_before_am_pm_is_on_in_every_preset_but_encoding_only_and_can_be_turned_off() {
    for o in [Options::new(), Options::novel(), Options::subtitle()] {
        assert!(o.space_before_am_pm);
        assert_eq!(with(o, "10PM"), "10 PM");
    }
    assert!(!Options::encoding_only().space_before_am_pm);
    assert_eq!(with(Options::encoding_only(), "10PM"), "10PM");
    assert_eq!(
        with(Options::novel().space_before_am_pm(false), "10PM"),
        "10PM"
    );
    assert_eq!(
        with(Options::encoding_only().space_before_am_pm(true), "10PM"),
        "10 PM"
    );
}

#[test]
fn a_time_before_am_or_pm_keeps_its_digits() {
    let thai = Options::new().digits(Digits::Thai);
    assert_eq!(with(thai, "นัด 10:30 PM นะ"), "นัด 10:30 PM นะ");
    assert_eq!(
        with(thai, "นัด 10:30\u{00A0}p.m. นะ"),
        "นัด 10:30\u{00A0}p.m. นะ"
    );
    assert_eq!(with(thai, "นัด 10:30PM นะ"), "นัด 10:30 PM นะ");
    // a time with no AM or PM after it still converts
    assert_eq!(with(thai, "เวลา 10:30 น."), "เวลา ๑๐:๓๐ น.");
    assert_eq!(with(thai, "ชั้น 3 amazing"), "ชั้น ๓ amazing");
}

// ---- Ellipsis ----------------------------------------------------------------

#[test]
fn ellipsis_to_char() {
    let o = Options::new().ellipsis(Ellipsis::Char);
    assert_eq!(with(o, "เดี๋ยวก่อน..."), "เดี๋ยวก่อน…");
    assert_eq!(with(o, "อืม....."), "อืม…");
    assert_eq!(with(o, "จบ.."), "จบ.."); // two dots are not an ellipsis
    assert_eq!(with(o, "ฉัน……"), "ฉัน……"); // typed on purpose: kept
    assert_eq!(with(o, "v1.2.3"), "v1.2.3");
}

#[test]
fn ellipsis_to_dots() {
    let o = Options::new().ellipsis(Ellipsis::Dots);
    assert_eq!(with(o, "เดี๋ยวก่อน…"), "เดี๋ยวก่อน...");
    assert_eq!(with(o, "……"), "......");
}

// ---- Digits ------------------------------------------------------------------

#[test]
fn digits_both_ways() {
    let ar = Options::new().digits(Digits::Arabic);
    let th = Options::new().digits(Digits::Thai);
    assert_eq!(with(ar, "พ.ศ. ๒๕๖๙"), "พ.ศ. 2569");
    assert_eq!(with(th, "ตอนที่ 12"), "ตอนที่ ๑๒");
}

#[test]
fn multiple_spaces_before_am_pm_still_keep_digits() {
    let thai = Options::novel().digits(Digits::Thai);
    assert_eq!(with(thai, "นัด 10:30  PM นะ"), "นัด 10:30 PM นะ");
    assert_eq!(with(thai, "นัด 10:30\u{00A0} PM นะ"), "นัด 10:30 PM นะ");
    let arabic = Options::novel().digits(Digits::Arabic);
    assert_eq!(with(arabic, "นัด ๑๐:๓๐  PM นะ"), "นัด ๑๐:๓๐ PM นะ");
}

#[test]
fn non_time_numbers_before_am_pm_are_left_alone() {
    let o = Options::new();
    for s in ["1000pm", "2026am", "100pm", "99:99pm", "1.5pm", "24:00pm"] {
        assert_eq!(with(o, s), s, "{s}");
    }
    for (typed, want) in [
        ("9pm", "9 pm"),
        ("10pm", "10 pm"),
        ("10:30pm", "10:30 pm"),
        ("9.30pm", "9.30 pm"),
        ("10:30:15pm", "10:30:15 pm"),
        ("0:30am", "0:30 am"),
    ] {
        assert_eq!(with(o, typed), want, "{typed}");
    }
    let thai = Options::new().digits(Digits::Thai);
    assert_eq!(with(thai, "ปี 2026 am"), "ปี ๒๐๒๖ am");
    assert_eq!(with(thai, "ความยาว 100 pm"), "ความยาว ๑๐๐ pm");
    assert_eq!(with(thai, "99:99 pm"), "๙๙:๙๙ pm");
    assert_eq!(with(thai, "1.5 pm"), "๑.๕ pm");
    assert_eq!(with(thai, "นัด 10:30 pm"), "นัด 10:30 pm");
}

#[test]
fn ellipsis_before_clock_time_is_stable_and_a_word_boundary() {
    let dots_thai = Options::new()
        .ellipsis(Ellipsis::Dots)
        .digits(Digits::Thai)
        .space_before_am_pm(true);
    let char_thai = Options::new()
        .ellipsis(Ellipsis::Char)
        .digits(Digits::Thai)
        .space_before_am_pm(true);

    for (input, want) in [
        ("…1PM", "...1 PM"),
        ("…10:30PM", "...10:30 PM"),
        ("...1PM", "...1 PM"),
        ("...10:30PM", "...10:30 PM"),
        ("....10:30PM", "....10:30 PM"),
        ("1PM", "1 PM"),
        ("1.5pm", "1.5pm"),
    ] {
        let once = with(dots_thai, input);
        let twice = with(dots_thai, &once);
        assert_eq!(once, want, "first pass for {input:?}");
        assert_eq!(twice, once, "second pass not stable for {input:?}");
    }

    for (input, want) in [
        ("...1PM", "…1 PM"),
        ("...10:30PM", "…10:30 PM"),
        ("a...1", "a…๑"),
        ("1...a", "๑…a"),
        ("1.5pm", "1.5pm"),
    ] {
        let once = with(char_thai, input);
        let twice = with(char_thai, &once);
        assert_eq!(once, want, "first pass for {input:?}");
        assert_eq!(twice, once, "second pass not stable for {input:?}");
    }
}

#[test]
fn am_pm_with_dots_before_ellipsis_is_idempotent() {
    let novel = Options::novel();
    for (input, want) in [
        ("10:30a.m...", "10:30 a.m…"),
        ("10:30p.m...", "10:30 p.m…"),
        ("10:30A.M...", "10:30 A.M…"),
        ("10:30a.m....", "10:30 a.m…"),
    ] {
        let once = with(novel, input);
        let twice = with(novel, &once);
        assert_eq!(once, want, "first pass for {input:?}");
        assert_eq!(twice, once, "second pass not stable for {input:?}");
    }
    let spaced = novel.spaced_dots(true);
    let once = with(spaced, "10:30a.m. . .");
    let twice = with(spaced, &once);
    assert_eq!(once, "10:30 a.m…");
    assert_eq!(twice, once);
}

#[test]
fn spaced_dots_before_clock_time_is_idempotent() {
    let spaced_new = Options::new().spaced_dots(true);
    for (input, want) in [
        (". . .10:30PM", "...10:30 PM"),
        (". . .1PM", "...1 PM"),
        ("ก. . .10:30PM", "ก...10:30 PM"),
    ] {
        let once = with(spaced_new, input);
        let twice = with(spaced_new, &once);
        assert_eq!(once, want, "first pass for {input:?}");
        assert_eq!(twice, once, "second pass not stable for {input:?}");
    }
    let spaced_thai = spaced_new.digits(Digits::Thai);
    for (input, want) in [
        (". . .10:30 PM", "...10:30 PM"),
        (". . .10:30PM", "...10:30 PM"),
    ] {
        let once = with(spaced_thai, input);
        let twice = with(spaced_thai, &once);
        assert_eq!(once, want, "first pass for {input:?}");
        assert_eq!(twice, once, "second pass not stable for {input:?}");
    }
}
