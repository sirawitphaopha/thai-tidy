//! The fixed text split into changes, each with the text it proposes, so a
//! program can offer every repair on its own.

mod build;

pub(crate) use build::build_changes;

use alloc::string::String;
use alloc::vec::Vec;

use crate::engine::process;
use crate::{Fix, Level, Options};

/// One stretch of the input that the fix would change, with the text it
/// proposes and the repairs behind it. From [`normalize_changes`].
#[derive(Clone, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct Change {
    /// Where the stretch starts in the input, counted in characters.
    pub char_index: usize,
    /// How long the stretch is, in characters.
    pub char_len: usize,
    /// Where the stretch starts in the input, counted in bytes.
    pub byte_index: usize,
    /// How long the stretch is, in bytes, so
    /// `&input[byte_index..byte_index + byte_len]` is the text it replaces.
    pub byte_len: usize,
    /// The text proposed in place of the stretch. Equal to the stretch
    /// itself for a problem that is only reported ([`Level::Unfixed`]).
    pub replacement: String,
    /// The repairs that explain this change, in the order they appear.
    pub fixes: Vec<Fix>,
    /// With [`crate::normalize_pieces_changes`], the number of the input piece
    /// the change starts in (from 0). Always 0 for [`normalize_changes`].
    pub piece: usize,
    /// Position in bytes inside that input piece. Equal to `byte_index` for
    /// [`normalize_changes`].
    pub piece_byte_index: usize,
}

impl Change {
    /// How much this change needs a person to look at it:
    /// [`Level::Unfixed`] when nothing is proposed, otherwise
    /// [`Level::Check`] when any repair behind it is a guess, otherwise
    /// [`Level::Sure`].
    #[must_use]
    pub fn level(&self) -> Level {
        let fixed = self
            .fixes
            .iter()
            .map(|f| f.kind.level())
            .filter(|l| *l != Level::Unfixed);
        let mut level = None;
        for l in fixed {
            if l == Level::Check || level.is_none() {
                level = Some(l);
            }
        }
        level.unwrap_or(Level::Unfixed)
    }

    /// `input` with only this change made. `input` must be the text the
    /// change came from.
    ///
    /// ```
    /// use thai_tidy::{normalize_changes, Options};
    /// let text = "เเม่กับลูกๆ";
    /// let (_, changes) = normalize_changes(text, Options::new());
    /// assert_eq!(changes[0].apply_to(text), "แม่กับลูกๆ");
    /// ```
    #[must_use]
    pub fn apply_to(&self, input: &str) -> String {
        let end = self.byte_index + self.byte_len;
        let mut s = String::with_capacity(input.len() + self.replacement.len());
        s.push_str(input.get(..self.byte_index).unwrap_or(input));
        s.push_str(&self.replacement);
        s.push_str(input.get(end..).unwrap_or(""));
        s
    }

    /// `pieces` with only this change made, returning the same number of
    /// pieces. `pieces` must be the slice the change came from.
    ///
    /// When the change spans more than one piece, the replacement goes into
    /// the starting piece and the covered parts of later pieces are removed,
    /// matching [`crate::FixKind::TagMoved`].
    ///
    /// ```
    /// use thai_tidy::{normalize_pieces_changes, Options};
    /// let pieces = ["เด็กๆ", "เเม่"];
    /// let (_, changes) = normalize_pieces_changes(&pieces, Options::new());
    /// assert_eq!(changes[1].apply_to_pieces(&pieces), ["เด็กๆ", "แม่"]);
    /// ```
    #[must_use]
    pub fn apply_to_pieces<S: AsRef<str>>(&self, pieces: &[S]) -> Vec<String> {
        if self.level() == Level::Unfixed {
            return pieces.iter().map(|s| String::from(s.as_ref())).collect();
        }
        let c_end = self.byte_index + self.byte_len;
        let mut out = Vec::with_capacity(pieces.len());
        let mut p_start = 0;
        for (p, seg) in pieces.iter().enumerate() {
            let s = seg.as_ref();
            if p == self.piece {
                let tail_start = c_end.saturating_sub(p_start).min(s.len());
                let mut buf = String::with_capacity(s.len() + self.replacement.len());
                buf.push_str(s.get(..self.piece_byte_index).unwrap_or(s));
                buf.push_str(&self.replacement);
                buf.push_str(s.get(tail_start..).unwrap_or(""));
                out.push(buf);
            } else if p > self.piece && p_start < c_end {
                let tail_start = c_end.saturating_sub(p_start).min(s.len());
                out.push(String::from(s.get(tail_start..).unwrap_or("")));
            } else {
                out.push(String::from(s));
            }
            p_start += s.len();
        }
        out
    }
}

/// Fix the text and split what changed into separate [`Change`]s, each with
/// the text it proposes, so a program can show every repair with its own
/// button. Problems that are only reported come back as changes that
/// propose no new text.
///
/// Making every change gives exactly the fixed text that is returned, which
/// is what [`normalize_with`](crate::normalize_with) gives. Making only some
/// of them is safe too: check the result again to see what is left.
///
/// ```
/// use thai_tidy::{normalize_changes, FixKind, Level, Options};
/// let (fixed, changes) = normalize_changes("เเม่กับลูกๆ \u{0E48}", Options::new());
/// assert_eq!(fixed, "แม่กับลูก ๆ \u{0E48}");
/// assert_eq!(changes.len(), 3);
/// assert_eq!(changes[0].replacement, "แ");             // เเ -> แ
/// assert_eq!(changes[0].fixes[0].kind, FixKind::DoubleSaraE);
/// assert_eq!(changes[1].replacement, " ๆ");            // ๆ spaced
/// assert_eq!(changes[2].level(), Level::Unfixed);       // a stray mai ek, only reported
/// ```
#[must_use]
pub fn normalize_changes(text: &str, options: Options) -> (String, Vec<Change>) {
    let mut fixes = Vec::new();
    let mut origin = Vec::new();
    let out = process(text, options, Some(&mut fixes), None, Some(&mut origin));
    fixes.sort_by_key(|f| f.byte_index);
    let changes = build_changes(text, &out, &origin, fixes, None, None);
    (out, changes)
}
