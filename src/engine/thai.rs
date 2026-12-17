//! Thai letters: a syllable and the marks on it, เเ written for แ, and
//! mistakes that are only reported (marks with no consonant, a leading vowel
//! typed twice).

use super::State;
use crate::report::FixKind;
use crate::syllable::{is_mark, is_thai_consonant, rebuild_cluster, SARA_AE, SARA_AM, SARA_E};

/// เเ -> แ
pub(super) fn double_sara_e(st: &mut State<'_>, c: char) -> bool {
    if c != SARA_E || st.peek(1) != Some(SARA_E) {
        return false;
    }
    let from = st.here();
    let prev_ae = st.out.last() == Some(SARA_AE) && !st.out.s.ends_with("แแ");
    st.out.push(SARA_AE, from);
    st.fix_range_joined(FixKind::DoubleSaraE, st.i, st.i + 1);
    if prev_ae {
        st.fix_range(FixKind::RepeatedLeadingVowel, st.i, st.i + 1);
    }
    st.i += 2;
    true
}

/// โโ ใใ ไไ แแ: report only, telling them apart from real words needs a
/// dictionary. One report covers the whole run of repeated vowels. The
/// character is still handled by the next steps.
pub(super) fn note_repeated_leading_vowel(st: &mut State<'_>, c: char) {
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

/// Marks with no consonant in front of them: copied as they are, reported.
pub(super) fn orphan_marks(st: &mut State<'_>, c: char) -> bool {
    if !(is_mark(c) || c == SARA_AM) {
        return false;
    }
    let run = st.chars[st.i..]
        .iter()
        .take_while(|&&m| is_mark(m) || m == SARA_AM)
        .count();
    st.fix_range(FixKind::OrphanMark, st.i, st.i + run - 1);
    for _ in 0..run {
        if let Some(m) = st.peek(0) {
            st.keep(m);
        }
    }
    true
}
