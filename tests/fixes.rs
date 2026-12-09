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

// ---- Old PDF codes from Mac fonts -------------------------------------------------

/// The Windows and Mac codes of the same 27 glyphs (HarfBuzz and
/// linux.thai.net agree on every pair).
const WIN_MAC: [(char, char); 27] = [
    ('\u{F70A}', '\u{F88B}'), ('\u{F70B}', '\u{F88E}'), ('\u{F70C}', '\u{F891}'), ('\u{F70D}', '\u{F894}'),
    ('\u{F70E}', '\u{F897}'), ('\u{F705}', '\u{F88C}'), ('\u{F706}', '\u{F88F}'), ('\u{F707}', '\u{F892}'),
    ('\u{F708}', '\u{F895}'), ('\u{F709}', '\u{F898}'), ('\u{F713}', '\u{F88A}'), ('\u{F714}', '\u{F88D}'),
    ('\u{F715}', '\u{F890}'), ('\u{F716}', '\u{F893}'), ('\u{F717}', '\u{F896}'), ('\u{F710}', '\u{F884}'),
    ('\u{F701}', '\u{F885}'), ('\u{F702}', '\u{F886}'), ('\u{F703}', '\u{F887}'), ('\u{F704}', '\u{F888}'),
    ('\u{F712}', '\u{F889}'), ('\u{F711}', '\u{F899}'), ('\u{F718}', '\u{F89B}'), ('\u{F719}', '\u{F89C}'),
    ('\u{F71A}', '\u{F89D}'), ('\u{F70F}', '\u{F89A}'), ('\u{F700}', '\u{F89E}'),
];

#[test]
fn every_mac_code_means_what_its_windows_twin_means() {
    for (win, mac) in WIN_MAC {
        // Next to a Thai consonant both codes become the same Thai text.
        let (with_win, with_mac) = (format!("ก{win}"), format!("ก{mac}"));
        let a = normalize(&with_win);
        let b = normalize(&with_mac);
        assert_eq!(a, b, "{win:?} {mac:?}");
        assert!(!b.chars().any(|c| ('\u{F700}'..='\u{F8FF}').contains(&c)), "{b:?}");
    }
}

#[test]
fn mac_codes_follow_the_same_group_rules() {
    assert_eq!(normalize("ป\u{F88C}าไม\u{F88E}ที\u{F88A}สูง"), "ป่าไม้ที่สูง");
    // ฐุ written entirely in Mac codes converts, a tail-less consonant plus another code
    assert_eq!(normalize("\u{F89E}\u{F89B}"), "ฐุ");
    // alone in English text they may be icons, so they stay
    assert_eq!(normalize("icon \u{F88B}\u{F88E} here"), "icon \u{F88B}\u{F88E} here");
    // Windows and Mac codes mixed in one word
    assert_eq!(normalize("ป\u{F705}าไม\u{F88E}"), "ป่าไม้");
    // codes outside the two sets are not Thai and stay
    assert_eq!(normalize("ก\u{F883}"), "ก\u{F883}");
    assert_eq!(normalize("ก\u{F89F}"), "ก\u{F89F}");
    let (_, fixes) = normalize_report("ก\u{F88B}", Options::new());
    assert_eq!(fixes[0].kind, FixKind::PdfCode);
}

#[test]
fn pdf_codes_after_a_space_are_not_turned_into_loose_marks() {
    // a tone mark after a space would belong to no consonant
    for code in ['\u{F70A}', '\u{F88B}'] {
        assert_eq!(normalize(&format!("ก {code}")), format!("ก {code}"));
        assert_eq!(normalize(&format!("{code} ก")), format!("{code} ก"));
        // right next to the consonant they still convert
        assert_eq!(normalize(&format!("ก{code}")), "ก\u{0E48}");
    }
    // a word with codes, then a space, then more Thai: each word on its own
    assert_eq!(normalize("ป\u{F705}า ไม\u{F70B}"), "ป่า ไม้");
    // ๆ ฯ ฿ carry no marks, so a code next to them stays
    for sign in ['ๆ', 'ฯ', '฿'] {
        let text = format!("{sign}\u{F70A}");
        assert_eq!(normalize_with(&text, Options::encoding_only()), text);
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
fn pdf_tone_mark_before_consonant_is_not_turned_into_orphan() {
    let o = Options::encoding_only();
    assert_eq!(normalize_with(" \u{F70A}ก", o), " \u{F70A}ก");
    assert_eq!(normalize_with(" \u{F88B}ก", o), " \u{F88B}ก");
    // tail-less consonants touching Thai on the right still convert
    assert_eq!(normalize_with("\u{F70F}า", o), "ญา");
    assert_eq!(normalize_with("\u{F700}าน", o), "ฐาน");
}
