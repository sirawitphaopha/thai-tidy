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
    assert_eq!((o.ellipsis, o.quotes, o.digits), (Ellipsis::Keep, Quotes::Keep, Digits::Keep));
    // Encoding repaired, invisible and odd spaces cleaned, spaces single,
    // ๆ spaced; three dots, straight quotes and Thai digits stay.
    let line = "ตอน ๑ เเม่\u{200B}บอกว่า\u{00A0}เด็กๆ  \"ไปนอน...\"";
    assert_eq!(with(o, line), "ตอน ๑ แม่บอกว่า เด็ก ๆ \"ไปนอน...\"");
}

// ---- Spaced dots ---------------------------------------------------------------

#[test]
fn spaced_dots_are_off_in_every_preset() {
    for o in [Options::encoding_only(), Options::new(), Options::novel(), Options::subtitle()] {
        assert!(!o.spaced_dots);
    }
    assert_eq!(with(Options::novel(), "รอก่อน. . ."), "รอก่อน. . .");
}

#[test]
fn spaced_dots_become_one_ellipsis_in_the_chosen_style() {
    let text = "รอก่อน. . . แล้วค่อยไป";
    assert_eq!(with(Options::new().spaced_dots(true), text), "รอก่อน... แล้วค่อยไป");
    assert_eq!(with(Options::novel().spaced_dots(true), text), "รอก่อน… แล้วค่อยไป");
    assert_eq!(with(Options::new().spaced_dots(true), "ไป . . . . มา"), "ไป ... มา");
    let (_, fixes) = normalize_report(text, Options::new().spaced_dots(true));
    assert_eq!(fixes[0].kind, FixKind::Ellipsis);
    assert_eq!((fixes[0].char_index, fixes[0].char_len), (6, 5));
}

#[test]
fn spaced_dots_leave_lists_initials_and_pairs_alone() {
    let o = Options::novel().spaced_dots(true).ellipsis(Ellipsis::Keep);
    for s in ["ข้อ 1. 2. 3. จบ", "Mr. A. B. C. Smith", "จบ. .", "ไป. . ..", "ไป.. . ."] {
        assert_eq!(with(o, s), s, "{s:?}");
    }
}

#[test]
fn spaced_dots_with_wide_gaps_follow_the_space_options() {
    let text = "รอ.  .  .";
    // Gaps of two spaces count only when spaces are being collapsed.
    assert_eq!(with(Options::new().spaced_dots(true), text), text);
    assert_eq!(with(Options::new().spaced_dots(true).collapse_spaces(true), text), "รอ...");
    // A no-break space counts only when look-alike spaces are made plain.
    let nbsp = "รอ.\u{00A0}.\u{00A0}.";
    assert_eq!(with(Options::new().spaced_dots(true), nbsp), nbsp);
    assert_eq!(with(Options::new().spaced_dots(true).unify_spaces(true), nbsp), "รอ...");
}

