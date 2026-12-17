//! Pieces, repair spans, repeated leading vowels, impossible marks, and
//! per-point changes on tagged pieces.

use thai_tidy::{normalize_pieces, normalize_report, normalize_with, FixKind, Level, Options};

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
    assert!(fixes
        .iter()
        .any(|f| f.kind == FixKind::TagMoved && f.kind.level() == Level::Check));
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
        let f = fixes
            .iter()
            .find(|f| f.kind == kind)
            .expect("repair missing");
        assert_eq!(
            text[f.byte_index..f.byte_index + f.byte_len]
                .chars()
                .count(),
            f.char_len
        );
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
    let f = fixes
        .iter()
        .find(|f| f.kind == FixKind::Reordered)
        .expect("repair missing");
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
    assert_eq!(
        count(&first_fixes),
        count(&second_fixes),
        "{first_fixes:?} vs {second_fixes:?}"
    );
}

#[test]
fn impossible_marks_are_reported_without_changing_text() {
    let o = Options::encoding_only();
    for bad in [
        // Above + below (both orders)
        "ก\u{0E34}\u{0E39}", // กิู
        "ก\u{0E39}\u{0E34}", // กูิ
        "ก\u{0E31}\u{0E38}", // กัุ
        "ก\u{0E38}\u{0E31}", // กุั
        // Above + phinthu (both orders)
        "ก\u{0E34}\u{0E3A}", // กิฺ
        "ก\u{0E3A}\u{0E34}", // กฺิ
        // Sara am + above or below (both orders)
        "ก\u{0E34}\u{0E33}", // กิำ
        "ก\u{0E33}\u{0E34}", // กำิ
        "ก\u{0E38}\u{0E33}", // กุำ
        "ก\u{0E33}\u{0E38}", // กำุ
        // Mai tai khu + tone (both orders)
        "ก\u{0E47}\u{0E48}", // ก็่
        "ก\u{0E48}\u{0E47}", // ก่็
    ] {
        // normalize: left untouched and borrowed
        assert_eq!(thai_tidy::normalize(bad), bad, "normalize changed {bad:?}");
        assert!(
            matches!(normalize_with(bad, o), std::borrow::Cow::Borrowed(_)),
            "normalize_with allocated for {bad:?}"
        );

        // normalize_report: unchanged text, only ImpossibleMarks (Unfixed), no Reordered
        let (out, fixes) = normalize_report(bad, o);
        assert_eq!(out, bad, "normalize_report changed {bad:?}");
        assert_eq!(fixes.len(), 1, "{bad:?}: {fixes:?}");
        assert_eq!(
            fixes[0].kind,
            FixKind::ImpossibleMarks,
            "{bad:?}: {fixes:?}"
        );
        assert_eq!(fixes[0].kind.level(), Level::Unfixed);
        assert_eq!(
            (fixes[0].char_index, fixes[0].char_len),
            (0, bad.chars().count())
        );

        // normalize_changes: one Unfixed change proposing no new text
        let (ch_out, changes) = thai_tidy::normalize_changes(bad, o);
        assert_eq!(ch_out, bad, "normalize_changes changed {bad:?}");
        assert_eq!(changes.len(), 1, "{bad:?}: {changes:?}");
        assert_eq!(changes[0].level(), Level::Unfixed, "{bad:?}: {changes:?}");
        assert_eq!(changes[0].replacement, bad, "{bad:?}: {changes:?}");
        assert_eq!(changes[0].fixes.len(), 1, "{bad:?}: {changes:?}");
        assert_eq!(changes[0].fixes[0].kind, FixKind::ImpossibleMarks);
    }

    // normalize_pieces: split impossible cluster stays in its pieces, no TagMoved
    let split_bad = ["ก", "\u{0E34}", "\u{0E39}"]; // ก | ิ | ู
    let (pieces_out, pieces_fixes) = normalize_pieces(&split_bad, o);
    assert_eq!(pieces_out, split_bad);
    assert_eq!(pieces_fixes.len(), 1, "{pieces_fixes:?}");
    assert_eq!(pieces_fixes[0].kind, FixKind::ImpossibleMarks);

    // Decomposed sara am (ํ + า) followed by an upper vowel is an impossible
    // cluster (sara am + upper vowel): left verbatim after PDF decoding, even
    // when drop_orphan_marks is on.
    let drop_opts = Options::encoding_only().drop_orphan_marks(true);
    let (pdf_out, pdf_fixes) = normalize_report("ก\u{0E4D}า\u{F885}", drop_opts);
    assert_eq!(pdf_out, "ก\u{0E4D}า\u{0E34}");
    assert!(pdf_fixes.iter().any(|f| f.kind == FixKind::PdfCode));
    assert!(pdf_fixes.iter().any(|f| f.kind == FixKind::ImpossibleMarks));
    assert!(!pdf_fixes.iter().any(|f| matches!(
        f.kind,
        FixKind::Reordered | FixKind::SaraAmComposed | FixKind::OrphanMarkRemoved
    )));
    assert!(matches!(
        normalize_with(&pdf_out, drop_opts),
        std::borrow::Cow::Borrowed(_)
    ));

    // Correct Thai words must never trigger ImpossibleMarks.
    for good in ["ก็", "กิ่ง", "ปู่", "น้ำ", "ที่", "กุ้ง", "ฤๅ", "สิทธิ์", "พฺรหฺม"]
    {
        let (_, fixes) = normalize_report(good, o);
        assert!(
            fixes.iter().all(|f| f.kind != FixKind::ImpossibleMarks),
            "{good:?}: {fixes:?}"
        );
    }
}

