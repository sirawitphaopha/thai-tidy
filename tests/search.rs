//! Search keys and finding text by them.

use thai_tidy::{find_all, find_all_with, search_key, search_key_with, Ellipsis, SearchOptions};

fn found<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    find_all(text, needle)
        .into_iter()
        .map(|r| &text[r])
        .collect()
}

// ---- search_key ----------------------------------------------------------------

#[test]
fn texts_that_look_the_same_get_the_same_key() {
    let pairs = [
        ("เเม่", "แม่"),                              // two sara e for sara ae
        ("น\u{0E33}\u{0E49}", "น\u{0E49}\u{0E33}"), // sara am typed before mai tho
        ("ก\u{0E48}\u{0E34}", "ก\u{0E34}\u{0E48}"), // tone mark before the vowel
        ("ท\u{0E4D}\u{0E32}งาน", "ทำงาน"),          // nikhahit + sara aa
        ("แม่\u{200B}น้ำ", "แม่น้ำ"),                   // zero width space
        ("ชื่อ\u{00A0}  เรื่อง", "ชื่อ เรื่อง"),            // no-break and repeated spaces
        ("ตอนที่ ๑๒", "ตอนที่ 12"),                     // Thai digits
        ("“ไป”", "\"ไป\""),                         // curly quotes
        ("รอก่อน…", "รอก่อน..."),                     // ellipsis
        ("ฤาษี", "ฤๅษี"),                             // sara aa for lakkhangyao
        ("ฦาชา", "ฦๅชา"),                           // sara aa for lakkhangyao
        ("Shin GODZILLA", "shin godzilla"),         // case
    ];
    for (a, b) in pairs {
        assert_eq!(search_key(a), search_key(b), "{a:?} vs {b:?}");
    }
}

#[test]
fn different_words_keep_different_keys() {
    assert_ne!(search_key("ไม่"), search_key("ไม้"));
    assert_ne!(search_key("แม่"), search_key("แม"));
    assert_ne!(search_key("ข้าว"), search_key("ขาว"));
}

#[test]
fn key_of_clean_lower_case_text_is_the_text() {
    for s in ["แม่น้ำ", "shin godzilla 2016", "ภาษาไทยๆ"] {
        assert_eq!(search_key(s), s);
    }
}

#[test]
fn mai_yamok_spaced_either_way_gets_one_key() {
    assert_eq!(search_key("เด็กๆชอบ"), search_key("เด็ก ๆ ชอบ"));
    assert_eq!(found("เด็ก ๆ ชอบเล่น", "เด็กๆ"), ["เด็ก ๆ"]);
    assert_eq!(found("เด็กๆชอบเล่น", "เด็ก ๆ ชอบ"), ["เด็กๆชอบ"]);
}

// ---- find_all --------------------------------------------------------------------

#[test]
fn finds_text_typed_with_the_wrong_codes() {
    let text = "ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
    assert_eq!(found(text, "แม่"), ["เเม่", "แม่"]);
    assert_eq!(found("พระฤาษีกับฤๅษี", "ฤๅษี"), ["ฤาษี", "ฤๅษี"]);
}

#[test]
fn a_wrongly_typed_needle_finds_correct_text() {
    assert_eq!(found("วันนี้ฝนตก น้ำท่วม", "น\u{0E33}\u{0E49}"), ["น้ำ"]);
}

#[test]
fn a_match_covers_the_whole_syllable_as_typed() {
    // Marks typed in the wrong order still sit inside the highlighted range.
    let text = "น\u{0E33}\u{0E49}ตาไหล";
    assert_eq!(found(text, "น้ำ"), ["น\u{0E33}\u{0E49}"]);
}

#[test]
fn matches_across_invisible_characters_and_spaces() {
    assert_eq!(found("แม่\u{200B}น้ำ", "แม่น้ำ"), ["แม่\u{200B}น้ำ"]);
    assert_eq!(found("ชื่อ\u{00A0}เรื่อง", "ชื่อ เรื่อง"), ["ชื่อ\u{00A0}เรื่อง"]);
}

#[test]
fn digits_and_case_match_either_way() {
    assert_eq!(found("ตอนที่ ๑๒ จบ", "12"), ["๑๒"]);
    assert_eq!(found("Shin Godzilla", "GODZILLA"), ["Godzilla"]);
}

#[test]
fn matches_do_not_overlap_and_come_in_order() {
    assert_eq!(found("ๆๆๆๆ", "ๆๆ"), ["ๆๆ", "ๆๆ"]);
    let text = "อาาาา";
    let ranges = find_all(text, "าา");
    assert_eq!(ranges.len(), 2);
    assert!(ranges[0].end <= ranges[1].start);
}

#[test]
fn quotes_and_digits_get_one_key_wherever_they_stand() {
    // After a number “ reads as an inch mark when no quote is open, and as
    // a closing quote when one is; the key must not depend on that.
    assert_eq!(found("\"๑“", "๑\""), ["๑“"]);
    assert_eq!(search_key("จอ 24“"), search_key("จอ 24\""));
    assert_eq!(search_key("x๑"), search_key("x1"));
}

#[test]
fn matches_on_the_same_typed_character_join() {
    // … gives three dots in the key, so two matches can share one typed
    // character; they become one range that still holds the needle.
    assert_eq!(found("………", ".…"), ["………"]);
    assert_eq!(found("รอ…", "."), ["…"]);
}

#[test]
fn empty_or_missing_needle_finds_nothing() {
    assert!(find_all("แม่น้ำ", "").is_empty());
    assert!(find_all("แม่น้ำ", "\u{200B}").is_empty());
    assert!(find_all("แม่น้ำ", "ภูเขา").is_empty());
    assert!(find_all("", "แม่").is_empty());
}