#[test]
fn every_preset_takes_every_option() {
    // The sets differ only in which options start on; each one can turn on
    // the rest.
    let subtitle = Options::subtitle().ellipsis(Ellipsis::Char).quotes(Quotes::Curly).digits(Digits::Arabic);
    assert_eq!(with(subtitle, "ตอน ๑ \"ไป...\""), "ตอน 1 “ไป…”");
    let novel = Options::novel().collapse_spaces(false).quotes(Quotes::Keep);
    assert_eq!(with(novel, "ไป  \"มา\""), "ไป  \"มา\"");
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
    for text in ["x265pm", "H.264am", "10pmx", "10amp", "3apple", "COVID-19pm", "10:30PMS", ":30pm", "0Am", "9pM"] {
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
    assert_eq!(with(Options::novel().space_before_am_pm(false), "10PM"), "10PM");
    assert_eq!(with(Options::encoding_only().space_before_am_pm(true), "10PM"), "10 PM");
}

#[test]
fn a_time_before_am_or_pm_keeps_its_digits() {
    let thai = Options::new().digits(Digits::Thai);
    assert_eq!(with(thai, "นัด 10:30 PM นะ"), "นัด 10:30 PM นะ");
    assert_eq!(with(thai, "นัด 10:30\u{00A0}p.m. นะ"), "นัด 10:30\u{00A0}p.m. นะ");
    assert_eq!(with(thai, "นัด 10:30PM นะ"), "นัด 10:30 PM นะ");
    // a time with no AM or PM after it still converts
    assert_eq!(with(thai, "เวลา 10:30 น."), "เวลา ๑๐:๓๐ น.");
    assert_eq!(with(thai, "ชั้น 3 amazing"), "ชั้น ๓ amazing");
}

#[test]
fn default_and_new_are_the_same() {
    assert_eq!(Options::default(), Options::new());
    assert_eq!(Options::new().yamok, Yamok::Spaced);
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

// ---- Quotes ------------------------------------------------------------------

#[test]
fn straight_quotes_become_curly() {
    let o = Options::new().quotes(Quotes::Curly);
    assert_eq!(with(o, "\"ไปกัน\" เขาว่า"), "“ไปกัน” เขาว่า");
}

#[test]
fn curly_works_for_thai_dialogue_without_spaces() {
    let o = Options::new().quotes(Quotes::Curly);
    assert_eq!(with(o, "เขาว่า\"ไป\"แล้วเดิน"), "เขาว่า“ไป”แล้วเดิน");
}

#[test]
fn wrong_way_curly_quotes_are_turned_around() {
    let o = Options::new().quotes(Quotes::Curly);
    assert_eq!(with(o, "“ไปกัน“ เขาว่า"), "“ไปกัน” เขาว่า");
    assert_eq!(with(o, "”ไปกัน” เขาว่า"), "“ไปกัน” เขาว่า");
    assert_eq!(with(o, "“ไป\" กับ \"มา”"), "“ไป” กับ “มา”");
}

#[test]
fn quote_pairs_restart_on_each_line() {
    // An unclosed quote on one line must not flip every quote after it,
    // and is itself left as typed.
    let o = Options::new().quotes(Quotes::Curly);
    assert_eq!(with(o, "\"ไม่ปิด\n\"ใหม่\""), "\"ไม่ปิด\n“ใหม่”");
}

#[test]
fn single_quotes_and_apostrophes() {
    let o = Options::new().quotes(Quotes::Curly);
    assert_eq!(with(o, "'คิดในใจ' don't"), "‘คิดในใจ’ don’t");
    assert_eq!(with(o, "คิด'ไป'ก่อน"), "คิด‘ไป’ก่อน");
}

#[test]
fn curly_quotes_become_straight() {
    let o = Options::new().quotes(Quotes::Straight);
    assert_eq!(with(o, "“ไป” ‘มา’"), "\"ไป\" 'มา'");
}

#[test]
fn correct_curly_dialogue_is_unchanged() {
    let o = Options::new().quotes(Quotes::Curly);
    let text = "“ไปไหนมา” แม่ถาม\n“ไปเรียนมาค่ะ” ลูกตอบ";
    assert!(is_normalized_with(text, o));
}

// ---- Spaces just inside quotes ------------------------------------------------

#[test]
fn tight_quotes_removes_inner_spaces() {
    let o = Options::encoding_only().tight_quotes(true);
    assert_eq!(with(o, "“ ไปกัน ” เขาว่า"), "“ไปกัน” เขาว่า");
    assert_eq!(with(o, "\"   ไปกัน\""), "\"ไปกัน\"");
    assert_eq!(with(o, "‘ คิดในใจ ’"), "‘คิดในใจ’");
}

#[test]
fn tight_quotes_keeps_spaces_outside() {
    let o = Options::encoding_only().tight_quotes(true);
    let text = "เขาว่า “ไปกัน” แล้วเดิน";
    assert!(is_normalized_with(text, o));
}

#[test]
fn tight_quotes_without_curly_keeps_the_quote_shape() {
    let o = Options::encoding_only().tight_quotes(true);
    assert_eq!(with(o, "\" ไป \""), "\"ไป\"");
}

#[test]
fn tight_quotes_with_curly_fixes_shape_and_spaces() {
    let o = Options::encoding_only()
        .tight_quotes(true)
        .quotes(Quotes::Curly);
    // four marks: straight open, wrong-way close, wrong-way open, straight close
    assert_eq!(with(o, "\" ไป“ ” มา \""), "“ไป” “มา”");
}

#[test]
fn tight_quotes_report() {
    let o = Options::encoding_only().tight_quotes(true);
    let (_, fixes) = normalize_report("“ ไป ”", o);
    let n = fixes
        .iter()
        .filter(|f| f.kind == FixKind::QuoteSpacing)
        .count();
    assert_eq!(n, 2);
}

#[test]
fn tight_quotes_leaves_apostrophes_alone() {
    let o = Options::encoding_only().tight_quotes(true);
    assert_eq!(with(o, "don't stop"), "don't stop");
}

// ---- Digits ------------------------------------------------------------------

#[test]
fn digits_both_ways() {
    let ar = Options::new().digits(Digits::Arabic);
    let th = Options::new().digits(Digits::Thai);
    assert_eq!(with(ar, "พ.ศ. ๒๕๖๙"), "พ.ศ. 2569");
    assert_eq!(with(th, "ตอนที่ 12"), "ตอนที่ ๑๒");
}

// ---- Spaces ------------------------------------------------------------------

#[test]
fn odd_spaces_become_plain() {
    let o = Options::new().unify_spaces(true);
    assert_eq!(with(o, "แม่\u{00A0}น้ำ"), "แม่ น้ำ");
    assert_eq!(with(o, "แม่\u{3000}น้ำ"), "แม่ น้ำ");
}

#[test]
fn repeated_spaces_collapse_but_line_breaks_and_tabs_stay() {
    let o = Options::new().collapse_spaces(true);
    assert_eq!(with(o, "ไป    กัน"), "ไป กัน");
    assert_eq!(with(o, "ไป\n\nกัน\tนะ"), "ไป\n\nกัน\tนะ");
}

#[test]
fn odd_space_next_to_plain_space_collapses() {
    let o = Options::new().unify_spaces(true).collapse_spaces(true);
    assert_eq!(with(o, "ไป \u{00A0} กัน"), "ไป กัน");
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
    for s in ["ก\u{0E48}\u{0E34}", "ก\u{0E48}\u{0E48}", "ก\u{0E4D}า\u{0E48}", "น\u{0E49}\u{0E33}"] {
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

// ---- Quotes with no partner ------------------------------------------------------

#[test]
fn a_quote_with_no_partner_in_reach_is_left_as_typed() {
    let novel = Options::novel();
    // dialogue that goes on to the next line: neither mark is turned the wrong way
    let text = "\"ไปกัน\nเร็วเข้า\"";
    assert_eq!(with(novel, text), text);
    let (_, fixes) = normalize_report(text, novel);
    assert!(fixes.iter().all(|f| f.kind != FixKind::Quote), "{fixes:?}");
    // with the whole text as the reach, the two pair up
    let across = novel.quote_scope(thai_tidy::QuoteScope::Text);
    assert_eq!(with(across, text), "\u{201C}ไปกัน\n" .to_owned() + "เร็วเข้า\u{201D}");
    // a pair on the line is still turned, a third mark with no partner is not
    assert_eq!(with(novel, "\"ก\" และ \"ข"), "\u{201C}ก\u{201D} และ \"ข");
    // single quotes the same; an apostrophe ahead is no partner
    assert_eq!(with(novel, "'ไปกัน don't"), "'ไปกัน don\u{2019}t");
    // straight quotes need no direction, so an unpaired curly one is still straightened
    let straight = Options::new().quotes(Quotes::Straight);
    assert_eq!(with(straight, "เร็วเข้า\u{201D}"), "เร็วเข้า\"");
}

// ---- Cases from the 0.1.7 review ------------------------------------------------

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
fn yamok_next_to_unpaired_quotes() {
    let novel = Options::novel();
    assert_eq!(with(novel, "\"ไปกัน\nเร็วๆ\""), "\"ไปกัน\nเร็ว ๆ\"");
    assert_eq!(with(novel, "\"ไปกัน\nเร็วๆ\u{201D}"), "\"ไปกัน\nเร็ว ๆ\u{201D}");
    assert_eq!(with(Options::new(), "เร็วๆ\u{201D}"), "เร็ว ๆ\u{201D}");
    assert_eq!(with(novel, "\"ๆ"), "\"ๆ");
    assert_eq!(with(novel, "\"เร็วๆ\""), "\u{201C}เร็ว ๆ\u{201D}");
}

#[test]
fn tight_quotes_report_covers_only_removed_spaces() {
    let o = Options::encoding_only().tight_quotes(true);
    let close_in = "\"ไป\u{00A0} \"";
    let (out, fixes) = normalize_report(close_in, o);
    assert_eq!(out, "\"ไป\u{00A0}\"");
    assert_eq!(fixes.len(), 1, "{fixes:?}");
    assert_eq!(fixes[0].kind, FixKind::QuoteSpacing);
    assert_eq!(&close_in[fixes[0].byte_index..fixes[0].byte_index + fixes[0].byte_len], " \"");

    let open_in = "\" \u{00A0}ไป\"";
    let (out, fixes) = normalize_report(open_in, o);
    assert_eq!(out, "\"\u{00A0}ไป\"");
    assert_eq!(fixes.len(), 1, "{fixes:?}");
    assert_eq!(fixes[0].kind, FixKind::QuoteSpacing);
    assert_eq!(&open_in[fixes[0].byte_index..fixes[0].byte_index + fixes[0].byte_len], " ");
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