#[test]
fn pieces_changes_apply_one_by_one_and_handle_cross_piece_fixes() {
    let pieces = ["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"];
    let (fixed, changes) = thai_tidy::normalize_pieces_changes(&pieces, Options::new());
    assert_eq!(fixed, ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]);
    assert_eq!(changes.len(), 3, "{changes:?}");
    assert_eq!(changes[0].piece, 0);
    assert_eq!(changes[1].piece, 1);
    assert_eq!(changes[1].piece_byte_index, 0);
    assert_eq!(changes[2].piece, 2);

    // Applying just change 1 leaves pieces 0 and 2 untouched.
    assert_eq!(
        changes[1].apply_to_pieces(&pieces),
        ["เด็กๆ", "แม่", "ข\u{0E49}\u{0E35}"]
    );

    // Cross-piece syllable: replacement lands in piece 0, later pieces cleared, TagMoved present.
    let split = ["ข", "\u{0E49}", "\u{0E35}"];
    let (fixed_split, split_changes) = thai_tidy::normalize_pieces_changes(&split, Options::new());
    assert_eq!(fixed_split, ["ข\u{0E35}\u{0E49}", "", ""]);
    assert_eq!(split_changes.len(), 1, "{split_changes:?}");
    assert_eq!(split_changes[0].piece, 0);
    assert!(split_changes[0]
        .fixes
        .iter()
        .any(|f| f.kind == FixKind::TagMoved));
    assert_eq!(
        split_changes[0].apply_to_pieces(&split),
        ["ข\u{0E35}\u{0E49}", "", ""]
    );
}

#[test]
fn pieces_changes_preserve_tags_when_nothing_moved_across_pieces() {
    let cases: &[(&[&str], Options, &[&str])] = &[
        (
            &["ขนม", "ฯ", "ลฯ", "มากมาย"],
            Options::new().paiyan_spacing(true),
            &["ขนม", " ฯ", "ลฯ ", "มากมาย"],
        ),
        (&["10:30", "P", "M"], Options::new(), &["10:30", " P", "M"]),
        (
            &["กรุงเทพ", " ", "ฯ"],
            Options::new().paiyan_spacing(true),
            &["กรุงเทพ", "", "ฯ"],
        ),
        (&["ไป", " ", " "], Options::subtitle(), &["ไป", "", ""]),
        (
            &["ก", "\u{0E34}", "\u{0E39}"],
            Options::encoding_only(),
            &["ก", "\u{0E34}", "\u{0E39}"],
        ),
    ];
    for &(pieces, opts, want) in cases {
        let (fixed, changes) = thai_tidy::normalize_pieces_changes(pieces, opts);
        assert_eq!(fixed, want, "pieces={pieces:?}");
        for c in &changes {
            assert!(
                !c.fixes.iter().any(|f| f.kind == FixKind::TagMoved),
                "unexpected TagMoved for {pieces:?}: {c:?}"
            );
        }
        let mut rebuilt: Vec<String> = pieces.iter().map(|s| (*s).to_string()).collect();
        for c in changes.iter().rev() {
            rebuilt = c.apply_to_pieces(&rebuilt);
        }
        assert_eq!(
            rebuilt, want,
            "apply_to_pieces mismatch for {pieces:?}: {changes:?}"
        );
    }
}
