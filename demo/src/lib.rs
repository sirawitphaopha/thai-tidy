//! The bridge between the web page and thai-tidy, compiled to WebAssembly.
//!
//! No helper tools are needed: the page writes the text into a buffer it
//! gets from [`input_buffer`], calls [`check`], and reads the answer (JSON)
//! from [`output_ptr`]. [`find`] searches the same way. No unsafe code: the
//! only allow is for the `#[no_mangle]` names the page calls.

use std::cell::RefCell;
use std::fmt::Write as _;

use thai_tidy::{
    find_all, normalize_changes, Digits, Ellipsis, Level, Options, QuoteScope, Quotes, Yamok,
};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Make room for `len` bytes of input and give the page where to write them.
#[allow(unsafe_code)] // only for #[no_mangle]: the page finds the function by name
#[no_mangle]
pub extern "C" fn input_buffer(len: usize) -> *mut u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

/// Where the last answer starts.
#[allow(unsafe_code)] // only for #[no_mangle]: the page finds the function by name
#[no_mangle]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

/// Check the `len` bytes of input with the options packed in `flags`, and
/// return the length of the JSON answer.
///
/// Bits of `flags`: 0 fix_pdf_codes, 1 remove_invisible, 2 drop_orphan_marks,
/// 3 unify_spaces, 4 collapse_spaces, 5 tight_quotes, 6 quotes pair across
/// lines, 7 spaced_dots; two bits each from 8 yamok (keep, spaced), 10 ellipsis (keep,
/// char, dots), 12 quotes (keep, curly, straight), 14 digits (keep, arabic,
/// thai).
#[allow(unsafe_code)] // only for #[no_mangle]: the page finds the function by name
#[no_mangle]
pub extern "C" fn check(len: usize, flags: u32) -> usize {
    let text = INPUT.with(|b| {
        let b = b.borrow();
        String::from_utf8_lossy(b.get(..len).unwrap_or(&b)).into_owned()
    });
    let answer = answer(&text, options(flags));
    OUTPUT.with(|o| {
        let mut o = o.borrow_mut();
        *o = answer;
        o.len()
    })
}

/// Find a needle in the text by their search keys. The input buffer holds
/// the text (`text_len` bytes) followed by the needle (`needle_len` bytes).
/// Returns the length of `{"hits":[[start, length], ...]}`, in characters.
#[allow(unsafe_code)] // only for #[no_mangle]: the page finds the function by name
#[no_mangle]
pub extern "C" fn find(text_len: usize, needle_len: usize) -> usize {
    let (text, needle) = INPUT.with(|b| {
        let b = b.borrow();
        let text = b.get(..text_len).unwrap_or_default();
        let needle = b.get(text_len..text_len + needle_len).unwrap_or_default();
        (String::from_utf8_lossy(text).into_owned(), String::from_utf8_lossy(needle).into_owned())
    });
    let answer = hits(&text, &needle);
    OUTPUT.with(|o| {
        let mut o = o.borrow_mut();
        *o = answer;
        o.len()
    })
}

fn hits(text: &str, needle: &str) -> String {
    let mut s = String::from("{\"hits\":[");
    let mut chars_before = 0;
    let mut counted_to = 0;
    for (n, r) in find_all(text, needle).into_iter().enumerate() {
        chars_before += text.get(counted_to..r.start).map_or(0, |t| t.chars().count());
        let len = text.get(r.clone()).map_or(0, |t| t.chars().count());
        if n > 0 {
            s.push(',');
        }
        let _ = write!(s, "[{chars_before},{len}]");
        chars_before += len;
        counted_to = r.end;
    }
    s.push_str("]}");
    s
}

fn options(flags: u32) -> Options {
    let bit = |n: u32| flags & (1 << n) != 0;
    let two = |n: u32| (flags >> n) & 3;
    Options::encoding_only()
        .fix_pdf_codes(bit(0))
        .remove_invisible(bit(1))
        .drop_orphan_marks(bit(2))
        .unify_spaces(bit(3))
        .collapse_spaces(bit(4))
        .tight_quotes(bit(5))
        .quote_scope(if bit(6) { QuoteScope::Text } else { QuoteScope::Line })
        .spaced_dots(bit(7))
        .yamok(if two(8) == 1 { Yamok::Spaced } else { Yamok::Keep })
        .ellipsis(match two(10) {
            1 => Ellipsis::Char,
            2 => Ellipsis::Dots,
            _ => Ellipsis::Keep,
        })
        .quotes(match two(12) {
            1 => Quotes::Curly,
            2 => Quotes::Straight,
            _ => Quotes::Keep,
        })
        .digits(match two(14) {
            1 => Digits::Arabic,
            2 => Digits::Thai,
            _ => Digits::Keep,
        })
}

/// `{"fixed": "...", "changes": [{"c": start, "n": length, "r": "new
/// text", "l": level, "k": ["Kind", ...]}]}`, positions in characters
/// (Unicode code points), level 0 sure, 1 check, 2 unfixed.
fn answer(text: &str, o: Options) -> String {
    let (fixed, changes) = normalize_changes(text, o);
    let mut s = String::with_capacity(fixed.len() * 2 + 64);
    s.push_str("{\"fixed\":");
    push_json_string(&mut s, &fixed);
    s.push_str(",\"changes\":[");
    for (i, c) in changes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let level = match c.level() {
            Level::Sure => 0,
            Level::Check => 1,
            _ => 2,
        };
        let _ = write!(s, "{{\"c\":{},\"n\":{},\"l\":{},\"r\":", c.char_index, c.char_len, level);
        push_json_string(&mut s, &c.replacement);
        s.push_str(",\"k\":[");
        for (j, f) in c.fixes.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            let _ = write!(s, "\"{:?}\"", f.kind);
        }
        s.push_str("]}");
    }
    s.push_str("]}");
    s
}

fn push_json_string(s: &mut String, text: &str) {
    s.push('"');
    for c in text.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answer_is_json_with_changes() {
        let a = answer("เเม่\n\"ไป\"", options(1 | (1 << 8) | (1 << 12)));
        assert!(a.starts_with("{\"fixed\":\"แม่\\n“ไป”\",\"changes\":["), "{a}");
        assert!(a.contains("\"k\":[\"DoubleSaraE\"]"), "{a}");
    }

    #[test]
    fn hits_are_in_characters() {
        assert_eq!(hits("ดูแลเเม่ แล้วพาแม่", "แม่"), "{\"hits\":[[4,4],[15,3]]}");
        assert_eq!(hits("แม่", ""), "{\"hits\":[]}");
    }

    #[test]
    fn flags_follow_the_bits() {
        let o = options(1 | 4 | (2 << 10) | (1 << 14));
        assert!(o.fix_pdf_codes && o.drop_orphan_marks && !o.remove_invisible);
        assert_eq!(o.ellipsis, Ellipsis::Dots);
        assert_eq!(o.digits, Digits::Arabic);
        assert!(options(1 << 7).spaced_dots && !o.spaced_dots);
    }
}
