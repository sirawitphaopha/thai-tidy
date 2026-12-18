//! Thai letters: a syllable and the marks on it, เเ written for แ, and
//! mistakes that are only reported (marks with no consonant, a leading vowel
//! typed twice).

use super::State;
use crate::report::FixKind;
use crate::syllable::{
    is_mark, is_thai_consonant, rebuild_cluster, SARA_AA, SARA_AE, SARA_AM, SARA_E,
};

const LAKKHANGYAO: char = '\u{0E45}'; // ๅ

fn is_leading_vowel(c: char) -> bool {
    matches!(c, 'เ' | 'แ' | 'โ' | 'ใ' | 'ไ')
}

/// เเ -> แ
pub(super) fn double_sara_e(st: &mut State<'_>, c: char) -> bool {
    if c != SARA_E || st.peek(1) != Some(SARA_E) {
        return false;
    }
    let from = st.here();
    if st.o.collapse_repeated_leading_vowels && st.out.last() == Some(SARA_AE) {
        st.fix_range_joined(FixKind::DoubleSaraE, st.i, st.i + 1);
        st.fix_range_joined(FixKind::RepeatedLeadingVowelCollapsed, st.i, st.i + 1);
        st.i += 2;
        return true;
    }
    let prev_out = st.out.last();
    let prev_ae = prev_out == Some(SARA_AE) && !st.out.s.ends_with("แแ");
    let prev_mixed = prev_out.is_some_and(|p| is_leading_vowel(p) && p != SARA_AE);
    st.out.push(SARA_AE, from);
    st.fix_range_joined(FixKind::DoubleSaraE, st.i, st.i + 1);
    if prev_ae {
        st.fix_range(FixKind::RepeatedLeadingVowel, st.i, st.i + 1);
    } else if prev_mixed {
        st.fix_range(FixKind::MixedLeadingVowels, st.i, st.i + 1);
    }
    st.i += 2;
    true
}

/// Collapse runs of identical leading vowels (`แแ`, `โโ`, `ใใ`, `ไไ`) down to
/// one when `collapse_repeated_leading_vowels` is on.
pub(super) fn collapse_repeated_leading_vowel(st: &mut State<'_>, c: char) -> bool {
    if !st.o.collapse_repeated_leading_vowels || !matches!(c, 'แ' | 'โ' | 'ใ' | 'ไ') {
        return false;
    }
    let run = st.chars[st.i..].iter().take_while(|&&ch| ch == c).count();
    if st.out.last() == Some(c) {
        st.fix_range_joined(FixKind::RepeatedLeadingVowelCollapsed, st.i, st.i + run - 1);
        st.i += run;
        return true;
    }
    if run >= 2 {
        let from = st.here();
        let prev_mixed = st.out.last().is_some_and(|p| is_leading_vowel(p) && p != c);
        st.out.push(c, from);
        st.fix_range_joined(FixKind::RepeatedLeadingVowelCollapsed, st.i, st.i + run - 1);
        if prev_mixed {
            st.fix_range(FixKind::MixedLeadingVowels, st.i, st.i + run - 1);
        }
        st.i += run;
        return true;
    }
    false
}

/// โโ ใใ ไไ แแ (repeated same leading vowel) and เแ ไแ โแ แเ (mixed different
/// leading vowels): report only (`Level::Unfixed`), leaving the text as typed.
pub(super) fn note_repeated_leading_vowel(st: &mut State<'_>, c: char) {
    if !is_leading_vowel(c) {
        return;
    }
    if st.out.last().is_some_and(|p| is_leading_vowel(p) && p != c) {
        st.fix_range(FixKind::MixedLeadingVowels, st.i, st.i);
    }
    if !matches!(c, 'แ' | 'โ' | 'ใ' | 'ไ') || st.prev() == Some(c) {
        return;
    }
    let run = st.chars[st.i..].iter().take_while(|&&ch| ch == c).count();
    if run >= 2 {
        st.fix_range(FixKind::RepeatedLeadingVowel, st.i, st.i + run - 1);
    } else if c == SARA_AE && st.out.last() == Some(SARA_AE) && !st.out.s.ends_with("แแ") {
        // เเ just turned into แ right before this แ
        st.fix_range(FixKind::RepeatedLeadingVowel, st.i, st.i);
    }
}

