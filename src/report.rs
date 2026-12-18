//! What was repaired: the kinds of repair, their warning levels, and
//! where each one sits in the input.

use alloc::vec::Vec;

/// How much a repair needs a person to look at it. See [`FixKind::level`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Level {
    /// Fixed, and the fix is certain.
    Sure,
    /// Fixed, but someone should look: the crate guessed which mark was
    /// meant, or a tag between pieces now sits in a different place.
    Check,
    /// Something is wrong but could not be fixed safely, so the text was
    /// left as it is.
    Unfixed,
}

/// The kinds of repair this crate makes. Returned by [`normalize_report`](crate::normalize_report).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum FixKind {
    /// `เเ` (two sara e) was replaced with `แ` (sara ae).
    DoubleSaraE,
    /// Marks on one consonant were put back in the standard order.
    Reordered,
    /// The same mark typed twice on one consonant was removed (or a
    /// nikhahit under sara am).
    DuplicateMark,
    /// Two different marks competed for the same place on one consonant
    /// (two tone marks, or two upper vowels) and the last one was kept. This
    /// is a guess, so its level is [`Level::Check`].
    ConflictingMarks,
    /// Only from [`normalize_pieces`](crate::normalize_pieces): a syllable that a cut between pieces
    /// ran through had to be fixed, so the whole syllable moved into the
    /// piece of its consonant. Whatever sits between those pieces (a tag)
    /// should be checked. Level [`Level::Check`].
    TagMoved,
    /// A vowel or tone mark with no consonant in front of it, for example at
    /// the start of a line or after a space. Left as it is. Level
    /// [`Level::Unfixed`].
    OrphanMark,
    /// Only with [`Options::drop_orphan_marks`](crate::Options::drop_orphan_marks):
    /// a vowel or tone mark with no consonant in front of it was removed.
    /// The mark may have belonged to a letter that was lost, so its level is
    /// [`Level::Check`].
    OrphanMarkRemoved,
    /// The same leading vowel twice in a row (`โโ` `ใใ` `ไไ` `แแ`). Left as
    /// it is when [`Options::collapse_repeated_leading_vowels`](crate::Options::collapse_repeated_leading_vowels)
    /// is off. Level [`Level::Unfixed`].
    RepeatedLeadingVowel,
    /// Only with [`Options::collapse_repeated_leading_vowels`](crate::Options::collapse_repeated_leading_vowels):
    /// two or more identical leading vowels in a row (`แแ` `โโ` `ไไ` `ใใ`) were
    /// collapsed to one. Level [`Level::Check`].
    RepeatedLeadingVowelCollapsed,
    /// Two different leading vowels next to each other (`เแ` `ไแ` `โแ` `แเ`),
    /// which cannot occur in Thai and cannot be guessed safely. Left as typed.
    /// Level [`Level::Unfixed`].
    MixedLeadingVowels,
    /// Marks on one consonant that cannot appear together in Thai (an upper
    /// vowel with a lower vowel or phinthu, a lower vowel with phinthu, sara am
    /// with an upper or lower vowel, or mai tai khu with a tone mark). Left as
    /// it is. Level [`Level::Unfixed`].
    ImpossibleMarks,
    /// Nikhahit + sara aa (`ํา`) was joined into sara am (`ำ`).
    SaraAmComposed,
    /// Sara aa (`า`) after `ฤ` or `ฦ` was replaced with lakkhangyao (`ๅ`),
    /// e.g. `ฤาษี` to `ฤๅษี`.
    SaraAaForLakkhangyao,
    /// An invisible character such as a zero width space was removed.
    InvisibleRemoved,
    /// An odd space was made plain, or repeated spaces were collapsed.
    Space,
    /// Spaces, tabs or look-alike spaces at a line end or the end of the text
    /// were removed.
    TrailingSpace,
    /// Spacing around mai yamok (ๆ) was changed.
    YamokSpacing,
    /// Spacing around paiyannoi (ฯ) or paiyanyai (ฯลฯ) was changed.
    PaiyanSpacing,
    /// An ellipsis was rewritten.
    Ellipsis,
    /// A quotation mark was changed.
    Quote,
    /// A space just inside a quotation mark was removed.
    QuoteSpacing,
    /// A digit was changed between Thai and Arabic.
    Digit,
    /// A space was put between a time and AM or PM (`10:30PM` to `10:30 PM`).
    AmPmSpace,
    /// An old PDF font code (U+F700 to U+F71A, or U+F884 to U+F89E from Mac
    /// fonts) was turned back into the Thai
    /// letter or mark it stands for.
    PdfCode,
}

