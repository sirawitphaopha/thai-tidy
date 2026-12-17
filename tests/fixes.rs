//! Core Thai encoding repairs, invisible characters, and untouched text.

use std::borrow::Cow;
use thai_tidy::{is_normalized, normalize, normalize_report, normalize_with, FixKind, Options};

// Code points, named so the tests read like the Thai they describe.
const KO: &str = "\u{0E01}"; // ก
const KHO: &str = "\u{0E02}"; // ข
const NO: &str = "\u{0E19}"; // น
const PO: &str = "\u{0E1B}"; // ป
const MO: &str = "\u{0E21}"; // ม
const YO: &str = "\u{0E22}"; // ย
const WO: &str = "\u{0E27}"; // ว
const E: &str = "\u{0E40}"; // เ
const AE: &str = "\u{0E41}"; // แ
const AA: &str = "\u{0E32}"; // า
const AM: &str = "\u{0E33}"; // ำ
const I: &str = "\u{0E34}"; // ิ
const II: &str = "\u{0E35}"; // ี
const U: &str = "\u{0E38}"; // ุ
const UU: &str = "\u{0E39}"; // ู
const NIK: &str = "\u{0E4D}"; // ํ
const EK: &str = "\u{0E48}"; // ่
const THO: &str = "\u{0E49}"; // ้
const KARAN: &str = "\u{0E4C}"; // ์

fn s(parts: &[&str]) -> String {
    parts.concat()
}

fn kinds(text: &str) -> Vec<FixKind> {
    normalize_report(text, Options::new())
        .1
        .into_iter()
        .map(|f| f.kind)
        .collect()
}

// ---- Each rule on its own --------------------------------------------------

#[test]
fn double_sara_e_becomes_sara_ae() {
    let wrong = s(&[E, E, MO, EK]); // เเม่
    assert_eq!(normalize(&wrong), s(&[AE, MO, EK])); // แม่
    assert_eq!(kinds(&wrong), vec![FixKind::DoubleSaraE]);
}

#[test]
fn triple_sara_e_fixes_the_first_pair_only() {
    // เเเ is not a real pattern; we turn the first pair into แ and keep the rest.
    assert_eq!(normalize(&s(&[E, E, E, KO])), s(&[AE, E, KO]));
}

#[test]
fn tone_before_upper_vowel_is_reordered() {
    let wrong = s(&[E, KHO, THO, II, YO, WO]); // เข้ียว
    assert_eq!(normalize(&wrong), s(&[E, KHO, II, THO, YO, WO])); // เขี้ยว
    assert_eq!(kinds(&wrong), vec![FixKind::Reordered]);
}

#[test]
fn tone_before_lower_vowel_is_reordered() {
    let wrong = s(&[PO, EK, UU]); // ปู่
    assert_eq!(normalize(&wrong), s(&[PO, UU, EK])); // ปู่
}

#[test]
fn sara_am_typed_before_tone_is_moved_after() {
    let wrong = s(&[NO, AM, THO]); // นำ้
    assert_eq!(normalize(&wrong), s(&[NO, THO, AM])); // น้ำ
    assert_eq!(kinds(&wrong), vec![FixKind::Reordered]);
}

#[test]
fn nikhahit_plus_sara_aa_becomes_sara_am() {
    let wrong = s(&[NO, THO, NIK, AA]); // น้ํา
    assert_eq!(normalize(&wrong), s(&[NO, THO, AM])); // น้ำ
    assert_eq!(kinds(&wrong), vec![FixKind::SaraAmComposed]);
}

#[test]
fn nikhahit_then_tone_then_sara_aa_still_becomes_sara_am() {
    let wrong = s(&[NO, NIK, THO, AA]); // น ํ ้ า
    assert_eq!(normalize(&wrong), s(&[NO, THO, AM]));
}

#[test]
fn repeated_identical_mark_is_removed() {
    let wrong = s(&[KO, EK, EK]); // ก่่
    assert_eq!(normalize(&wrong), s(&[KO, EK]));
    assert_eq!(kinds(&wrong), vec![FixKind::DuplicateMark]);
}

#[test]
fn two_different_tones_keep_the_last() {
    assert_eq!(normalize(&s(&[KO, EK, THO])), s(&[KO, THO]));
}

#[test]
fn two_different_upper_vowels_keep_the_last() {
    assert_eq!(normalize(&s(&[KO, I, II])), s(&[KO, II]));
}

#[test]
fn several_problems_in_one_cluster() {
    // ก + ้ + ุ + ้   ->   ก + ุ + ้
    let wrong = s(&[KO, THO, U, THO]);
    assert_eq!(normalize(&wrong), s(&[KO, U, THO]));
    let k = kinds(&wrong);
    assert!(k.contains(&FixKind::DuplicateMark));
}

