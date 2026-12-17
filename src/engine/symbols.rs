//! Ellipsis, digits, and the space before AM or PM.

use super::State;
use crate::glyphs::{
    am_pm_after_time, arabic_digit_to_thai, in_latin_word, is_odd_space, thai_digit_to_arabic,
    ELLIPSIS,
};
use crate::report::FixKind;
use crate::style::{Digits, Ellipsis};

pub(super) fn ellipsis(st: &mut State<'_>, c: char) -> bool {
    if st.o.spaced_dots && c == '.' && spaced_dots(st) {
        return true;
    }
    match st.o.ellipsis {
        Ellipsis::Char if c == '.' => {
            let run = st.chars[st.i..].iter().take_while(|&&d| d == '.').count();
            if run < 3 {
                return false;
            }
            let from = st.here();
            st.out.push(ELLIPSIS, from);
            st.fix_range_joined(FixKind::Ellipsis, st.i, st.i + run - 1);
            st.i += run;
            true
        }
        Ellipsis::Dots if c == ELLIPSIS => {
            let from = st.here();
            for _ in 0..3 {
                st.out.push('.', from);
            }
            st.fix_here(FixKind::Ellipsis);
            st.i += 1;
            true
        }
        _ => false,
    }
}

/// `. . .` (three or more full stops, spaces between) written as one
/// ellipsis. The gaps hold one space, or several when spaces are being
/// collapsed, and look-alike spaces count when they are being made plain,
/// so that fixing twice gives what fixing once gave.
fn spaced_dots(st: &mut State<'_>) -> bool {
    if st.prev() == Some('.') {
        return false;
    }
    let gap_char = |c: char| c == ' ' || (st.o.unify_spaces && is_odd_space(c));
    let mut dots = 1;
    let mut k = st.i + 1;
    let mut last = st.i;
    loop {
        let gap = st.chars[k.min(st.chars.len())..]
            .iter()
            .take_while(|&&c| gap_char(c))
            .count();
        let gap_ok = gap == 1 || (gap > 1 && st.o.collapse_spaces);
        if !gap_ok || st.chars.get(k + gap) != Some(&'.') {
            break;
        }
        last = k + gap;
        dots += 1;
        k = last + 1;
    }
    // A full stop right after the run would make it a different thing.
    if dots < 3 || st.chars.get(last + 1) == Some(&'.') {
        return false;
    }
    let from = st.here();
    if st.o.ellipsis == Ellipsis::Char {
        st.out.push(ELLIPSIS, from);
    } else {
        for _ in 0..3 {
            st.out.push('.', from);
        }
    }
    st.fix_range_joined(FixKind::Ellipsis, st.i, last);
    st.i = last + 1;
    true
}

/// `10:30PM` written as `10:30 PM`: the space goes in, the letters stay as
/// they were typed.
pub(super) fn am_pm_space(st: &mut State<'_>, c: char) -> bool {
    if !st.o.space_before_am_pm || !matches!(c, 'a' | 'A' | 'p' | 'P') {
        return false;
    }
    let Some(len) = am_pm_after_time(&st.chars, st.i, st.o) else {
        return false;
    };
    let from = st.here();
    st.out.push(' ', from);
    st.fix_range(FixKind::AmPmSpace, st.i, st.i + len - 1);
    // Keep only the first letter so a trailing ellipsis on `a.m...` or
    // `a.m. . .` is still seen by the ellipsis handler in the same pass.
    st.keep(c);
    true
}

/// Digits, except inside English words and codes (x265, COVID-19).
pub(super) fn digit(st: &mut State<'_>, c: char) -> bool {
    let digit = match st.o.digits {
        Digits::Arabic => thai_digit_to_arabic(c),
        Digits::Thai => arabic_digit_to_thai(c),
        Digits::Keep => None,
    };
    match digit {
        Some(d) if !in_latin_word(&st.chars, st.i, st.o) => {
            st.fix_here(FixKind::Digit);
            st.keep(d);
            true
        }
        _ => false,
    }
}
