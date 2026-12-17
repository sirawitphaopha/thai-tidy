//! Text that the caller has cut into pieces at its own tags.

use alloc::string::String;
use alloc::vec::Vec;

use crate::changes::build_changes;
use crate::engine::process;
use crate::{Change, Fix, Options};

struct PiecesRun {
    joined: String,
    out: String,
    result: Vec<String>,
    fixes: Vec<Fix>,
    origin: Vec<usize>,
    piece_of: Vec<usize>,
    piece_start: Vec<usize>,
}

fn run_pieces<S: AsRef<str>>(pieces: &[S], options: Options) -> PiecesRun {
    let mut joined = String::new();
    let mut piece_of: Vec<usize> = Vec::new();
    let mut piece_start: Vec<usize> = Vec::with_capacity(pieces.len());
    for (p, s) in pieces.iter().enumerate() {
        let s = s.as_ref();
        piece_start.push(joined.len());
        joined.push_str(s);
        piece_of.extend(core::iter::repeat_n(p, s.chars().count()));
    }

    let mut fixes = Vec::new();
    let mut origin = Vec::new();
    let out = process(
        &joined,
        options,
        Some(&mut fixes),
        Some(&piece_of),
        Some(&mut origin),
    );

    let mut result: Vec<String> = pieces.iter().map(|_| String::new()).collect();
    let mut current = 0;
    for (c, from) in out.chars().zip(origin.iter()) {
        // Pieces never run backwards, whatever happened inside a syllable.
        current = piece_of.get(*from).copied().unwrap_or(current).max(current);
        if let Some(slot) = result.get_mut(current) {
            slot.push(c);
        }
    }

    for f in &mut fixes {
        let p = piece_of.get(f.char_index).copied().unwrap_or(0);
        f.piece = p;
        f.piece_byte_index = f
            .byte_index
            .saturating_sub(piece_start.get(p).copied().unwrap_or(0));
    }
    fixes.sort_by_key(|f| f.byte_index);
    PiecesRun {
        joined,
        out,
        result,
        fixes,
        origin,
        piece_of,
        piece_start,
    }
}

/// Fix text that the caller has cut into pieces, and give back exactly as
/// many pieces.
///
/// The crate knows nothing about tags. A program that shows formatted text
/// (a subtitle editor, a Markdown or HTML viewer, a Word file reader) hides
/// its own tags, passes the visible text as the pieces between the tags, and
/// puts the tags back between the returned pieces. The text is fixed as one
/// sentence, so a word cut by a tag is still seen as one word.
///
/// Text that needs no repair stays in its own piece. When a syllable that a
/// cut runs through has to be fixed, the whole syllable moves into the piece
/// of its consonant and a [`crate::FixKind::TagMoved`] repair asks for the
/// tag to be checked. The pieces joined together are always exactly what
/// [`crate::normalize_with`] gives for the joined text.
///
/// ```
/// use thai_tidy::{normalize_pieces, Options};
/// // ASS line: {\i1}เด็กๆ{\b1}เเม่{\b0}ข้ี  (tags hidden by the caller)
/// let (pieces, _) = normalize_pieces(&["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"], Options::new());
/// assert_eq!(pieces, ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]);
/// ```
#[must_use]
pub fn normalize_pieces<S: AsRef<str>>(pieces: &[S], options: Options) -> (Vec<String>, Vec<Fix>) {
    let run = run_pieces(pieces, options);
    (run.result, run.fixes)
}

/// Fix text that the caller has cut into pieces at its tags, returning the
/// same number of pieces and the separate [`Change`]s so a program can offer
/// a "fix this" button per point on tagged lines.
///
/// The returned pieces equal [`normalize_pieces`], and applying every change
/// from back to front with [`Change::apply_to_pieces`] produces text whose
/// joined form equals [`crate::normalize_with`] on the joined input.
///
/// ```
/// use thai_tidy::{normalize_pieces_changes, Options};
/// let pieces = ["เด็กๆ", "เเม่"];
/// let (fixed, changes) = normalize_pieces_changes(&pieces, Options::new());
/// assert_eq!(fixed, ["เด็ก ๆ ", "แม่"]);
/// assert_eq!(changes.len(), 2);
/// assert_eq!(changes[1].piece, 1);
/// assert_eq!(changes[1].apply_to_pieces(&pieces), ["เด็กๆ", "แม่"]);
/// ```
#[must_use]
pub fn normalize_pieces_changes<S: AsRef<str>>(
    pieces: &[S],
    options: Options,
) -> (Vec<String>, Vec<Change>) {
    let run = run_pieces(pieces, options);
    let changes = build_changes(
        &run.joined,
        &run.out,
        &run.origin,
        run.fixes,
        Some(&run.piece_of),
        Some(&run.piece_start),
    );
    (run.result, changes)
}