#[test]
fn silent_mark_goes_after_vowel() {
    // สิทธิ์ with ์ typed before ิ on the last ธ
    let correct = "สิทธิ์";
    let wrong = format!("สิทธ{KARAN}{I}");
    assert_eq!(normalize(&wrong), correct);
}

// ---- Invisible characters --------------------------------------------------

#[test]
fn invisible_characters_are_kept_by_default() {
    let text = "แม่\u{200B}น้ำ";
    assert_eq!(normalize(text), text);
}

#[test]
fn invisible_characters_removed_when_asked() {
    let opts = Options::new().remove_invisible(true);
    assert_eq!(normalize_with("แม่\u{200B}น้ำ\u{FEFF}", opts), "แม่น้ำ");
    let (_, fixes) = normalize_report("ก\u{200B}", opts);
    assert_eq!(fixes[0].kind, FixKind::InvisibleRemoved);
}

// ---- Things that must never change -----------------------------------------

const CORRECT_THAI: &[&str] = &[
    "แม่น้ำ",
    "เขี้ยว",
    "ปู่",
    "กุ้ง",
    "ค่ำ",
    "น้ำใจ",
    "ศักดิ์",
    "สิทธิ์",
    "ก็",
    "กั๊ก",
    "ปั้น",
    "ซื้อ",
    "ดื่ม",
    "ภูมิ",
    "พระพุทธเจ้า",
    "ฤๅษี",
    "เกี๊ยว",
    "ชาวโลก",
    "ไม่ได้",
    "สวัสดีค่ะ คุณครู",
    "ห้องน้ำสะอาด",
    "ธนาคารแห่งประเทศไทย",
    "โรงพยาบาลประจำจังหวัด",
    "รับประทานครั้งละ 1 เม็ด วันละ 3 ครั้ง หลังอาหาร",
    "ทั้งนี้ทั้งนั้น",
    "เบื้องต้น",
    "อย่าพูดนอกบท",
];

#[test]
fn correct_thai_is_left_alone_and_borrowed() {
    for word in CORRECT_THAI {
        let out = normalize(word);
        assert!(
            matches!(out, Cow::Borrowed(_)),
            "changed {word:?} ({:x?}) into {:?} ({:x?})",
            word.chars().map(|c| c as u32).collect::<Vec<_>>(),
            out,
            out.chars().map(|c| c as u32).collect::<Vec<_>>()
        );
        assert!(is_normalized(word));
        assert!(kinds(word).is_empty(), "{word} reported fixes");
    }
}

#[test]
fn non_thai_text_passes_through() {
    for text in [
        "",
        "Hello, world!",
        "1234 ๑๒๓๔",
        "日本語のテキスト",
        "emoji 🌾🎬",
        "Ahyeon (BABYMONSTER) 2026",
    ] {
        assert!(matches!(normalize(text), Cow::Borrowed(_)), "{text}");
    }
}

#[test]
fn marks_after_non_thai_characters_are_not_touched() {
    // A stray tone mark after a space or Latin letter has no Thai consonant to
    // belong to. We cannot know what was meant, so we leave it exactly as is.
    let text = format!("a{EK}{EK} {THO}{II}");
    assert_eq!(normalize(&text), text);
}

#[test]
fn leading_vowel_after_consonant_is_not_moved() {
    // ชาวโลก has ว followed by โ legitimately; nothing may move.
    assert_eq!(normalize("ชาวโลก"), "ชาวโลก");
}

#[test]
fn mixed_text_fixes_only_thai_parts() {
    let wrong = format!("Ep.1 {E}{E}ม่ {NO}{AM}{THO} OK");
    assert_eq!(normalize(&wrong), format!("Ep.1 {AE}ม่ {NO}{THO}{AM} OK"));
}

#[test]
fn normalizing_twice_changes_nothing_more() {
    let samples = [
        s(&[E, E, MO, EK]),
        s(&[E, KHO, THO, II, YO, WO]),
        s(&[NO, AM, THO]),
        s(&[NO, THO, NIK, AA]),
        s(&[KO, THO, U, THO, KO, EK, EK]),
        "แม่\u{200B}น้ำ".to_string(),
    ];
    for text in samples {
        let once = normalize(&text).into_owned();
        let twice = normalize(&once).into_owned();
        assert_eq!(once, twice, "not stable for {text:?}");
        assert!(is_normalized(&once));
    }
}

#[test]
fn report_positions_are_character_indexes() {
    // "AB " is 3 characters; the fix starts at index 3.
    let text = format!("AB {E}{E}ม");
    let (_, fixes) = normalize_report(&text, Options::new());
    assert_eq!(fixes.len(), 1);
    assert_eq!(fixes[0].char_index, 3);
}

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
    // Mixed leading vowels (เแ) must NOT be collapsed.
    assert_eq!(normalize_with("เแรงจูงใจ", Options::new()), "เแรงจูงใจ");
}