/// `ฤา` -> `ฤๅ` and `ฦา` -> `ฦๅ` (sara aa typed instead of lakkhangyao).
pub(super) fn sara_aa_for_lakkhangyao(st: &mut State<'_>, c: char) -> bool {
    if c != SARA_AA || !matches!(st.prev(), Some('ฤ' | 'ฦ')) {
        return false;
    }
    let from = st.here();
    st.out.push(LAKKHANGYAO, from);
    st.fix_here(FixKind::SaraAaForLakkhangyao);
    st.i += 1;
    true
}

/// A Thai consonant with its marks, put back in the standard order.
pub(super) fn syllable(st: &mut State<'_>, c: char) -> bool {
    if !is_thai_consonant(c) {
        return false;
    }
    let start = st.i;
    let mut rebuilt = core::mem::take(&mut st.syllable);
    rebuilt.clear();
    let res = rebuild_cluster(&st.chars[start + 1..], &mut rebuilt);
    let consonant_at = st.at(start);
    st.out.push(c, consonant_at);
    if res.changed() {
        // The rebuilt syllable belongs to its consonant.
        for m in rebuilt.chars() {
            st.out.push(m, consonant_at);
        }
        let home = st.piece(consonant_at);
        let spans_pieces = (start..=start + res.consumed).any(|k| st.piece(st.at(k)) != home);
        if st.has_pieces() && spans_pieces {
            st.fix_range(FixKind::TagMoved, start, start + res.consumed);
        }
    } else {
        // Untouched: every mark keeps its own place (and piece).
        for (k, m) in rebuilt.chars().enumerate() {
            let from = st.at(start + 1 + k);
            st.out.push(m, from);
        }
    }
    for (happened, kind) in [
        (res.composed, FixKind::SaraAmComposed),
        (res.duplicate, FixKind::DuplicateMark),
        (res.conflict, FixKind::ConflictingMarks),
        (res.reordered, FixKind::Reordered),
        (res.impossible, FixKind::ImpossibleMarks),
    ] {
        if happened {
            st.fix_range(kind, start, start + res.consumed);
        }
    }
    st.syllable = rebuilt;
    st.i = start + 1 + res.consumed;
    true
}

/// Is the mark at `idx` immediately preceded by a grammatical placeholder
/// (`-`, en-dash `–`, dotted circle `◌`, or HTML `&nbsp;`)?
pub(super) fn has_placeholder_base(chars: &[char], idx: usize) -> bool {
    let Some(prev) = idx.checked_sub(1).and_then(|k| chars.get(k)).copied() else {
        return false;
    };
    if matches!(prev, '-' | '\u{2013}' | '\u{25CC}') {
        return true;
    }
    idx >= 6 && chars.get(idx - 6..idx) == Some(&['&', 'n', 'b', 's', 'p', ';'])
}

/// Marks with no consonant in front of them: copied as they are, reported
/// unless `allow_placeholder_base` is on and a placeholder sits right before.
pub(super) fn orphan_marks(st: &mut State<'_>, c: char) -> bool {
    if !(is_mark(c) || c == SARA_AM) {
        return false;
    }
    let run = st.chars[st.i..]
        .iter()
        .take_while(|&&m| is_mark(m) || m == SARA_AM)
        .count();
    let allowed = st.o.allow_placeholder_base && has_placeholder_base(&st.chars, st.i);
    if !allowed {
        st.fix_range(FixKind::OrphanMark, st.i, st.i + run - 1);
    }
    for _ in 0..run {
        if let Some(m) = st.peek(0) {
            st.keep(m);
        }
    }
    true
}
