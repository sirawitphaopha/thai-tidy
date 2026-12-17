//! Quotation marks: working out which mark opens, which closes, and which is
//! an apostrophe or a foot and inch mark; rewriting them; and removing the
//! spaces just inside them.

use super::State;
use crate::glyphs::{
    is_any_digit, is_double_quote, is_line_break, is_odd_space, is_single_quote, is_word_char,
};
use crate::report::FixKind;
use crate::style::{QuoteScope, Quotes};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Open,
    Close,
    Apostrophe,
    /// A foot or inch mark after a number (`5'10"`), not a quotation mark.
    Prime,
    /// A quote that would open, but nothing within reach could close it,
    /// such as dialogue that goes on to the next line. Which way it faces is
    /// a guess, so curly quotes leave it as typed.
    Unpaired,
}

/// Quotes are always paired (mai yamok needs the pairing); they are only
/// rewritten when a quote option is on.
pub(super) fn quote(st: &mut State<'_>, c: char) -> bool {
    if !(is_double_quote(c) || is_single_quote(c)) {
        return false;
    }
    let double = is_double_quote(c);
    let next = st.peek(1);
    let role = role_of(st, double, next);
    let want = rewritten(st.o.quotes, role, double, c);
    if want != c {
        st.fix_here(FixKind::Quote);
    }
    if st.o.tight_quotes && role == Role::Close {
        trim_before_close(st, double, next);
    }
    let before_quote = st.out.last();
    st.keep(want);
    if matches!(role, Role::Open | Role::Unpaired) {
        st.open_quote_end = Some(st.out.len);
        if role == Role::Open && st.o.tight_quotes {
            skip_after_open(st, double, before_quote);
        }
    }
    true
}

/// Decide the role of the quote at `st.i`, and update which quotes are open.
fn role_of(st: &mut State<'_>, double: bool, next: Option<char>) -> Role {
    let prev = st.prev();
    let after_digit = prev.is_some_and(is_any_digit);
    if double {
        if after_digit && !st.double_open {
            return Role::Prime; // 24" (inches)
        }
        if !st.double_open && !has_partner(st, true) {
            return Role::Unpaired;
        }
        let r = if st.double_open {
            Role::Close
        } else {
            Role::Open
        };
        st.double_open = !st.double_open;
        return r;
    }
    let letter_before = prev.is_some_and(is_word_char);
    let letter_after = next.is_some_and(|n| n.is_ascii_alphabetic());
    let word_after = next.is_some_and(is_word_char);
    if letter_before && letter_after {
        Role::Apostrophe // don't, it's, 1990's
    } else if after_digit && !st.single_open {
        Role::Prime // 5'10 (feet)
    } else if letter_before && !word_after && !st.single_open {
        Role::Apostrophe // students', James'
    } else if !st.single_open && !has_partner(st, false) {
        Role::Unpaired
    } else {
        let r = if st.single_open {
            Role::Close
        } else {
            Role::Open
        };
        st.single_open = !st.single_open;
        r
    }
}

/// Is there a quote further on, within the reach of a pair (the line, or
/// the whole text with [`QuoteScope::Text`]), that could close the one at
/// `at`? A single quote between two letters (`don't`) cannot.
pub(super) fn has_partner_from(st: &State<'_>, at: usize, double: bool) -> bool {
    let line_only = st.o.quote_scope == QuoteScope::Line;
    let start = at + 1;
    for (n, &c) in st.chars.get(start..).unwrap_or(&[]).iter().enumerate() {
        if line_only && is_line_break(c) {
            return false;
        }
        let k = start + n;
        let between_letters = k
            .checked_sub(1)
            .and_then(|p| st.chars.get(p))
            .is_some_and(|&p| is_word_char(p))
            && st.chars.get(k + 1).is_some_and(|n| n.is_ascii_alphabetic());
        if (double && is_double_quote(c)) || (!double && is_single_quote(c) && !between_letters) {
            return true;
        }
    }
    false
}

fn has_partner(st: &State<'_>, double: bool) -> bool {
    has_partner_from(st, st.i, double)
}

fn rewritten(quotes: Quotes, role: Role, double: bool, c: char) -> char {
    match (quotes, role, double) {
        (Quotes::Keep, _, _) | (_, Role::Prime, _) | (Quotes::Curly, Role::Unpaired, _) => c,
        (Quotes::Straight, _, true) => '"',
        (Quotes::Straight, _, false) => '\'',
        (Quotes::Curly, Role::Open, true) => '\u{201C}',
        (Quotes::Curly, Role::Close, true) => '\u{201D}',
        (Quotes::Curly, Role::Open, false) => '\u{2018}',
        (Quotes::Curly, _, false) => '\u{2019}',
        (_, _, true) => c,
    }
}

/// Removing the spaces must never leave a single quote between two English
/// letters, or the next run would read it as an apostrophe.
fn would_join(double: bool, before: Option<char>, after: Option<char>) -> bool {
    !double && before.is_some_and(is_word_char) && after.is_some_and(|a| a.is_ascii_alphabetic())
}

/// Drop the spaces just before a closing quote.
fn trim_before_close(st: &mut State<'_>, double: bool, next: Option<char>) {
    let spaces = st.out.s.chars().rev().take_while(|&ch| ch == ' ').count();
    let before_spaces = st.out.s.chars().rev().nth(spaces);
    if spaces > 0 && !would_join(double, before_spaces, next) {
        for _ in 0..spaces {
            st.out.pop();
        }
        // Only count the spaces that were actually turned into plain spaces
        // and removed; odd spaces left intact stay outside the span.
        let removed_before = st
            .chars
            .get(..st.i)
            .unwrap_or_default()
            .iter()
            .rev()
            .take_while(|&&ch| ch == ' ' || (st.o.unify_spaces && is_odd_space(ch)))
            .count();
        // The report covers the removed spaces as well as the quote.
        st.fix_range(FixKind::QuoteSpacing, st.i - removed_before, st.i);
    }
}

/// Skip the spaces just after an opening quote (`st.i` is already past it).
fn skip_after_open(st: &mut State<'_>, double: bool, before_quote: Option<char>) {
    let start = st.i;
    let mut end = start;
    while let Some(&ch) = st.chars.get(end) {
        if !(ch == ' ' || (st.o.unify_spaces && is_odd_space(ch))) {
            break;
        }
        end += 1;
    }
    if end != start && !would_join(double, before_quote, st.chars.get(end).copied()) {
        st.i = end;
        st.fix_range(FixKind::QuoteSpacing, start, end - 1);
    }
}
