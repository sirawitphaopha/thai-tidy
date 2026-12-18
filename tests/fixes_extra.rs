//! Extra Thai encoding repairs: placeholder bases, repeated/mixed leading
//! vowels, and impossible mark combinations.

use std::borrow::Cow;
use thai_tidy::{normalize_pieces, normalize_report, normalize_with, FixKind, Level, Options};

#[test]
fn allow_placeholder_base_off_by_default_and_toggles_cleanly() {
    let sample = "เ\u{2013}ีย (-่) \u{25CC}ิ &nbsp;ั";
    // Off in every preset: still reported as OrphanMark.
    for preset in [
        Options::new(),
        Options::novel(),
        Options::subtitle(),
        Options::encoding_only(),
    ] {
        assert!(!preset.allow_placeholder_base);
        let (_, fixes) = normalize_report(sample, preset);
        assert_eq!(
            fixes
                .iter()
                .filter(|f| f.kind == FixKind::OrphanMark)
                .count(),
            4
        );
    }
    // On: placeholder bases are accepted with 0 findings, while real orphans still warn.
    let on = Options::encoding_only().allow_placeholder_base(true);
    let (out, fixes) = normalize_report(sample, on);
    assert_eq!(out, sample);
    assert!(fixes.is_empty());

    let mixed = format!("{sample} และ่ต่อยอด");
    let (_, mixed_fixes) = normalize_report(&mixed, on);
    assert_eq!(mixed_fixes.len(), 1);
    assert_eq!(mixed_fixes[0].kind, FixKind::OrphanMark);

    // Combined with drop_orphan_marks: keeps placeholder marks, drops genuine orphan.
    let drop_on = on.drop_orphan_marks(true);
    let (dropped_out, dropped_fixes) = normalize_report(&mixed, drop_on);
    assert_eq!(dropped_out, format!("{sample} และต่อยอด"));
    assert_eq!(dropped_fixes.len(), 1);
    assert_eq!(dropped_fixes[0].kind, FixKind::OrphanMarkRemoved);
}

#[test]
fn collapse_repeated_leading_vowels_defaults_and_edge_cases() {
    assert!(Options::new().collapse_repeated_leading_vowels);
    assert!(Options::novel().collapse_repeated_leading_vowels);
    assert!(Options::subtitle().collapse_repeated_leading_vowels);
    assert!(!Options::encoding_only().collapse_repeated_leading_vowels);

    for (input, expected) in [
        ("แและ", "และ"),
        ("โโรงเรียน", "โรงเรียน"),
        ("โโโโรงเรียน", "โรงเรียน"),
        ("ไไป", "ไป"),
        ("ใใจ", "ใจ"),
        ("เเแแม่", "แม่"),
        ("แเเแม่", "แม่"),
        ("เเเเแม่", "แม่"),
    ] {
        let (out, fixes) = normalize_report(input, Options::new());
        assert_eq!(out, expected, "input={input}");
        assert!(
            fixes
                .iter()
                .any(|f| f.kind == FixKind::RepeatedLeadingVowelCollapsed),
            "expected RepeatedLeadingVowelCollapsed for {input}: {fixes:?}"
        );
        // Idempotent on second run.
        let (again, fixes2) = normalize_report(&out, Options::new());
        assert_eq!(again, expected);
        assert!(fixes2.is_empty(), "second pass not clean: {fixes2:?}");
    }
    // Mixed leading vowels (เแ, ไแ, โแ, แเ) must NOT be collapsed, and warn Unfixed.
    for sample in ["เแรงจูงใจ", "นอกเหนือไแจาก", "โแ", "แเม่"]
    {
        let (out, fixes) = normalize_report(sample, Options::new());
        assert_eq!(out, sample);
        assert_eq!(fixes.len(), 1, "{sample}: {fixes:?}");
        assert_eq!(fixes[0].kind, FixKind::MixedLeadingVowels);
        assert_eq!(fixes[0].kind.level(), Level::Unfixed);
    }
    // Three sara e in a row: first pair becomes แ, trailing เ warns MixedLeadingVowels.
    let (out3, fixes3) = normalize_report("เเเม่", Options::new());
    assert_eq!(out3, "แเม่");
    assert!(fixes3.iter().any(|f| f.kind == FixKind::DoubleSaraE));
    assert!(fixes3.iter().any(|f| f.kind == FixKind::MixedLeadingVowels));

    // Mixed leading vowel followed by a repeated leading vowel: collapses the
    // run AND reports MixedLeadingVowels on the very first pass.
    for (input, expected) in [("เแแม่", "เแม่"), ("เโโรงเรียน", "เโรงเรียน")]
    {
        let (out, fixes) = normalize_report(input, Options::new());
        assert_eq!(out, expected, "input={input}");
        assert!(
            fixes
                .iter()
                .any(|f| f.kind == FixKind::RepeatedLeadingVowelCollapsed),
            "expected RepeatedLeadingVowelCollapsed for {input}: {fixes:?}"
        );
        assert!(
            fixes.iter().any(|f| f.kind == FixKind::MixedLeadingVowels),
            "expected MixedLeadingVowels on first pass for {input}: {fixes:?}"
        );
    }
}

