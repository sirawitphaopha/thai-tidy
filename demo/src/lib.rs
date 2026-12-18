//! The bridge between the web page and thai-tidy, compiled to WebAssembly.
//!
//! No helper tools are needed: the page writes the text into a buffer it
//! gets from [`input_buffer`], calls [`check`], and reads the answer (JSON)
//! from [`output_ptr`]. [`find`] searches the same way. No unsafe code: the
//! only allow is for the `#[no_mangle]` names the page calls.

use std::cell::RefCell;
use std::fmt::Write as _;

use thai_tidy::{
    find_all_with, normalize_changes, Digits, Ellipsis, Level, Options, QuoteScope, Quotes,
    SearchOptions, Yamok,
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
/// thai); 16 space_before_am_pm, 17 trim_trailing_spaces, 18 paiyan_spacing,
/// 19 allow_placeholder_base, 20 collapse_repeated_leading_vowels.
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
    find_with(text_len, needle_len, 0)
}

/// Same as [`find`], with `ignore_tonemarks != 0` to ignore Thai tone marks.
#[allow(unsafe_code)] // only for #[no_mangle]: the page finds the function by name
#[no_mangle]
pub extern "C" fn find_with(text_len: usize, needle_len: usize, ignore_tonemarks: u32) -> usize {
    let (text, needle) = INPUT.with(|b| {
        let b = b.borrow();
        let text = b.get(..text_len).unwrap_or_default();
        let needle = text_len
            .checked_add(needle_len)
            .and_then(|end| b.get(text_len..end))
            .unwrap_or_default();
        (
            String::from_utf8_lossy(text).into_owned(),
            String::from_utf8_lossy(needle).into_owned(),
        )
    });
    let answer = hits_with(&text, &needle, ignore_tonemarks != 0);
    OUTPUT.with(|o| {
        let mut o = o.borrow_mut();
        *o = answer;
        o.len()
    })
}

/// The flags of a preset, so the page takes the presets from the crate
/// instead of keeping its own copy: 0 novel, 1 subtitle, 2 new, anything
/// else encoding_only.
#[allow(unsafe_code)] // only for #[no_mangle]: the page finds the function by name
#[no_mangle]
pub extern "C" fn preset_flags(n: u32) -> u32 {
    flags(preset(n))
}

fn preset(n: u32) -> Options {
    match n {
        0 => Options::novel(),
        1 => Options::subtitle(),
        2 => Options::new(),
        _ => Options::encoding_only(),
    }
}

/// The options packed into flags, the reverse of [`options`].
fn flags(o: Options) -> u32 {
    let bit = |on: bool, n: u32| u32::from(on) << n;
    bit(o.fix_pdf_codes, 0)
        | bit(o.remove_invisible, 1)
        | bit(o.drop_orphan_marks, 2)
        | bit(o.unify_spaces, 3)
        | bit(o.collapse_spaces, 4)
        | bit(o.tight_quotes, 5)
        | bit(o.quote_scope == QuoteScope::Text, 6)
        | bit(o.spaced_dots, 7)
        | (u32::from(o.yamok == Yamok::Spaced) << 8)
        | (match o.ellipsis {
            Ellipsis::Char => 1,
            Ellipsis::Dots => 2,
            _ => 0,
        } << 10)
        | (match o.quotes {
            Quotes::Curly => 1,
            Quotes::Straight => 2,
            _ => 0,
        } << 12)
        | (match o.digits {
            Digits::Arabic => 1,
            Digits::Thai => 2,
            _ => 0,
        } << 14)
        | bit(o.space_before_am_pm, 16)
        | bit(o.trim_trailing_spaces, 17)
        | bit(o.paiyan_spacing, 18)
        | bit(o.allow_placeholder_base, 19)
        | bit(o.collapse_repeated_leading_vowels, 20)
}

fn hits_with(text: &str, needle: &str, ignore_tonemarks: bool) -> String {
    let mut s = String::from("{\"hits\":[");
    let mut chars_before = 0;
    let mut counted_to = 0;
    let opts = SearchOptions::new().ignore_tonemarks(ignore_tonemarks);
    for (n, r) in find_all_with(text, needle, opts).into_iter().enumerate() {
        chars_before += text
            .get(counted_to..r.start)
            .map_or(0, |t| t.chars().count());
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
        .quote_scope(if bit(6) {
            QuoteScope::Text
        } else {
            QuoteScope::Line
        })
        .spaced_dots(bit(7))
        .yamok(if two(8) == 1 {
            Yamok::Spaced
        } else {
            Yamok::Keep
        })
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
        .space_before_am_pm(bit(16))
        .trim_trailing_spaces(bit(17))
        .paiyan_spacing(bit(18))
        .allow_placeholder_base(bit(19))
        .collapse_repeated_leading_vowels(bit(20))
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
        let _ = write!(
            s,
            "{{\"c\":{},\"n\":{},\"l\":{},\"r\":",
            c.char_index, c.char_len, level
        );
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
        assert!(
            a.starts_with("{\"fixed\":\"แม่\\n“ไป”\",\"changes\":["),
            "{a}"
        );
        assert!(a.contains("\"k\":[\"DoubleSaraE\"]"), "{a}");
    }

    #[test]
    fn hits_are_in_characters() {
        assert_eq!(
            hits_with("ดูแลเเม่ แล้วพาแม่", "แม่", false),
            "{\"hits\":[[4,4],[15,3]]}"
        );
        assert_eq!(hits_with("แม่", "", false), "{\"hits\":[]}");
        assert_eq!(hits_with("วันนี้แม่น้ำใส", "แมนำ", false), "{\"hits\":[]}");
        assert_eq!(hits_with("วันนี้แม่น้ำใส", "แมนำ", true), "{\"hits\":[[6,6]]}");
    }

    #[test]
    fn flags_follow_the_bits() {
        let o = options(1 | 4 | (2 << 10) | (1 << 14));
        assert!(o.fix_pdf_codes && o.drop_orphan_marks && !o.remove_invisible);
        assert_eq!(o.ellipsis, Ellipsis::Dots);
        assert_eq!(o.digits, Digits::Arabic);
        assert!(options(1 << 7).spaced_dots && !o.spaced_dots);
        assert!(options(1 << 19).allow_placeholder_base && !o.allow_placeholder_base);
        assert!(
            options(1 << 20).collapse_repeated_leading_vowels
                && !o.collapse_repeated_leading_vowels
        );
    }

    #[test]
    fn presets_go_through_the_flags_unchanged() {
        for n in 0..4 {
            assert_eq!(options(preset_flags(n)), preset(n), "preset {n}");
        }
        // every valid combination of flags comes back as it went in
        for f in 0..(1u32 << 21) {
            let valid =
                (f >> 9) & 1 == 0 && (f >> 10) & 3 != 3 && (f >> 12) & 3 != 3 && (f >> 14) & 3 != 3;
            if valid {
                assert_eq!(flags(options(f)), f, "{f:#x}");
            }
        }
    }
}
