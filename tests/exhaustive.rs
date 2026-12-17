//! Every way the marks of one syllable can be typed out of order, generated
//! by the computer instead of written by hand, plus correct Thai text that
//! must come back exactly as it went in.

use std::borrow::Cow;
use thai_tidy::{normalize_with, Options};

const CONSONANTS: [char; 6] = ['ก', 'ป', 'ฐ', 'น', 'ฤ', 'อ'];
const BELOW: [Option<char>; 3] = [None, Some('\u{0E38}'), Some('\u{0E39}')];
const ABOVE: [Option<char>; 4] = [None, Some('\u{0E31}'), Some('\u{0E34}'), Some('\u{0E35}')];
const TONE: [Option<char>; 5] = [
    None,
    Some('\u{0E48}'),
    Some('\u{0E49}'),
    Some('\u{0E4A}'),
    Some('\u{0E4B}'),
];
const SILENT: [Option<char>; 2] = [None, Some('\u{0E4C}')];

/// All orderings of `items` (at most four marks, so at most 24).
fn permutations(items: &[char]) -> Vec<Vec<char>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut all = Vec::new();
    for (k, &first) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(k);
        for mut tail in permutations(&rest) {
            tail.insert(0, first);
            all.push(tail);
        }
    }
    all
}

#[test]
fn every_mark_order_comes_back_in_the_standard_order() {
    let o = Options::encoding_only();
    let mut checked = 0;
    for &c in &CONSONANTS {
        for b in BELOW {
            for a in ABOVE {
                for t in TONE {
                    for s in SILENT {
                        let marks: Vec<char> = [b, a, t, s].into_iter().flatten().collect();
                        let canonical: String =
                            std::iter::once(c).chain(marks.iter().copied()).collect();
                        assert!(
                            matches!(normalize_with(&canonical, o), Cow::Borrowed(_)),
                            "standard order changed: {canonical:?}"
                        );
                        let impossible = b.is_some() && a.is_some();
                        for order in permutations(&marks) {
                            let typed: String = std::iter::once(c).chain(order).collect();
                            if impossible {
                                assert!(
                                    matches!(normalize_with(&typed, o), Cow::Borrowed(_)),
                                    "impossible mark set changed: {typed:?}"
                                );
                            } else {
                                assert_eq!(normalize_with(&typed, o), canonical, "typed {typed:?}");
                            }
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 3000, "only {checked} orders checked");
}

#[test]
fn every_way_of_typing_sara_am_with_a_tone_mark() {
    let o = Options::encoding_only();
    for &c in &CONSONANTS {
        for t in TONE.into_iter().flatten() {
            let canonical: String = [c, t, '\u{0E33}'].into_iter().collect();
            // tone then sara am, sara am then tone
            for typed in [[c, t, '\u{0E33}'], [c, '\u{0E33}', t]] {
                let typed: String = typed.into_iter().collect();
                assert_eq!(normalize_with(&typed, o), canonical, "typed {typed:?}");
            }
            // sara am built from nikhahit + sara aa, tone anywhere before sara aa
            for typed in [
                [c, t, '\u{0E4D}', '\u{0E32}'],
                [c, '\u{0E4D}', t, '\u{0E32}'],
            ] {
                let typed: String = typed.into_iter().collect();
                assert_eq!(normalize_with(&typed, o), canonical, "typed {typed:?}");
            }
        }
    }
}

/// Correct Thai, written for these tests. Nothing in here may change.
const CLEAN: &str = "\
แม่น้ำเจ้าพระยาไหลผ่านกรุงเทพมหานคร เด็กนักเรียนนั่งเรือข้ามฟากไปโรงเรียนทุกเช้า
คุณปู่เล่าว่าสมัยก่อนน้ำท่วมใหญ่ ชาวบ้านต้องพายเรือไปซื้อข้าวที่ตลาด
ศักดิ์สิทธิ์ ฤๅษี ฦๅ พันธุ์ไม้ ภูมิใจ ขี้เกียจ เก๋ไก๋ ก๊วยเตี๋ยว จ๋า ว้าย ปุ๋ย
กิ๊ก ซื่อสัตย์ อึ๊ด ประเทศไทย พุทธศักราช ๒๕๖๙ ราคา 120 บาท ฯลฯ
พฺรหฺม ปญฺญา (คำบาลีมีพินทุ) ชาวโลก เกาะ เอ๊ะ โอ๊ย ไม่ใช่ ใคร ใหญ่
";

#[test]
fn correct_thai_comes_back_untouched() {
    for o in [
        Options::encoding_only(),
        Options::encoding_only().remove_invisible(true),
    ] {
        assert!(matches!(normalize_with(CLEAN, o), Cow::Borrowed(_)));
    }
    // The text has no mai yamok, quotes or dots, so the default set and the
    // novel set must leave it alone too.
    assert!(matches!(
        normalize_with(CLEAN, Options::new()),
        Cow::Borrowed(_)
    ));
    assert!(matches!(
        normalize_with(CLEAN, Options::novel()),
        Cow::Borrowed(_)
    ));
}
