//! Ellipsis and digits.

use super::State;
use crate::glyphs::{arabic_digit_to_thai, in_latin_word, thai_digit_to_arabic, ELLIPSIS};
use crate::report::FixKind;
use crate::style::{Digits, Ellipsis};

pub(super) fn ellipsis(st: &mut State<'_>, c: char) -> bool {
    match st.o.ellipsis {
        Ellipsis::Char if c == '.' => {
            let run = st.chars[st.i..].iter().take_while(|&&d| d == '.').count();
            if run < 3 {
                return false;
            }
            let from = st.here();
            st.out.push(ELLIPSIS, from);
            st.fix_range(FixKind::Ellipsis, st.i, st.i + run - 1);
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

/// Digits, except inside English words and codes (x265, COVID-19).
pub(super) fn digit(st: &mut State<'_>, c: char) -> bool {
    let digit = match st.o.digits {
        Digits::Arabic => thai_digit_to_arabic(c),
        Digits::Thai => arabic_digit_to_thai(c),
        Digits::Keep => None,
    };
    match digit {
        Some(d) if !in_latin_word(&st.chars, st.i) => {
            st.fix_here(FixKind::Digit);
            st.keep(d);
            true
        }
        _ => false,
    }
}