impl FixKind {
    /// How much this kind of repair needs a person to look at it.
    ///
    /// ```
    /// use thai_tidy::{FixKind, Level};
    /// assert_eq!(FixKind::DoubleSaraE.level(), Level::Sure);
    /// assert_eq!(FixKind::ConflictingMarks.level(), Level::Check);
    /// assert_eq!(FixKind::OrphanMark.level(), Level::Unfixed);
    /// ```
    #[must_use]
    pub const fn level(self) -> Level {
        match self {
            FixKind::ConflictingMarks
            | FixKind::TagMoved
            | FixKind::OrphanMarkRemoved
            | FixKind::RepeatedLeadingVowelCollapsed => Level::Check,
            FixKind::OrphanMark
            | FixKind::RepeatedLeadingVowel
            | FixKind::MixedLeadingVowels
            | FixKind::ImpossibleMarks => Level::Unfixed,
            _ => Level::Sure,
        }
    }
}

/// One repair, located by its position in the input text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct Fix {
    /// What was repaired.
    pub kind: FixKind,
    /// Position of the repaired part in the input, counted in characters.
    /// Good for showing to people.
    pub char_index: usize,
    /// Position of the repaired part in the input, counted in bytes. Good for
    /// slicing the input `&str` in code. With [`normalize_pieces`](crate::normalize_pieces) both
    /// positions count in all the pieces joined together.
    pub byte_index: usize,
    /// How long the repaired part of the input is, in characters: the whole
    /// syllable for a mark repair, `เเ` for [`FixKind::DoubleSaraE`], the
    /// run of dots for an ellipsis, mai yamok itself for its spacing.
    pub char_len: usize,
    /// The same length in bytes, so `&input[byte_index..byte_index +
    /// byte_len]` is the part to highlight.
    pub byte_len: usize,
    /// With [`normalize_pieces`](crate::normalize_pieces), the number of the input piece the repair
    /// starts in (from 0). Always 0 for the other functions.
    pub piece: usize,
    /// Position in bytes inside that input piece. Equal to `byte_index` for
    /// the other functions.
    pub piece_byte_index: usize,
}

/// Collects repairs while the text is being fixed; does nothing when no
/// report was asked for.
pub(crate) struct Reporter<'a> {
    pub(crate) out: Option<&'a mut Vec<Fix>>,
    /// Byte offset of each input character; filled only when reporting.
    pub(crate) byte_of: Vec<usize>,
    /// Length of the input in bytes.
    pub(crate) text_len: usize,
}

impl Reporter<'_> {
    /// Note a repair covering `char_len` input characters from `char_index`.
    pub(crate) fn fix(&mut self, kind: FixKind, char_index: usize, char_len: usize) {
        if let Some(r) = self.out.as_deref_mut() {
            let byte_at = |k: usize| self.byte_of.get(k).copied().unwrap_or(self.text_len);
            let byte_index = byte_at(char_index);
            let byte_len = byte_at(char_index + char_len).saturating_sub(byte_index);
            r.push(Fix {
                kind,
                char_index,
                byte_index,
                char_len,
                byte_len,
                piece: 0,
                piece_byte_index: byte_index,
            });
        }
    }
}