#[test]
fn lower_vowel_with_phinthu_is_impossible_marks() {
    for sample in [
        "ก\u{0E38}\u{0E3A}",
        "ก\u{0E3A}\u{0E38}",
        "ก\u{0E39}\u{0E3A}",
        "ก\u{0E3A}\u{0E39}",
    ] {
        let (out, fixes) = normalize_report(sample, Options::encoding_only());
        assert_eq!(out, sample, "should leave {sample:?} untouched");
        assert_eq!(fixes.len(), 1, "{sample:?}: {fixes:?}");
        assert_eq!(fixes[0].kind, FixKind::ImpossibleMarks);
        assert_eq!(fixes[0].kind.level(), Level::Unfixed);
        assert!(matches!(
            normalize_with(sample, Options::encoding_only()),
            Cow::Borrowed(_)
        ));
    }
}

#[test]
fn sara_aa_after_ru_or_lu_becomes_lakkhangyao() {
    for preset in [
        Options::new(),
        Options::novel(),
        Options::subtitle(),
        Options::encoding_only(),
    ] {
        for (wrong, right) in [("ฤาษี", "ฤๅษี"), ("ฤา", "ฤๅ"), ("ฦาชา", "ฦๅชา"), ("ฦา", "ฦๅ")]
        {
            let (out, fixes) = normalize_report(wrong, preset);
            assert_eq!(out, right, "wrong={wrong}");
            assert_eq!(fixes.len(), 1, "wrong={wrong}: {fixes:?}");
            assert_eq!(fixes[0].kind, FixKind::SaraAaForLakkhangyao);
            assert_eq!(fixes[0].kind.level(), Level::Sure);
            assert_eq!(fixes[0].char_index, 1);
            assert_eq!(fixes[0].char_len, 1);

            // Correct spelling is borrowed without allocating.
            assert!(matches!(normalize_with(right, preset), Cow::Borrowed(_)));
            assert!(normalize_report(right, preset).1.is_empty());
        }
    }

    // Extra trailing sara aa stays untouched and is idempotent.
    let once = normalize_with("ฤาา", Options::encoding_only()).into_owned();
    assert_eq!(once, "ฤๅา");
    assert!(matches!(
        normalize_with(&once, Options::encoding_only()),
        Cow::Borrowed(_)
    ));

    // Across a tag boundary: stays in its own piece with no false TagMoved.
    let (pieces, pfixes) = normalize_pieces(&["ฤ", "าษี"], Options::encoding_only());
    assert_eq!(pieces, ["ฤ", "ๅษี"]);
    assert_eq!(pfixes.len(), 1);
    assert_eq!(pfixes[0].kind, FixKind::SaraAaForLakkhangyao);

    // Invisible character between ฤ and า: stripped in pass 1, repaired in pass 2.
    let (inv_out, inv_fixes) = normalize_report(
        "ฤ\u{200B}าษี",
        Options::encoding_only().remove_invisible(true),
    );
    assert_eq!(inv_out, "ฤๅษี");
    assert!(inv_fixes
        .iter()
        .any(|f| f.kind == FixKind::InvisibleRemoved));
    assert!(inv_fixes
        .iter()
        .any(|f| f.kind == FixKind::SaraAaForLakkhangyao));
}
