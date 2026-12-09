//! WebAssembly bridge for the thai-tidy npm package.
//!
//! Uses a plain C ABI with no external binding generator: JavaScript writes
//! UTF-8 bytes into [`input_buffer`], calls one of the entry points, and reads
//! the result from [`output_ptr`].

use std::cell::RefCell;
use std::fmt::Write as _;

use thai_tidy::{
    find_all, normalize_changes, normalize_pieces, normalize_pieces_changes, normalize_report,
    normalize_with, search_key, Change, Digits, Ellipsis, Fix, Level, Options, QuoteScope, Quotes,
    Yamok,
};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn read_input(len: usize) -> String {
    INPUT.with(|b| {
        let b = b.borrow();
        String::from_utf8_lossy(b.get(..len).unwrap_or(&b)).into_owned()
    })
}

fn read_u32_le(bytes: &[u8], offset: &mut usize) -> Option<usize> {
    let slice = bytes.get(*offset..*offset + 4)?;
    let arr: [u8; 4] = slice.try_into().ok()?;
    *offset += 4;
    Some(u32::from_le_bytes(arr) as usize)
}

fn read_pieces(len: usize) -> Vec<String> {
    INPUT.with(|b| {
        let b = b.borrow();
        let data = b.get(..len).unwrap_or(&b);
        let mut off = 0;
        let Some(count) = read_u32_le(data, &mut off) else {
            return Vec::new();
        };
        let mut pieces = Vec::with_capacity(count);
        for _ in 0..count {
            let Some(piece_len) = read_u32_le(data, &mut off) else {
                break;
            };
            let chunk = data.get(off..off + piece_len).unwrap_or_default();
            off = off.saturating_add(piece_len);
            pieces.push(String::from_utf8_lossy(chunk).into_owned());
        }
        pieces
    })
}

fn write_output(answer: String) -> usize {
    OUTPUT.with(|o| {
        let mut o = o.borrow_mut();
        *o = answer;
        o.len()
    })
}

/// Allocate `len` bytes in the input buffer and return its pointer.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn input_buffer(len: usize) -> *mut u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

/// Pointer to the latest UTF-8 output string.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

/// Packed bitflags for a preset: 0 new, 1 novel, 2 subtitle, anything else
/// encoding_only.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn preset_flags(n: u32) -> u32 {
    flags(preset(n))
}

/// Normalize input text with packed option flags, returning the output byte
/// length.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn normalize_wasm(len: usize, opt_flags: u32) -> usize {
    let text = read_input(len);
    let fixed = normalize_with(&text, options(opt_flags)).into_owned();
    write_output(fixed)
}

/// Normalize input text and return JSON `{"fixed":..., "fixes":[...]}`.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn normalize_report_wasm(len: usize, opt_flags: u32) -> usize {
    let text = read_input(len);
    let (fixed, fixes) = normalize_report(&text, options(opt_flags));
    let mut s = String::with_capacity(fixed.len() + fixes.len() * 64 + 32);
    s.push_str("{\"fixed\":");
    push_json_string(&mut s, &fixed);
    s.push_str(",\"fixes\":[");
    for (i, f) in fixes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_fix_json(&mut s, f);
    }
    s.push_str("]}");
    write_output(s)
}

/// Normalize input text and return JSON `{"fixed":..., "changes":[...]}`.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn normalize_changes_wasm(len: usize, opt_flags: u32) -> usize {
    let text = read_input(len);
    let (fixed, changes) = normalize_changes(&text, options(opt_flags));
    let mut s = String::with_capacity(fixed.len() * 2 + 64);
    s.push_str("{\"fixed\":");
    push_json_string(&mut s, &fixed);
    s.push_str(",\"changes\":[");
    for (i, c) in changes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_change_json(&mut s, c);
    }
    s.push_str("]}");
    write_output(s)
}

/// Normalize tagged pieces (length-prefixed in the input buffer) and return
/// JSON `{"pieces":[...], "fixes":[...]}`.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn normalize_pieces_wasm(len: usize, opt_flags: u32) -> usize {
    let pieces = read_pieces(len);
    let (out, fixes) = normalize_pieces(&pieces, options(opt_flags));
    let mut s = String::with_capacity(len + fixes.len() * 64 + 32);
    s.push_str("{\"pieces\":[");
    for (i, p) in out.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_json_string(&mut s, p);
    }
    s.push_str("],\"fixes\":[");
    for (i, f) in fixes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_fix_json(&mut s, f);
    }
    s.push_str("]}");
    write_output(s)
}

