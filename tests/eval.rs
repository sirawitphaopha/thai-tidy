//! Regression tests for the problems found in the 0.5.1 review
//! (problems 1 to 12 of that review).
//! The first nine tests use only what 0.5.1 already had, and seven of them
//! failed on it (the other two guard against going backwards). The tests
//! after them cover what this round added: pieces, warning levels, quote
//! scope and the length of each repair.

use thai_tidy::{normalize_report, normalize_with, Digits, Options};

fn novel(text: &str) -> String {
    normalize_with(text, Options::novel()).into_owned()
}

fn stable(o: Options, text: &str) {
    let once = normalize_with(text, o).into_owned();
    let twice = normalize_with(&once, o).into_owned();
    assert_eq!(once, twice, "not stable for {text:?}");
}

// Review problem 1: an inch or foot mark after a number is not a quotation mark.

#[test]
fn inch_mark_after_a_number_is_left_alone() {
    assert_eq!(novel("จอ 24\" ราคา \"ถูก\" มาก"), "จอ 24\" ราคา “ถูก” มาก");
    stable(Options::novel(), "จอ 24\" ราคา \"ถูก\" มาก");
}

#[test]
fn feet_and_inches_are_left_alone() {
    assert_eq!(novel("สูง 5'10\" ครับ"), "สูง 5'10\" ครับ");
    stable(Options::novel(), "สูง 5'10\" ครับ");
}

#[test]
fn a_closing_quote_after_a_number_still_closes() {
    assert_eq!(novel("ราคา \"100\" บาท"), "ราคา “100” บาท");
    assert_eq!(novel("เขาว่า \"อีก 5 นาที\" แล้วไป"), "เขาว่า “อีก 5 นาที” แล้วไป");
}

// Review problem 2: the joiner inside an emoji sequence is part of the emoji.

#[test]
fn emoji_joiners_are_kept() {
    let family = "ครอบครัว 👨\u{200D}👩\u{200D}👧 ไปเที่ยว";
    assert_eq!(novel(family), family);
    let flag = "ธง 🏳\u{FE0F}\u{200D}🌈 สวย";
    assert_eq!(novel(flag), flag);
}

#[test]
fn emoji_joiners_with_arrows_are_kept() {
    // Unicode 15.1 head-shaking emoji use ZWJ with U+2194 / U+2195
    let horiz = "ส่ายหน้า 🙂\u{200D}\u{2194}\u{FE0F} ไม่เอา";
    assert_eq!(novel(horiz), horiz);
    let vert = "พยักหน้า 🙂\u{200D}\u{2195}\u{FE0F} ตกลง";
    assert_eq!(novel(vert), vert);
}

#[test]
fn other_invisible_characters_are_still_removed() {
    assert_eq!(novel("แม่\u{200B}น้ำ"), "แม่น้ำ");
    assert_eq!(novel("ไป\u{200D}กัน"), "ไปกัน"); // a joiner between Thai letters
}

// Review problem 6: a no-break space before mai yamok counts as its space.

#[test]
fn no_break_space_before_yamok_is_enough() {
    let text = "เด็ก\u{00A0}ๆ ชอบ";
    assert_eq!(normalize_with(text, Options::new()), text);
}

// Review problem 7: mai yamok just inside a straight opening quote.

#[test]
fn yamok_right_after_a_straight_opening_quote() {
    assert_eq!(normalize_with("\"ๆ\"", Options::new()), "\"ๆ\"");
    assert_eq!(normalize_with("'ๆ'", Options::new()), "'ๆ'");
}

// Review problem 9: repairs are listed in the order they appear in the text.

#[test]
fn repairs_are_listed_in_text_order() {
    let (_, fixes) = normalize_report("เเม่\u{200B}น้ำ ไปๆ", Options::novel());
    let positions: Vec<usize> = fixes.iter().map(|f| f.byte_index).collect();
    let mut sorted = positions.clone();
    sorted.sort_unstable();
    assert_eq!(positions, sorted);
}

// Review problem 10: digits that are part of an English word or code stay as they are.

#[test]
fn digits_inside_english_words_are_left_alone() {
    let thai = Options::new().digits(Digits::Thai);
    assert_eq!(
        normalize_with("COVID-19 x265 1080p H.264 ตอน 3", thai),
        "COVID-19 x265 1080p H.264 ตอน ๓"
    );
    assert_eq!(normalize_with("พ.ศ. 2569 เวลา 12:30", thai), "พ.ศ. ๒๕๖๙ เวลา ๑๒:๓๐");
    stable(thai, "COVID-19 x265 1080p H.264 ตอน 3");

    let arabic = Options::new().digits(Digits::Arabic);
    assert_eq!(normalize_with("ตอน ๓", arabic), "ตอน 3");
}

