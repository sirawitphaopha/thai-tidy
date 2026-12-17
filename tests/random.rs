//! Randomized tests: the computer builds thousands of strange strings from
//! the characters this crate cares about and checks rules that must always
//! hold, whatever the input.

#[path = "random/helpers.rs"]
mod helpers;

use helpers::{is_thai_mark, presets, text};
use proptest::prelude::*;
use std::borrow::Cow;
use thai_tidy::{
    normalize_changes, normalize_pieces, normalize_pieces_changes, normalize_report,
    normalize_with, FixKind, Level, Options,
};

proptest! {
    #![proptest_config(ProptestConfig { cases: std::env::var("PROPTEST_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(3000), .. ProptestConfig::default() })]

    /// Fixing twice gives the same text as fixing once.
    #[test]
    fn fixing_twice_changes_nothing_more(s in text()) {
        for o in presets() {
            let once = normalize_with(&s, o).into_owned();
            let twice = normalize_with(&once, o).into_owned();
            prop_assert_eq!(&once, &twice, "options {:?}", o);
        }
    }

    /// The text comes back untouched exactly when no repair is reported.
    #[test]
    fn report_matches_what_changed(s in text()) {
        for o in presets() {
            let borrowed = matches!(normalize_with(&s, o), Cow::Borrowed(_));
            let (fixed, fixes) = normalize_report(&s, o);
            let changes = fixes.iter().filter(|f| f.kind.level() != Level::Unfixed).count();
            prop_assert_eq!(changes == 0, fixed == s, "options {:?} fixes {:?}", o, fixes);
            prop_assert_eq!(borrowed, fixed == s, "options {:?}", o);
            for f in &fixes {
                prop_assert!(s.is_char_boundary(f.byte_index));
                prop_assert_eq!(s[..f.byte_index].chars().count(), f.char_index);
                // The span is a real stretch of the input.
                let end = f.byte_index + f.byte_len;
                prop_assert!(f.char_len >= 1 && end <= s.len() && s.is_char_boundary(end));
                prop_assert_eq!(s[f.byte_index..end].chars().count(), f.char_len);
            }
        }
    }

    /// Things that must never be left behind.
    #[test]
    fn known_mistakes_never_survive(s in text()) {
        for o in presets() {
            let out = normalize_with(&s, o).into_owned();
            prop_assert!(!out.contains("เเ"), "{:?}", out);
            if o.remove_invisible {
                prop_assert!(!out.contains('\u{200B}') && !out.contains('\u{FEFF}'), "{:?}", out);
            }
            if o.unify_spaces {
                prop_assert!(!out.contains('\u{00A0}') && !out.contains('\u{3000}'), "{:?}", out);
            }
            if o.collapse_spaces {
                prop_assert!(!out.contains("  "), "{:?}", out);
            }
            if o.drop_orphan_marks {
                // Every mark left sits on a consonant, except inside an
                // ImpossibleMarks span left verbatim (e.g. ํ + า + ิ).
                let (_, out_fixes) = normalize_report(&out, o);
                let mut base = '\0';
                for (b, c) in out.char_indices() {
                    if is_thai_mark(c) {
                        let in_imp = out_fixes.iter().any(|f| {
                            f.kind == FixKind::ImpossibleMarks
                                && b >= f.byte_index && b < f.byte_index + f.byte_len
                        });
                        if !in_imp {
                            prop_assert!(('ก'..='ฮ').contains(&base), "{:?} in {:?}", c, out);
                        }
                    } else {
                        base = c;
                    }
                }
            }
        }
    }

    /// Making every change gives the fixed text; changes never overlap; a
    /// change proposes new text exactly when it is not only reported. (Making
    /// one change alone may change what the others do, for example a removed
    /// mark can stop an old PDF code from touching Thai text, so a program
    /// checks again after each one.)
    #[test]
    fn changes_add_up_to_the_whole_fix(s in text()) {
        for o in presets() {
            let (fixed, changes) = normalize_changes(&s, o);
            prop_assert_eq!(&fixed, &normalize_with(&s, o).into_owned());
            let mut rebuilt = s.clone();
            for c in changes.iter().rev() {
                rebuilt = c.apply_to(&rebuilt);
            }
            prop_assert_eq!(&rebuilt, &fixed, "options {:?} changes {:?}", o, changes);
            for pair in changes.windows(2) {
                prop_assert!(pair[0].byte_index + pair[0].byte_len <= pair[1].byte_index, "{:?}", changes);
            }
            for c in &changes {
                prop_assert!(!c.fixes.is_empty(), "{:?}", c);
                let original = &s[c.byte_index..c.byte_index + c.byte_len];
                prop_assert_eq!(c.replacement == original, c.level() == Level::Unfixed, "{:?}", c);
                for imp in c.fixes.iter().filter(|f| f.kind == FixKind::ImpossibleMarks) {
                    let (a, b) = (imp.char_index, imp.char_index + imp.char_len);
                    let mut overlaps = c.fixes.iter().filter(|f| f.char_index < b && a < f.char_index + f.char_len);
                    prop_assert!(
                        !overlaps.any(|f| matches!(
                            f.kind,
                            FixKind::Reordered | FixKind::DuplicateMark | FixKind::ConflictingMarks | FixKind::SaraAmComposed
                        )),
                        "impossible cluster altered by syllable fix: {:?}", c
                    );
                    let other = c.fixes.iter().any(|f| f.kind != FixKind::ImpossibleMarks && f.char_index < b && a < f.char_index + f.char_len);
                    if !other && c.char_index == a && c.char_len == imp.char_len {
                        prop_assert_eq!(c.replacement.as_str(), original, "{:?}", c);
                    }
                }
                for f in &c.fixes {
                    prop_assert!(
                        f.char_index >= c.char_index
                            && f.char_index + f.char_len <= c.char_index + c.char_len,
                        "{:?} outside {:?}",
                        f,
                        c
                    );
                }
            }
        }
    }

    /// Text cut into pieces comes back as just as many pieces, and the pieces
    /// joined together are exactly the text fixed in one go.
    #[test]
    fn pieces_join_back_to_the_whole_fix(s in text(), cuts in proptest::collection::vec(0usize..40, 0..5)) {
        let chars: Vec<char> = s.chars().collect();
        let mut points: Vec<usize> = cuts.into_iter().map(|c| c.min(chars.len())).collect();
        points.sort_unstable();
        let mut pieces: Vec<String> = Vec::new();
        let mut last = 0;
        for p in points.into_iter().chain(std::iter::once(chars.len())) {
            pieces.push(chars[last..p].iter().collect());
            last = p;
        }
        for o in presets() {
            let (out, fixes) = normalize_pieces(&pieces, o);
            prop_assert_eq!(out.len(), pieces.len());
            let joined: String = out.concat();
            let whole = normalize_with(&s, o).into_owned();
            prop_assert_eq!(&joined, &whole, "options {:?} pieces {:?}", o, pieces);
            for f in &fixes {
                prop_assert!(f.piece < pieces.len());
                prop_assert!(pieces[f.piece].is_char_boundary(f.piece_byte_index));
            }
        }
    }

    /// `normalize_pieces_changes` matches `normalize_pieces`, and applying
    /// every change from back to front with `apply_to_pieces` gives the full
    /// fix.
    #[test]
    fn pieces_changes_match_pieces_and_apply_to_whole_fix(
        s in text(),
        cuts in proptest::collection::vec(0usize..40, 0..5),
    ) {
        let chars: Vec<char> = s.chars().collect();
        let mut points: Vec<usize> = cuts.into_iter().map(|c| c.min(chars.len())).collect();
        points.sort_unstable();
        let mut pieces: Vec<String> = Vec::new();
        let mut last = 0;
        for p in points.into_iter().chain(std::iter::once(chars.len())) {
            pieces.push(chars[last..p].iter().collect());
            last = p;
        }
        let mut piece_of: Vec<usize> = Vec::new();
        for (p, seg) in pieces.iter().enumerate() {
            piece_of.extend(std::iter::repeat_n(p, seg.chars().count()));
        }
        for o in presets() {
            let (out, changes) = normalize_pieces_changes(&pieces, o);
            let (expected_pieces, _) = normalize_pieces(&pieces, o);
            prop_assert_eq!(&out, &expected_pieces, "options {:?} pieces {:?}", o, pieces);

            let mut rebuilt = pieces.clone();
            for c in changes.iter().rev() {
                rebuilt = c.apply_to_pieces(&rebuilt);
                prop_assert_eq!(rebuilt.len(), pieces.len());
            }
            prop_assert_eq!(&rebuilt, &expected_pieces, "options {:?} pieces {:?} changes {:?}", o, pieces, changes);
            prop_assert_eq!(rebuilt.concat(), normalize_with(&s, o).into_owned(), "options {:?} pieces {:?} changes {:?}", o, pieces, changes);

            for pair in changes.windows(2) {
                prop_assert!(pair[0].byte_index + pair[0].byte_len <= pair[1].byte_index, "{:?}", changes);
            }
            for c in &changes {
                prop_assert!(!c.fixes.is_empty(), "{:?}", c);
                prop_assert!(c.piece < pieces.len());
                prop_assert!(pieces[c.piece].is_char_boundary(c.piece_byte_index));
                for f in &c.fixes {
                    prop_assert!(
                        f.char_index >= c.char_index
                            && f.char_index + f.char_len <= c.char_index + c.char_len,
                        "{:?} outside {:?}",
                        f,
                        c
                    );
                }
                let spans_pieces = (c.char_index..c.char_index + c.char_len)
                    .any(|k| piece_of.get(k).copied().unwrap_or(c.piece) != c.piece);
                if spans_pieces && c.level() != Level::Unfixed {
                    prop_assert!(
                        c.fixes.iter().any(|f| f.kind == FixKind::TagMoved),
                        "cross-piece change missing TagMoved: {:?} in {:?}",
                        c,
                        pieces
                    );
                }
            }
        }
    }

    /// Text with no Thai at all is never touched by the encoding fixes or by
    /// the Thai style rules. (The space before AM or PM is an English rule,
    /// so it is turned off here.)
    #[test]
    fn latin_only_text_is_untouched(s in "[a-zA-Z0-9 .,!?\\n]{0,60}") {
        let out = normalize_with(&s, Options::new().space_before_am_pm(false));
        prop_assert!(matches!(out, Cow::Borrowed(_)));
    }
}
