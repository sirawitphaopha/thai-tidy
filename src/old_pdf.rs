//! Private Use Area codes left behind by old Thai fonts.
//!
//! Thai fonts made before OpenType (Windows UPC fonts and many PDF fonts)
//! drew shifted tone marks and tail-less consonants as separate glyphs and
//! stored them at U+F700 to U+F71A. Copying text out of such a PDF gives
//! these codes instead of the real Thai letters.
//!
//! The table below was checked entry by entry against two independent
//! sources, and all 27 entries agree:
//!
//! * HarfBuzz, `src/hb-ot-shaper-thai.cc` (the Windows column of its
//!   SD, SDL, SL and RD mapping tables)
//! * libthai, `src/thrend/thrend.c` (`Win_shape_table_`) together with
//!   `src/thwchar/thwchar.c` (Windows-874 glyph bytes to Unicode)
//!
//! The Macintosh variant (U+F884 to U+F89E) is not included because only one
//! of the two sources covers it.

use alloc::vec::Vec;

use crate::glyphs::is_line_break;
use crate::syllable::is_thai_consonant;

/// Map a Windows Thai PUA code to the Thai character it stands for.
pub(crate) fn pua_to_thai(c: char) -> Option<char> {
    let t = match c as u32 {
        0xF700 => 0x0E10, // ฐ without its lower part
        0xF701 => 0x0E34, // ิ shifted left
        0xF702 => 0x0E35, // ี shifted left
        0xF703 => 0x0E36, // ึ shifted left
        0xF704 => 0x0E37, // ื shifted left
        0xF705 => 0x0E48, // ่ shifted down and left
        0xF706 => 0x0E49, // ้ shifted down and left
        0xF707 => 0x0E4A, // ๊ shifted down and left
        0xF708 => 0x0E4B, // ๋ shifted down and left
        0xF709 => 0x0E4C, // ์ shifted down and left
        0xF70A => 0x0E48, // ่ shifted down
        0xF70B => 0x0E49, // ้ shifted down
        0xF70C => 0x0E4A, // ๊ shifted down
        0xF70D => 0x0E4B, // ๋ shifted down
        0xF70E => 0x0E4C, // ์ shifted down
        0xF70F => 0x0E0D, // ญ without its lower part
        0xF710 => 0x0E31, // ั shifted left
        0xF711 => 0x0E4D, // ํ shifted left
        0xF712 => 0x0E47, // ็ shifted left
        0xF713 => 0x0E48, // ่ shifted left
        0xF714 => 0x0E49, // ้ shifted left
        0xF715 => 0x0E4A, // ๊ shifted left
        0xF716 => 0x0E4B, // ๋ shifted left
        0xF717 => 0x0E4C, // ์ shifted left
        0xF718 => 0x0E38, // ุ shifted down
        0xF719 => 0x0E39, // ู shifted down
        0xF71A => 0x0E3A, // ฺ shifted down
        _ => return None,
    };
    char::from_u32(t)
}

pub(crate) fn is_thai_pua(c: char) -> bool {
    ('\u{F700}'..='\u{F71A}').contains(&c)
}

/// Thai letters, vowels and marks. Thai digits are left out on purpose: the
/// digit option can turn them into Arabic digits, and the answer here must
/// not depend on that.
fn is_thai_letter_or_mark(c: char) -> bool {
    ('\u{0E01}'..='\u{0E4E}').contains(&c)
}

/// Is this neighbour of a group of PDF codes a real Thai letter or mark?
pub(crate) fn touches_thai(c: Option<char>) -> bool {
    c.is_some_and(is_thai_letter_or_mark)
}

/// Decide which old PDF codes to turn into Thai.
///
/// Codes that sit next to each other (spaces and removed invisible
/// characters in between are looked past) form one group, and a group is
/// converted as a whole or not at all. A group is converted when it touches a
/// real Thai letter or mark on either side, or when it holds one of the two
/// tail-less consonants (ฐ ญ) plus at least one more code, because a
/// consonant with its marks is a Thai syllable while loose tone marks alone
/// are more likely icons. Deciding per group keeps the result stable: a
/// second run sees exactly the same groups.
pub(crate) fn pua_runs_to_convert(raw: &[char], dropped: &[bool]) -> Vec<bool> {
    let mut convert = alloc::vec![false; raw.len()];
    if !raw.iter().any(|&c| is_thai_pua(c)) {
        return convert;
    }
    let skippable = |k: usize, c: char| {
        dropped.get(k) == Some(&true) || (c.is_whitespace() && !is_line_break(c))
    };
    // Significant characters with their input positions.
    let sig: Vec<(usize, char)> = raw
        .iter()
        .copied()
        .enumerate()
        .filter(|&(k, c)| !skippable(k, c))
        .collect();
    let mut g = 0;
    while g < sig.len() {
        if !is_thai_pua(sig[g].1) {
            g += 1;
            continue;
        }
        let start = g;
        while g < sig.len() && is_thai_pua(sig[g].1) {
            g += 1;
        }
        let group = &sig[start..g];
        let left = start.checked_sub(1).map(|p| sig[p].1);
        let right = sig.get(g).map(|&(_, c)| c);
        let has_consonant = group
            .iter()
            .any(|&(_, c)| pua_to_thai(c).is_some_and(is_thai_consonant));
        if touches_thai(left) || touches_thai(right) || (has_consonant && group.len() >= 2) {
            for &(k, _) in group {
                convert[k] = true;
            }
        }
    }
    convert
}
