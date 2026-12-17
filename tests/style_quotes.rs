//! Quotation marks, tight quotes, and unpaired quote handling.

use thai_tidy::{is_normalized_with, normalize_report, normalize_with, FixKind, Options, Quotes};

fn with(o: Options, text: &str) -> String {
    normalize_with(text, o).into_owned()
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
    assert_eq!(
        with(across, text),
        "\u{201C}ไปกัน\n".to_owned() + "เร็วเข้า\u{201D}"
    );
    // a pair on the line is still turned, a third mark with no partner is not
    assert_eq!(with(novel, "\"ก\" และ \"ข"), "\u{201C}ก\u{201D} และ \"ข");
    // single quotes the same; an apostrophe ahead is no partner
    assert_eq!(with(novel, "'ไปกัน don't"), "'ไปกัน don\u{2019}t");
    // straight quotes need no direction, so an unpaired curly one is still straightened
    let straight = Options::new().quotes(Quotes::Straight);
    assert_eq!(with(straight, "เร็วเข้า\u{201D}"), "เร็วเข้า\"");
}

#[test]
fn tight_quotes_report_covers_only_removed_spaces() {
    let o = Options::encoding_only().tight_quotes(true);
    let close_in = "\"ไป\u{00A0} \"";
    let (out, fixes) = normalize_report(close_in, o);
    assert_eq!(out, "\"ไป\u{00A0}\"");
    assert_eq!(fixes.len(), 1, "{fixes:?}");
    assert_eq!(fixes[0].kind, FixKind::QuoteSpacing);
    assert_eq!(
        &close_in[fixes[0].byte_index..fixes[0].byte_index + fixes[0].byte_len],
        " \""
    );

    let open_in = "\" \u{00A0}ไป\"";
    let (out, fixes) = normalize_report(open_in, o);
    assert_eq!(out, "\"\u{00A0}ไป\"");
    assert_eq!(fixes.len(), 1, "{fixes:?}");
    assert_eq!(fixes[0].kind, FixKind::QuoteSpacing);
    assert_eq!(
        &open_in[fixes[0].byte_index..fixes[0].byte_index + fixes[0].byte_len],
        " "
    );
}
