//! Spaces, line breaks and the spacing around mai yamok (ๆ).

use alloc::vec::Vec;

use super::{quotes, Out, State};
use crate::glyphs::{
    closes_phrase, is_double_quote, is_line_break, is_odd_space, is_single_quote, opens_phrase,
    YAMOK,
};
use crate::report::FixKind;
use crate::style::{QuoteScope, Yamok};

/// Plain spaces, and look-alike spaces when they are being made plain.
pub(super) fn space(st: &mut State<'_>, c: char) -> bool {
    let plain = c == ' ' || (st.o.unify_spaces && is_odd_space(c));
    if !plain {
        return false;
    }
    if st.o.collapse_spaces && st.out.last() == Some(' ') {
        st.fix_here(FixKind::Space);
        st.i += 1;
        return true;
    }
    if c != ' ' {
        st.fix_here(FixKind::Space);
    }
    st.keep(' ');
    true
}

pub(super) fn line_break(st: &mut State<'_>, c: char) -> bool {
    if !is_line_break(c) {
        return false;
    }
    if st.o.quote_scope == QuoteScope::Line {
        st.double_open = false;
        st.single_open = false;
    }
    st.keep(c);
    true
}

pub(super) fn yamok(st: &mut State<'_>, c: char) -> bool {
    if c != YAMOK || st.o.yamok == Yamok::Keep {
        return false;
    }
    // Does the next character end the phrase? A quotation mark counts when it
    // closes an open quote, or when nothing further on could close it (an
    // unpaired closing quote on the last line of multi-line dialogue).
    // Quotes are always paired for this, whether or not they are being
    // rewritten, so the answer never depends on other options.
    let next_closes = st.peek(1).map(|n| {
        if is_double_quote(n) {
            st.double_open || !quotes::has_partner_from(st, st.i + 1, true)
        } else if is_single_quote(n) {
            st.single_open || !quotes::has_partner_from(st, st.i + 1, false)
        } else {
            closes_phrase(n)
        }
    });
    let from = st.here();
    if push_yamok(&mut st.out, next_closes, st.o.yamok, st.open_quote_end, from) {
        // The report covers the spaces before ๆ too, which may have gone.
        st.fix_range(FixKind::YamokSpacing, st.i - st.spaces_before(), st.i);
    }
    st.i += 1;
    true
}

/// Write ๆ with the chosen spacing. Returns true when the spacing changed.
///
/// `next_closes` is `None` at the end of the text, otherwise whether the next
/// character ends the phrase (then no space is added after ๆ).
fn push_yamok(
    out: &mut Out,
    next_closes: Option<bool>,
    style: Yamok,
    open_quote_end: Option<usize>,
    from: usize,
) -> bool {
    // Spaces just before ๆ, plain or no-break, with where they came from.
    let mut removed: Vec<(char, usize)> = Vec::new();
    while out.last().is_some_and(|c| c == ' ' || is_odd_space(c)) {
        if let Some(x) = out.pop() {
            removed.push(x);
        }
    }
    removed.reverse();
    let at_open = out.len == 0
        || out.last().is_some_and(opens_phrase)
        || open_quote_end == Some(out.len);

    match style {
        Yamok::Spaced => {
            let mut changed = false;
            if at_open {
                changed |= !removed.is_empty();
            } else if let [(c, f)] = removed.as_slice() {
                out.push(*c, *f); // one space already there: keep it as it was
            } else {
                out.push(' ', from);
                changed = true;
            }
            out.push(YAMOK, from);
            if next_closes == Some(false) {
                out.push(' ', from);
                changed = true;
            }
            changed
        }
        Yamok::Keep => {
            for (c, f) in removed {
                out.push(c, f);
            }
            out.push(YAMOK, from);
            false
        }
    }
}