#[test]
fn times_convert_unless_english_letters_touch_them() {
    let thai = Options::new().digits(Digits::Thai);
    // a time on its own, or with Thai around it, converts whole
    assert_eq!(normalize_with("เวลา 10:30 น.", thai), "เวลา ๑๐:๓๐ น.");
    assert_eq!(normalize_with("10.30 น.", thai), "๑๐.๓๐ น.");
    // letters joined to the time make it a code: the whole block stays
    // (with the AM PM space off, so only the digits are looked at)
    let thai_only = thai.space_before_am_pm(false);
    assert_eq!(normalize_with("นัด 10:30PM นะ", thai_only), "นัด 10:30PM นะ");
    assert_eq!(normalize_with("นัด 10:30am นะ", thai_only), "นัด 10:30am นะ");
    stable(thai_only, "นัด 10:30PM นะ");
    // the other way the same: Thai digits joined to English letters stay
    let arabic = Options::new().digits(Digits::Arabic);
    assert_eq!(normalize_with("เวลา ๑๐:๓๐ น.", arabic), "เวลา 10:30 น.");
    assert_eq!(normalize_with("๑๐:๓๐PM", arabic.space_before_am_pm(false)), "๑๐:๓๐PM");
}
// ---- New in this round: pieces, warning levels, quote scope ---------------

use thai_tidy::{normalize_pieces, FixKind, Level, QuoteScope};

// Review problem 5: dialogue that spans two lines of one subtitle event.

#[test]
fn quotes_can_pair_across_lines() {
    let event = "\"ไปกัน\nเร็วเข้า\"";
    let o = Options::novel().quote_scope(QuoteScope::Text);
    assert_eq!(normalize_with(event, o), "“ไปกัน\nเร็วเข้า”");
    stable(o, event);
    // The default still starts again on every line; a mark left open is
    // left as typed instead of being turned by guess.
    assert_eq!(novel("\"ลืมปิด\n\"ไป\" เขาว่า"), "\"ลืมปิด\n“ไป” เขาว่า");
}

// Review problem 8: a guess is reported differently from a certain fix.

#[test]
fn guesses_and_certain_fixes_have_different_kinds() {
    let (out, fixes) = normalize_report("ก\u{0E48}\u{0E49}", Options::encoding_only());
    assert_eq!(out, "ก\u{0E49}");
    assert_eq!(fixes.len(), 1);
    assert_eq!(fixes[0].kind, FixKind::ConflictingMarks);
    assert_eq!(fixes[0].kind.level(), Level::Check);

    let (out, fixes) = normalize_report("ก\u{0E34}\u{0E35}", Options::encoding_only());
    assert_eq!(out, "ก\u{0E35}");
    assert_eq!(fixes[0].kind, FixKind::ConflictingMarks);

    let (out, fixes) = normalize_report("ก\u{0E48}\u{0E48}", Options::encoding_only());
    assert_eq!(out, "ก\u{0E48}");
    assert_eq!(fixes[0].kind, FixKind::DuplicateMark);
    assert_eq!(fixes[0].kind.level(), Level::Sure);
}

// Level 3 warnings: wrong, but left alone and reported.

#[test]
fn orphan_marks_are_reported_but_left_alone() {
    for text in ["\u{0E48}ก", "ไป \u{0E49}ว", "เ\u{0E48}า", "\u{0E33}"] {
        let (out, fixes) = normalize_report(text, Options::encoding_only());
        assert_eq!(out, text);
        assert_eq!(fixes.len(), 1, "{text:?} {fixes:?}");
        assert_eq!(fixes[0].kind, FixKind::OrphanMark);
        assert_eq!(fixes[0].kind.level(), Level::Unfixed);
        assert!(matches!(normalize_with(text, Options::encoding_only()), std::borrow::Cow::Borrowed(_)));
    }
}

#[test]
fn repeated_leading_vowels_are_reported_but_left_alone() {
    for text in ["โโรงเรียน", "ไไป", "ใใจ", "แแม่"] {
        let (out, fixes) = normalize_report(text, Options::encoding_only());
        assert_eq!(out, text);
        assert_eq!(fixes.len(), 1, "{text:?} {fixes:?}");
        assert_eq!(fixes[0].kind, FixKind::RepeatedLeadingVowel);
        assert_eq!(fixes[0].kind.level(), Level::Unfixed);
    }
}

#[test]
fn correct_text_has_no_warnings() {
    let (_, fixes) = normalize_report("แม่น้ำ ศักดิ์สิทธิ์ ฤๅษี พันธุ์ ปู่ ขี้ เก๋ง", Options::encoding_only());
    assert!(fixes.is_empty(), "{fixes:?}");
}

// Pieces: the caller hides its tags and passes the text between them.

#[test]
fn pieces_come_back_fixed_and_in_the_same_number() {
    let (pieces, fixes) = normalize_pieces(&["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"], Options::new());
    assert_eq!(pieces, ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]);
    let pieces_hit: Vec<usize> = fixes.iter().map(|f| f.piece).collect();
    assert_eq!(pieces_hit, [0, 1, 2]);
    assert_eq!(fixes[1].piece_byte_index, 0); // เเ starts piece 1
}

