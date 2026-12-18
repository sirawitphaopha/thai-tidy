//! The engine: reads the text once, character by character, and writes the
//! fixed text. Each kind of character is handled in its own file:
//!
//! * `spacing` spaces, line breaks and mai yamok
//! * `symbols` ellipsis and digits
//! * `quotes` quotation marks
//! * `thai` Thai syllables and the marks on them
//!
//! `scan` is the quick look that lets clean text go back without a copy.

mod first_pass;
mod quotes;
mod scan;
mod spacing;
mod symbols;
mod thai;

pub(crate) use scan::needs_work;

use alloc::string::String;
use alloc::vec::Vec;

use crate::glyphs::is_odd_space;
use crate::report::{Fix, FixKind, Reporter};
use crate::Options;
use first_pass::first_pass;

/// The text being built, remembering for every character which input
/// character it came from (only when [`crate::normalize_pieces`] asks).
pub(crate) struct Out {
    pub(crate) s: String,
    origin: Vec<usize>,
    track: bool,
    /// Length in characters.
    pub(crate) len: usize,
}

impl Out {
    fn new(capacity: usize, track: bool) -> Self {
        Out {
            s: String::with_capacity(capacity),
            origin: Vec::new(),
            track,
            len: 0,
        }
    }

    pub(crate) fn push(&mut self, c: char, from: usize) {
        self.s.push(c);
        if self.track {
            self.origin.push(from);
        }
        self.len += 1;
    }

    pub(crate) fn pop(&mut self) -> Option<(char, usize)> {
        let c = self.s.pop()?;
        self.len -= 1;
        let from = if self.track {
            self.origin.pop().unwrap_or(0)
        } else {
            0
        };
        Some((c, from))
    }

    pub(crate) fn last(&self) -> Option<char> {
        self.s.chars().next_back()
    }
}

/// Everything the handlers share while the text is read.
pub(crate) struct State<'a> {
    pub(crate) o: Options,
    /// The text after the first pass (invisible characters dropped, old PDF
    /// codes turned into Thai).
    pub(crate) chars: Vec<char>,
    /// Input position of each character in `chars`.
    at: Vec<usize>,
    /// Which piece each input character belongs to (only for pieces).
    piece_of: Option<&'a [usize]>,
    pub(crate) out: Out,
    pub(crate) rep: Reporter<'a>,
    /// The character being looked at.
    pub(crate) i: usize,
    pub(crate) double_open: bool,
    pub(crate) single_open: bool,
    /// Length of the output right after the last opening quote.
    pub(crate) open_quote_end: Option<usize>,
    /// Reused buffer for one rebuilt syllable.
    pub(crate) syllable: String,
}

impl State<'_> {
    /// Input position of the character at `i` after the first pass.
    pub(crate) fn at(&self, i: usize) -> usize {
        self.at.get(i).copied().unwrap_or(0)
    }

    /// Input position of the character being looked at.
    pub(crate) fn here(&self) -> usize {
        self.at(self.i)
    }

    pub(crate) fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.i + offset).copied()
    }

    pub(crate) fn prev(&self) -> Option<char> {
        self.i
            .checked_sub(1)
            .and_then(|p| self.chars.get(p))
            .copied()
    }

    /// Which piece the input character `k` came from (0 without pieces).
    pub(crate) fn piece(&self, k: usize) -> usize {
        self.piece_of.and_then(|p| p.get(k)).copied().unwrap_or(0)
    }

    pub(crate) fn has_pieces(&self) -> bool {
        self.piece_of.is_some()
    }

    /// How many space characters (plain or look-alike) come just before the
    /// character being looked at.
    pub(crate) fn spaces_before(&self) -> usize {
        let typed = self.chars.get(..self.i).unwrap_or_default();
        typed
            .iter()
            .rev()
            .take_while(|&&c| c == ' ' || is_odd_space(c))
            .count()
    }

    /// Copy the character being looked at as it is, and move on.
    pub(crate) fn keep(&mut self, c: char) {
        let from = self.here();
        self.out.push(c, from);
        self.i += 1;
    }

    /// Note a repair at the character being looked at.
    pub(crate) fn fix_here(&mut self, kind: FixKind) {
        self.fix_range(kind, self.i, self.i);
    }

    /// Note a repair covering the characters `first..=last` (positions in
    /// `chars`); the span in the input includes anything dropped between.
    pub(crate) fn fix_range(&mut self, kind: FixKind, first: usize, last: usize) {
        let start = self.at(first);
        let len = self.at(last).saturating_sub(start) + 1;
        self.rep.fix(kind, start, len);
    }

    /// The same, for a repair whose whole output goes to the piece of its
    /// first character: when the repaired part ran across pieces, whatever
    /// sat between them (a tag) has moved, so a [`FixKind::TagMoved`] asks
    /// for a look.
    pub(crate) fn fix_range_joined(&mut self, kind: FixKind, first: usize, last: usize) {
        self.fix_range(kind, first, last);
        let home = self.piece(self.at(first));
        if self.has_pieces() && (first..=last).any(|k| self.piece(self.at(k)) != home) {
            self.fix_range(FixKind::TagMoved, first, last);
        }
    }
}

/// Fix `text`. Repairs go to `report` when given; `piece_of` and
/// `origin_out` are only used by [`crate::normalize_pieces`].
pub(crate) fn process(
    text: &str,
    o: Options,
    report: Option<&mut Vec<Fix>>,
    piece_of: Option<&[usize]>,
    origin_out: Option<&mut Vec<usize>>,
) -> String {
    let byte_of = if report.is_some() {
        text.char_indices().map(|(b, _)| b).collect()
    } else {
        Vec::new()
    };
    let mut rep = Reporter {
        out: report,
        byte_of,
        text_len: text.len(),
    };
    let (chars, at) = first_pass(text, o, &mut rep);

    let mut st = State {
        o,
        chars,
        at,
        piece_of,
        out: Out::new(text.len() + 8, origin_out.is_some()),
        rep,
        i: 0,
        double_open: false,
        single_open: false,
        open_quote_end: None,
        syllable: String::new(),
    };

    // Second pass. Each handler takes the character if it is its kind and
    // moves on; otherwise the character is copied as it is.
    while let Some(c) = st.peek(0) {
        let taken = spacing::trailing_space(&mut st, c)
            || spacing::space(&mut st, c)
            || spacing::line_break(&mut st, c)
            || thai::double_sara_e(&mut st, c)
            || thai::collapse_repeated_leading_vowel(&mut st, c);
        if taken {
            continue;
        }
        thai::note_repeated_leading_vowel(&mut st, c);
        let taken = spacing::yamok(&mut st, c)
            || spacing::paiyan(&mut st, c)
            || symbols::ellipsis(&mut st, c)
            || quotes::quote(&mut st, c)
            || symbols::digit(&mut st, c)
            || symbols::am_pm_space(&mut st, c)
            || thai::sara_aa_for_lakkhangyao(&mut st, c)
            || thai::syllable(&mut st, c)
            || thai::orphan_marks(&mut st, c);
        if !taken {
            st.keep(c);
        }
    }

    if let Some(dst) = origin_out {
        *dst = st.out.origin;
    }
    st.out.s
}
