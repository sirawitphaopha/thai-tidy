//! Odd spaces, space collapsing, trailing spaces, and paiyan spacing.

use thai_tidy::{normalize_report, normalize_with, FixKind, Options};

fn with(o: Options, text: &str) -> String {
    normalize_with(text, o).into_owned()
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

// ---- Trailing spaces -----------------------------------------------------------

#[test]
fn trim_trailing_spaces_in_subtitle_preset() {
    let sub = Options::subtitle();
    assert!(sub.trim_trailing_spaces);
    assert!(!Options::new().trim_trailing_spaces);
    assert!(!Options::novel().trim_trailing_spaces);
    assert!(!Options::encoding_only().trim_trailing_spaces);

    assert_eq!(with(sub, "ไปกัน  \nเร็วเข้า\t"), "ไปกัน\nเร็วเข้า");
    assert_eq!(with(sub, "เด็กๆ \n"), "เด็ก ๆ\n");
    assert_eq!(with(sub, "เด็ก ๆ\n"), "เด็ก ๆ\n");
    assert_eq!(with(sub, "ไป  \r\n"), "ไป\r\n");
    assert_eq!(with(sub, "ไป\u{00A0}\t \nมา\u{3000}"), "ไป\nมา");
    // off by default in Options::new()
    assert_eq!(with(Options::new(), "ไปกัน  \nเร็วเข้า\t"), "ไปกัน  \nเร็วเข้า\t");

    // reported as TrailingSpace (Sure) covering the removed whitespace
    let input = "ไป  \t\nมา ";
    let (out, fixes) = normalize_report(input, sub);
    assert_eq!(out, "ไป\nมา");
    let ts: Vec<&thai_tidy::Fix> = fixes
        .iter()
        .filter(|f| f.kind == FixKind::TrailingSpace)
        .collect();
    assert_eq!(ts.len(), 2, "{fixes:?}");
    assert_eq!(ts[0].kind.level(), thai_tidy::Level::Sure);
    assert_eq!(
        &input[ts[0].byte_index..ts[0].byte_index + ts[0].byte_len],
        "  \t"
    );
    assert_eq!(
        &input[ts[1].byte_index..ts[1].byte_index + ts[1].byte_len],
        " "
    );
}

#[test]
fn trim_trailing_spaces_toggles_on_every_preset_and_respects_pieces() {
    for base in [
        Options::encoding_only(),
        Options::new(),
        Options::novel(),
        Options::subtitle(),
    ] {
        assert_eq!(with(base.trim_trailing_spaces(true), "ไป  \n"), "ไป\n");
        assert_eq!(with(base.trim_trailing_spaces(false), "ไป \n"), "ไป \n");
    }
    // normalize_pieces must NOT strip trailing spaces of a piece followed by another piece on the same line
    let (pieces, fixes) = thai_tidy::normalize_pieces(&["ไป ", "มา  "], Options::subtitle());
    assert_eq!(pieces, ["ไป ", "มา"]);
    assert_eq!(fixes.len(), 1, "{fixes:?}");
    assert_eq!(fixes[0].kind, FixKind::TrailingSpace);
    assert_eq!(fixes[0].piece, 1);
}

// ---- Paiyan (ฯ and ฯลฯ) --------------------------------------------------------

#[test]
fn paiyan_spacing_rules() {
    for base in [
        Options::encoding_only(),
        Options::new(),
        Options::novel(),
        Options::subtitle(),
    ] {
        assert!(!base.paiyan_spacing);
    }
    let o = Options::new().paiyan_spacing(true);

    // ฯลฯ gets spaces on both sides, except at line/phrase edges
    assert_eq!(with(o, "ขนมฯลฯมากมาย"), "ขนม ฯลฯ มากมาย");
    assert_eq!(with(o, "ขนม ฯลฯ มากมาย"), "ขนม ฯลฯ มากมาย");
    assert_eq!(with(o, "ฯลฯ มากมาย"), "ฯลฯ มากมาย");
    assert_eq!(with(o, "ขนมฯลฯ"), "ขนม ฯลฯ");
    assert_eq!(with(o, "(ฯลฯ)"), "(ฯลฯ)");
    assert_eq!(with(o, "ขนมฯลฯ."), "ขนม ฯลฯ.");
    assert_eq!(with(o, "“ขนมฯลฯ”"), "“ขนม ฯลฯ”");

    // standalone ฯ attaches to preceding word and spaces after when followed by a word
    assert_eq!(with(o, "กรุงเทพ ฯ เป็นเมือง"), "กรุงเทพฯ เป็นเมือง");
    assert_eq!(with(o, "กรุงเทพฯเป็นเมือง"), "กรุงเทพฯ เป็นเมือง");
    assert_eq!(with(o, "กรุงเทพ ฯเป็นเมือง"), "กรุงเทพฯ เป็นเมือง");
    assert_eq!(with(o, "กรุงเทพฯ"), "กรุงเทพฯ");
    assert_eq!(with(o, "(กรุงเทพฯ)"), "(กรุงเทพฯ)");

    // ฯพณฯ is never touched
    for untouched in ["ฯพณฯ", "ฯพณฯ นายกรัฐมนตรี", "ถึง ฯพณฯ ท่าน", "ฯพณฯท่าน"]
    {
        assert_eq!(with(o, untouched), untouched, "{untouched}");
    }

    // multiple spaces around ฯลฯ collapse only when collapse_spaces is on
    assert_eq!(with(o, "ขนม  ฯลฯ  มากมาย"), "ขนม  ฯลฯ  มากมาย");
    assert_eq!(
        with(o.collapse_spaces(true), "ขนม  ฯลฯ  มากมาย"),
        "ขนม ฯลฯ มากมาย"
    );

    // report kind and level
    let (out, fixes) = normalize_report("ขนมฯลฯมากมาย", o);
    assert_eq!(out, "ขนม ฯลฯ มากมาย");
    assert_eq!(fixes.len(), 1, "{fixes:?}");
    assert_eq!(fixes[0].kind, FixKind::PaiyanSpacing);
    assert_eq!(fixes[0].kind.level(), thai_tidy::Level::Sure);
}

#[test]
fn paiyan_spacing_toggles_on_every_preset() {
    for base in [
        Options::encoding_only(),
        Options::new(),
        Options::novel(),
        Options::subtitle(),
    ] {
        assert_eq!(
            with(base.paiyan_spacing(true), "ขนมฯลฯมากมาย"),
            "ขนม ฯลฯ มากมาย"
        );
        assert_eq!(
            with(base.paiyan_spacing(false), "ขนมฯลฯมากมาย"),
            "ขนมฯลฯมากมาย"
        );
    }
}
