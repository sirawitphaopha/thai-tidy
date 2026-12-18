//! The quick look: could anything in this text need fixing at all?

use crate::glyphs::{
    is_any_digit, is_double_quote, is_invisible, is_line_break, is_odd_space, is_single_quote,
    thai_digit_to_arabic, ELLIPSIS, PAIYAN, YAMOK,
};
use crate::old_pdf::is_thai_pua;
use crate::style::{Digits, Ellipsis, Quotes, Yamok};
use crate::syllable::{cluster_needs_fix, is_mark, is_thai_consonant, SARA_AA, SARA_AM, SARA_E};
use crate::Options;

/// Only looks for characters that some enabled option would act on, so clean
/// text is returned without copying. Never wrong in the other direction: when
/// this says no, the engine would change nothing.
pub(crate) fn needs_work(text: &str, o: Options) -> bool {
    // Style triggers and simple encoding triggers, one character at a time.
    let mut prev = '\0';
    let mut thai_marks = false;
    let mut dots = 0usize; // full stops in a row just before `c`
    let mut base = '\0'; // the last character that is not a mark
    for c in text.chars() {
        let mark = c == SARA_AM || is_mark(c);
        let hit = (c == SARA_E && prev == SARA_E)
            || (c == SARA_AA && matches!(prev, 'ฤ' | 'ฦ'))
            || (o.fix_pdf_codes && is_thai_pua(c))
            || (o.remove_invisible && is_invisible(c))
            || (o.unify_spaces && is_odd_space(c))
            || (o.collapse_spaces && c == ' ' && prev == ' ')
            || (o.trim_trailing_spaces
                && is_line_break(c)
                && (prev == ' ' || prev == '\t' || is_odd_space(prev)))
            || (o.yamok != Yamok::Keep && c == YAMOK)
            || (o.paiyan_spacing && c == PAIYAN)
            || (o.ellipsis == Ellipsis::Char && c == '.' && dots >= 2)
            || (o.ellipsis == Ellipsis::Dots && c == ELLIPSIS)
            || (o.spaced_dots && c == '.' && (prev == ' ' || is_odd_space(prev)))
            || ((o.quotes != Quotes::Keep || o.tight_quotes)
                && (is_double_quote(c) || is_single_quote(c)))
            || (o.digits == Digits::Arabic && thai_digit_to_arabic(c).is_some())
            || (o.digits == Digits::Thai && c.is_ascii_digit())
            || (o.space_before_am_pm && matches!(c, 'a' | 'A' | 'p' | 'P') && is_any_digit(prev))
            || (o.drop_orphan_marks && mark && !is_thai_consonant(base))
            || (o.collapse_repeated_leading_vowels
                && matches!(c, 'แ' | 'โ' | 'ใ' | 'ไ')
                && prev == c);
        if hit {
            return true;
        }
        thai_marks |= mark;
        if !mark {
            base = c;
        }
        dots = if c == '.' { dots + 1 } else { 0 };
        prev = c;
    }
    if o.trim_trailing_spaces && (prev == ' ' || prev == '\t' || is_odd_space(prev)) {
        return true;
    }
    if !thai_marks {
        return false;
    }
    // Marks present: check each consonant's marks in place, without copying.
    text.char_indices()
        .any(|(i, c)| is_thai_consonant(c) && cluster_needs_fix(text[i + c.len_utf8()..].chars()))
}