#[test]
fn spaced_dots_are_found_by_an_ellipsis_and_covered_whole() {
    assert_eq!(found("ไปนอน. . . แล้ว", "ไปนอน..."), ["ไปนอน. . ."]);
    assert_eq!(found("ไปนอน. . . แล้ว", "ไปนอน…"), ["ไปนอน. . ."]);
    assert_eq!(found("ไปนอน… แล้ว", "ไปนอน. . ."), ["ไปนอน…"]);
    // lists stay lists
    assert!(found("1. 2. 3.", "...").is_empty());
}

#[test]
fn every_fold_can_be_turned_off() {
    let all = SearchOptions::new();
    let pairs = [
        ("ตอนที่ ๑๒", "ตอนที่ 12", all.same_digits(false)),
        ("Shin", "shin", all.ignore_case(false)),
        ("\u{201C}ไป\u{201D}", "\"ไป\"", all.same_quotes(false)),
        ("เด็กๆ", "เด็ก ๆ", all.ignore_yamok_spaces(false)),
        (
            "ขนมฯลฯมากมาย",
            "ขนม ฯลฯ มากมาย",
            all.ignore_paiyan_spaces(false),
        ),
        ("10:30PM", "10:30 PM", all.ignore_am_pm_spaces(false)),
        (
            "ไปนอน. . .",
            "ไปนอน...",
            all.repairs(all.repairs.spaced_dots(false)),
        ),
        (
            "ไปนอน…",
            "ไปนอน...",
            all.repairs(all.repairs.ellipsis(Ellipsis::Keep)),
        ),
        (
            "แม่",
            "แม่\u{200B}",
            all.repairs(all.repairs.remove_invisible(false)),
        ),
    ];
    for (a, b, off) in pairs {
        assert_eq!(search_key(a), search_key(b), "{a:?} {b:?} meet by default");
        assert_ne!(
            search_key_with(a, off),
            search_key_with(b, off),
            "{a:?} {b:?} stay apart"
        );
        assert!(find_all_with(a, b, off).is_empty() || a == b, "{a:?} {b:?}");
    }
}

#[test]
fn search_options_default_is_new() {
    assert_eq!(SearchOptions::default(), SearchOptions::new());
    assert_eq!(
        search_key_with("เเม่ ๑", SearchOptions::new()),
        search_key("เเม่ ๑")
    );
}

#[test]
fn find_all_handles_repetitive_patterns_in_linear_time() {
    // Non-overlapping KMP matches on repeating prefixes.
    let hits = find_all("กากากากาก", "กาก");
    assert_eq!(hits.len(), 2);
    assert_eq!(&"กากากากาก"[hits[0].clone()], "กาก");
    assert_eq!(&"กากากากาก"[hits[1].clone()], "กาก");

    // Worst-case input for naive O(N*M) matching: 50,000 'ก's followed by 'ข'
    // with a 1,000-'ก' + 'ข' needle (50M naive comparisons vs 50K KMP steps).
    let mut haystack = "ก".repeat(50_000);
    haystack.push('ข');
    let mut needle = "ก".repeat(1_000);
    needle.push('ข');
    let found = find_all(&haystack, &needle);
    assert_eq!(found.len(), 1);
    assert_eq!(&haystack[found[0].clone()], needle);
}

#[test]
fn search_options_paiyan_am_pm_and_tonemarks() {
    let base = SearchOptions::new();
    assert!(base.ignore_paiyan_spaces);
    assert!(base.ignore_am_pm_spaces);
    assert!(!base.ignore_tonemarks);

    // 8.2 paiyan spacing in search (default on, can be turned off)
    assert_eq!(search_key("ขนมฯลฯมากมาย"), search_key("ขนม ฯลฯ มากมาย"));
    assert_eq!(search_key("กรุงเทพ ฯ"), search_key("กรุงเทพฯ"));
    let text = "เดินทางจาก กรุงเทพ ฯ ไปเชียงใหม่";
    assert_eq!(found(text, "กรุงเทพฯ"), ["กรุงเทพ ฯ"]);
    let paiyan_off = base.ignore_paiyan_spaces(false);
    assert_ne!(
        search_key_with("ขนมฯลฯมากมาย", paiyan_off),
        search_key_with("ขนม ฯลฯ มากมาย", paiyan_off)
    );

    // 8.2 AM/PM spacing in search (default on, can be turned off)
    assert_eq!(search_key("10:30PM"), search_key("10:30 PM"));
    let sched = "นัดเวลา 10:30PM พรุ่งนี้";
    assert_eq!(found(sched, "10:30 pm"), ["10:30PM"]);
    let ampm_off = base.ignore_am_pm_spaces(false);
    assert_ne!(
        search_key_with("10:30PM", ampm_off),
        search_key_with("10:30 PM", ampm_off)
    );

    // 8.8 ignore_tonemarks in search (default off, opt-in)
    assert_ne!(search_key("ว่ากล่าว"), search_key("วากล่าว"));
    let notone = base.ignore_tonemarks(true);
    assert_eq!(
        search_key_with("ว่ากล่าว", notone),
        search_key_with("วากล่าว", notone)
    );
    assert_eq!(
        search_key_with("แม่น้ำ", notone),
        search_key_with("แมนำ", notone)
    );
    let river = "วันนี้แม่น้ำใสมาก";
    let rhits: Vec<&str> = find_all_with(river, "แมนำ", notone)
        .into_iter()
        .map(|r| &river[r])
        .collect();
    assert_eq!(rhits, ["แม่น้ำ"]);
}
