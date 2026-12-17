//! Lines shaped like real mistakes: subtitle lines typed in a hurry and text
//! read from picture subtitles by OCR. Written for these tests (no text
//! copied from anyone's subtitles or books), each with its expected fix.

use thai_tidy::{
    normalize_pieces, normalize_report, normalize_with, Ellipsis, FixKind, Level, Options,
};

#[test]
fn typed_subtitle_lines() {
    let o = Options::encoding_only();
    let cases = [
        ("ฉันจะไปเเล้วนะ", "ฉันจะไปแล้วนะ"),
        ("น\u{0E33}\u{0E49}ตาไหล", "น\u{0E49}\u{0E33}ตาไหล"),
        ("ข\u{0E49}\u{0E35}เกียจจริง", "ข\u{0E35}\u{0E49}เกียจจริง"),
        ("ป\u{0E48}\u{0E39}ไปไหน", "ป\u{0E39}\u{0E48}ไปไหน"),
        ("เเต่เเรก", "แต่แรก"),
    ];
    for (typed, want) in cases {
        assert_eq!(normalize_with(typed, o), want, "{typed:?}");
    }
}

#[test]
fn ocr_lines() {
    let o = Options::encoding_only();
    // OCR often splits sara am and repeats a mark it saw twice.
    let cases = [
        ("น\u{0E49}\u{0E4D}\u{0E32}", "น\u{0E49}\u{0E33}"),
        ("ม\u{0E48}\u{0E48}ใช\u{0E49}", "ม\u{0E48}ใช\u{0E49}"),
        (
            "ท\u{0E35}\u{0E48}\u{0E48}น\u{0E35}\u{0E48}",
            "ท\u{0E35}\u{0E48}น\u{0E35}\u{0E48}",
        ),
    ];
    for (read, want) in cases {
        assert_eq!(normalize_with(read, o), want, "{read:?}");
    }
    // A tone mark the OCR put on its own after a space cannot be placed.
    let (out, fixes) = normalize_report("ไม \u{0E49}เป็นไร", o);
    assert_eq!(out, "ไม \u{0E49}เป็นไร");
    assert!(fixes
        .iter()
        .any(|f| f.kind == FixKind::OrphanMark && f.kind.level() == Level::Unfixed));
}

#[test]
fn an_ass_line_with_tags_hidden_by_the_caller() {
    // {\an8}{\i1}เด็กๆ{\i0} วิ่งเเข่ง{\b1}กัน{\b0}... with every tag taken out.
    let (pieces, fixes) = normalize_pieces(&["", "เด็กๆ", " วิ่งเเข่ง", "กัน", "..."], Options::new());
    assert_eq!(pieces, ["", "เด็ก ๆ", " วิ่งแข่ง", "กัน", "..."]);
    assert!(
        fixes.iter().all(|f| f.kind.level() == Level::Sure),
        "{fixes:?}"
    );
}

#[test]
fn an_ellipsis_across_pieces_asks_for_the_tag_to_be_checked() {
    let spaced = Options::new().spaced_dots(true).ellipsis(Ellipsis::Char);
    // ASS line: ไปนอน. {\i1}. .{\i0} จบ  (tags hidden by the caller)
    let (pieces, fixes) = normalize_pieces(&["ไปนอน. ", ". .", " จบ"], spaced);
    assert_eq!(pieces, ["ไปนอน…", "", " จบ"]);
    assert!(
        fixes
            .iter()
            .any(|f| f.kind == FixKind::TagMoved && f.kind.level() == Level::Check),
        "{fixes:?}"
    );
    assert!(
        fixes.iter().any(|f| f.kind == FixKind::Ellipsis),
        "{fixes:?}"
    );

    // three dots in a row, cut by a tag, the same
    let chars = Options::new().ellipsis(Ellipsis::Char);
    let (pieces, fixes) = normalize_pieces(&["รอ.", ".."], chars);
    assert_eq!(pieces, ["รอ…", ""]);
    assert!(
        fixes.iter().any(|f| f.kind == FixKind::TagMoved),
        "{fixes:?}"
    );

    // inside one piece nothing moves, so nothing to check
    let (_, fixes) = normalize_pieces(&["รอ...", "ไป"], chars);
    assert!(
        fixes.iter().all(|f| f.kind != FixKind::TagMoved),
        "{fixes:?}"
    );
    let (_, fixes) = normalize_pieces(&["ไปนอน. . .", " จบ"], spaced);
    assert!(
        fixes.iter().all(|f| f.kind != FixKind::TagMoved),
        "{fixes:?}"
    );
}

#[test]
fn double_sara_e_across_pieces_asks_for_the_tag_to_be_checked() {
    let (pieces, fixes) = normalize_pieces(&["เ", "เม่"], Options::new());
    assert_eq!(pieces, ["แ", "ม่"]);
    assert!(
        fixes
            .iter()
            .any(|f| f.kind == FixKind::TagMoved && f.kind.level() == Level::Check),
        "{fixes:?}"
    );
    assert!(
        fixes.iter().any(|f| f.kind == FixKind::DoubleSaraE),
        "{fixes:?}"
    );

    // inside one piece nothing moves
    let (_, fixes) = normalize_pieces(&["เเม่", "ไป"], Options::new());
    assert!(
        fixes.iter().all(|f| f.kind != FixKind::TagMoved),
        "{fixes:?}"
    );
}
