//! Spaces, line breaks and the spacing around mai yamok (ๆ).

use alloc::vec::Vec;

use super::{quotes, Out, State};
use crate::glyphs::{
    closes_phrase, is_double_quote, is_line_break, is_odd_space, is_single_quote, opens_phrase,
    PAIYAN, YAMOK,
};
use crate::report::FixKind;
use crate::style::{QuoteScope, Yamok};

/// Spaces, tabs and look-alike spaces right before a line break or at the end
/// of the text.
pub(super) fn trailing_space(st: &mut State<'_>, c: char) -> bool {
    if !st.o.trim_trailing_spaces || !(c == ' ' || c == '\t' || is_odd_space(c)) {
        return false;
    }
    let run = st.chars[st.i..]
        .iter()
        .take_while(|&&ch| ch == ' ' || ch == '\t' || is_odd_space(ch))
        .count();
    let ends_line = st
        .chars
        .get(st.i + run)
        .is_none_or(|&next| is_line_break(next));
    if !ends_line {
        return false;
    }
    st.fix_range(FixKind::TrailingSpace, st.i, st.i + run - 1);
    st.i += run;
    true
}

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

/// Does the character at `st.i + offset` end the phrase? `None` at the end
/// of the text.
fn next_closes_phrase(st: &State<'_>, offset: usize) -> Option<bool> {
    st.peek(offset).map(|n| {
        if is_double_quote(n) {
            st.double_open || !quotes::has_partner_from(st, st.i + offset, true)
        } else if is_single_quote(n) {
            st.single_open || !quotes::has_partner_from(st, st.i + offset, false)
        } else {
            closes_phrase(n)
        }
    })
}

pub(super) fn yamok(st: &mut State<'_>, c: char) -> bool {
    if c != YAMOK || st.o.yamok == Yamok::Keep {
        return false;
    }
    let next_closes = next_closes_phrase(st, 1);
    let from = st.here();
    if push_yamok(
        &mut st.out,
        next_closes,
        st.o.yamok,
        st.open_quote_end,
        from,
    ) {
        // The report covers the spaces before ๆ too, which may have gone.
        st.fix_range(FixKind::YamokSpacing, st.i - st.spaces_before(), st.i);
    }
    st.i += 1;
    true
}

/// Royal Institute spacing around paiyanyai (`ฯลฯ`) and paiyannoi (`ฯ`).
/// `ฯพณฯ` is left untouched.
pub(super) fn paiyan(st: &mut State<'_>, c: char) -> bool {
    if c != PAIYAN || !st.o.paiyan_spacing {
        return false;
    }
    // ฯพณฯ must never be touched.
    if st.peek(1) == Some('พ') && st.peek(2) == Some('ณ') && st.peek(3) == Some(PAIYAN) {
        for _ in 0..4 {
            if let Some(ch) = st.peek(0) {
                st.keep(ch);
            }
        }
        return true;
    }
    // ฯลฯ: space before (unless already spaced or at phrase start) and space
    // after (unless at phrase end).
    if st.peek(1) == Some('ล') && st.peek(2) == Some(PAIYAN) {
        let mut changed = false;
        let has_space_before = st
            .out
            .last()
            .is_some_and(|ch| ch == ' ' || is_odd_space(ch));
        let at_open = st.out.len == 0
            || st.out.last().is_some_and(opens_phrase)
            || st.open_quote_end == Some(st.out.len);
        let first_from = st.here();
        if !has_space_before && !at_open {
            st.out.push(' ', first_from);
            changed = true;
        }
        let next_closes = next_closes_phrase(st, 3);
        let last_from = st.at(st.i + 2);
        let start = st.i;
        for _ in 0..3 {
            if let Some(ch) = st.peek(0) {
                st.keep(ch);
            }
        }
        if next_closes == Some(false) {
            st.out.push(' ', last_from);
            changed = true;
        }
        if changed {
            st.fix_range(FixKind::PaiyanSpacing, start, start + 2);
        }
        return true;
    }
    // Standalone ฯ: attaches to the preceding word (spaces before removed)
    // and gets a space after when followed by a word.
    let mut removed: Vec<(char, usize)> = Vec::new();
    while st
        .out
        .last()
        .is_some_and(|ch| ch == ' ' || is_odd_space(ch))
    {
        if let Some(x) = st.out.pop() {
            removed.push(x);
        }
    }
    removed.reverse();
    let at_open = st.out.len == 0
        || st.out.last().is_some_and(opens_phrase)
        || st.open_quote_end == Some(st.out.len);
    let mut changed = false;
    let spaces_removed = if at_open {
        for (ch, f) in removed {
            st.out.push(ch, f);
        }
        0
    } else if !removed.is_empty() {
        changed = true;
        st.spaces_before()
    } else {
        0
    };
    let from = st.here();
    let next_closes = next_closes_phrase(st, 1);
    st.out.push(PAIYAN, from);
    if next_closes == Some(false) {
        st.out.push(' ', from);
        changed = true;
    }
    if changed {
        st.fix_range(FixKind::PaiyanSpacing, st.i - spaces_removed, st.i);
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
    let at_open =
        out.len == 0 || out.last().is_some_and(opens_phrase) || open_quote_end == Some(out.len);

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