/// Normalize tagged pieces and return JSON `{"pieces":[...], "changes":[...]}`.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn normalize_pieces_changes_wasm(len: usize, opt_flags: u32) -> usize {
    let pieces = read_pieces(len);
    let (out, changes) = normalize_pieces_changes(&pieces, options(opt_flags));
    let mut s = String::with_capacity(len * 2 + 64);
    s.push_str("{\"pieces\":[");
    for (i, p) in out.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_json_string(&mut s, p);
    }
    s.push_str("],\"changes\":[");
    for (i, c) in changes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_change_json(&mut s, c);
    }
    s.push_str("]}");
    write_output(s)
}

/// Build a canonical search key for the input text.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn search_key_wasm(len: usize) -> usize {
    let text = read_input(len);
    write_output(search_key(&text))
}

/// Find all matches of `needle` in `haystack` (concatenated in the input
/// buffer), returning JSON `[{"start":..., "end":..., "byteStart":..., "byteEnd":...}]`.
#[allow(unsafe_code)] // only for #[no_mangle]: JavaScript finds the function by name
#[no_mangle]
pub extern "C" fn find_all_wasm(text_len: usize, needle_len: usize) -> usize {
    let (text, needle) = INPUT.with(|b| {
        let b = b.borrow();
        let t = b.get(..text_len).unwrap_or_default();
        let n = b.get(text_len..text_len + needle_len).unwrap_or_default();
        (
            String::from_utf8_lossy(t).into_owned(),
            String::from_utf8_lossy(n).into_owned(),
        )
    });
    let mut s = String::from("[");
    let mut chars_before = 0;
    let mut counted_to = 0;
    for (i, r) in find_all(&text, &needle).into_iter().enumerate() {
        chars_before += text.get(counted_to..r.start).map_or(0, |t| t.chars().count());
        let len = text.get(r.clone()).map_or(0, |t| t.chars().count());
        if i > 0 {
            s.push(',');
        }
        let _ = write!(
            s,
            "{{\"start\":{},\"end\":{},\"byteStart\":{},\"byteEnd\":{}}}",
            chars_before,
            chars_before + len,
            r.start,
            r.end,
        );
        chars_before += len;
        counted_to = r.end;
    }
    s.push(']');
    write_output(s)
}

fn preset(n: u32) -> Options {
    match n {
        0 => Options::new(),
        1 => Options::novel(),
        2 => Options::subtitle(),
        _ => Options::encoding_only(),
    }
}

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
}

fn options(opt_flags: u32) -> Options {
    let bit = |n: u32| opt_flags & (1 << n) != 0;
    let two = |n: u32| (opt_flags >> n) & 3;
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
}

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Sure => "sure",
        Level::Check => "check",
        _ => "unfixed",
    }
}

fn push_fix_json(s: &mut String, f: &Fix) {
    let _ = write!(
        s,
        "{{\"kind\":\"{:?}\",\"level\":\"{}\",\"byteIndex\":{},\"byteLen\":{},\"piece\":{},\"pieceByteIndex\":{}}}",
        f.kind,
        level_name(f.kind.level()),
        f.byte_index,
        f.byte_len,
        f.piece,
        f.piece_byte_index,
    );
}

fn push_change_json(s: &mut String, c: &Change) {
    let _ = write!(
        s,
        "{{\"byteIndex\":{},\"byteLen\":{},\"piece\":{},\"pieceByteIndex\":{},\"level\":\"{}\",\"replacement\":",
        c.byte_index,
        c.byte_len,
        c.piece,
        c.piece_byte_index,
        level_name(c.level()),
    );
    push_json_string(s, &c.replacement);
    s.push_str(",\"fixes\":[");
    for (j, f) in c.fixes.iter().enumerate() {
        if j > 0 {
            s.push(',');
        }
        push_fix_json(s, f);
    }
    s.push_str("]}");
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