#[test]
fn a_syllable_cut_by_a_tag_moves_to_its_consonant() {
    // ข {\b1} ไม้โท {\b0} สระอี : the tone mark was typed before the vowel.
    let (pieces, fixes) = normalize_pieces(&["ข", "\u{0E49}", "\u{0E35}"], Options::new());
    assert_eq!(pieces, ["ข\u{0E35}\u{0E49}", "", ""]);
    assert!(fixes.iter().any(|f| f.kind == FixKind::TagMoved && f.kind.level() == Level::Check));
    assert!(fixes.iter().any(|f| f.kind == FixKind::Reordered));
}

#[test]
fn a_correct_syllable_cut_by_a_tag_stays_where_it_is() {
    // ก {\b1} ไม้เอก {\b0} : already right, nothing moves.
    let (pieces, fixes) = normalize_pieces(&["ก", "\u{0E48}", "า"], Options::new());
    assert_eq!(pieces, ["ก", "\u{0E48}", "า"]);
    assert!(fixes.is_empty(), "{fixes:?}");
}

#[test]
fn empty_and_untouched_pieces_are_kept() {
    let (pieces, fixes) = normalize_pieces(&["", "Hello", "", "แม่น้ำ", ""], Options::new());
    assert_eq!(pieces, ["", "Hello", "", "แม่น้ำ", ""]);
    assert!(fixes.is_empty());
    let none: [&str; 0] = [];
    assert!(normalize_pieces(&none, Options::new()).0.is_empty());
}

#[test]
fn pieces_with_quotes_split_across_tags() {
    // {\i1}"ไปกัน{\i0} เร็ว"  -> quotes pair across the tag.
    let (pieces, _) = normalize_pieces(&["\"ไปกัน", " เร็ว\""], Options::novel());
    assert_eq!(pieces, ["“ไปกัน", " เร็ว”"]);
}

// Review idea 17: every repair says how long a stretch of the
// input it covers, so a subtitle editor can highlight it.

#[test]
fn every_repair_says_how_long_it_is() {
    let text = "เเม่ น\u{0E33}\u{0E49}ตา จบ..... \u{0E48}ก";
    let (_, fixes) = normalize_report(text, Options::novel());
    let span = |kind: FixKind| {
        let f = fixes.iter().find(|f| f.kind == kind).expect("repair missing");
        assert_eq!(text[f.byte_index..f.byte_index + f.byte_len].chars().count(), f.char_len);
        &text[f.byte_index..f.byte_index + f.byte_len]
    };
    assert_eq!(span(FixKind::DoubleSaraE), "เเ");
    assert_eq!(span(FixKind::Reordered), "น\u{0E33}\u{0E49}");
    assert_eq!(span(FixKind::Ellipsis), ".....");
    assert_eq!(span(FixKind::OrphanMark), "\u{0E48}");
}

#[test]
fn spans_in_pieces_point_into_their_piece() {
    let pieces = ["ข", "\u{0E49}", "\u{0E35}"];
    let (_, fixes) = normalize_pieces(&pieces, Options::new());
    let f = fixes.iter().find(|f| f.kind == FixKind::Reordered).expect("repair missing");
    assert_eq!(f.char_len, 3); // the whole syllable, across the cuts
    assert_eq!(f.piece, 0);
}

#[test]
fn triple_repeated_leading_vowel_is_one_report_and_change() {
    let (out, fixes) = normalize_report("โโโ", Options::encoding_only());
    assert_eq!(out, "โโโ");
    assert_eq!(fixes.len(), 1, "{fixes:?}");
    assert_eq!(fixes[0].kind, FixKind::RepeatedLeadingVowel);
    assert_eq!((fixes[0].char_index, fixes[0].char_len), (0, 3));

    let (_, changes) = thai_tidy::normalize_changes("โโโ", Options::encoding_only());
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!((changes[0].char_index, changes[0].char_len), (0, 3));
    for f in &changes[0].fixes {
        assert!(
            f.char_index >= changes[0].char_index
                && f.char_index + f.char_len <= changes[0].char_index + changes[0].char_len,
            "{f:?} outside {:?}",
            changes[0]
        );
    }

    // double sara e turning into sara ae next to another sara ae reports consistently
    let (once, first_fixes) = normalize_report("เเแแม่", Options::encoding_only());
    let (_, second_fixes) = normalize_report(&once, Options::encoding_only());
    let count = |v: &[thai_tidy::Fix]| {
        v.iter()
            .filter(|f| f.kind == FixKind::RepeatedLeadingVowel)
            .count()
    };
    assert_eq!(count(&first_fixes), 1, "{first_fixes:?}");
    assert_eq!(count(&first_fixes), count(&second_fixes), "{first_fixes:?} vs {second_fixes:?}");
}
