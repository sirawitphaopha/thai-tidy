//! The fixed text split into changes, each with the text it proposes, so a
//! program can offer every repair on its own.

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
}

impl Change {
    /// How much this change needs a person to look at it:
    /// [`Level::Unfixed`] when nothing is proposed, otherwise
    /// [`Level::Check`] when any repair behind it is a guess, otherwise
    /// [`Level::Sure`].
    pub fn level(&self) -> Level {
        let fixed = self.fixes.iter().map(|f| f.kind.level()).filter(|l| *l != Level::Unfixed);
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
    pub fn apply_to(&self, input: &str) -> String {
        let end = self.byte_index + self.byte_len;
        let mut s = String::with_capacity(input.len() + self.replacement.len());
        s.push_str(input.get(..self.byte_index).unwrap_or(input));
        s.push_str(&self.replacement);
        s.push_str(input.get(end..).unwrap_or(""));
        s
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
pub fn normalize_changes(text: &str, options: Options) -> (String, Vec<Change>) {
    let mut fixes = Vec::new();
    let mut origin = Vec::new();
    let out = process(text, options, Some(&mut fixes), None, Some(&mut origin));
    fixes.sort_by_key(|f| f.byte_index);

    let input: Vec<(usize, char)> = text.char_indices().collect();
    let n = input.len();
    let byte_at = |k: usize| input.get(k).map_or(text.len(), |&(b, _)| b);

    // Every output character belongs to the input character it came from,
    // never to one before the previous output character's (so the groups
    // follow each other in the output, and joined they are the output).
    let mut group_len = alloc::vec![0usize; n + 1];
    let mut current = 0;
    for (c, from) in out.chars().zip(origin.iter()) {
        current = (*from).max(current).min(n);
        if let Some(len) = group_len.get_mut(current) {
            *len += c.len_utf8();
        }
    }
    let mut group_start = Vec::with_capacity(n + 2);
    let mut at = 0;
    for len in &group_len {
        group_start.push(at);
        at += len;
    }
    group_start.push(at);
    let group = |k: usize| {
        let a = group_start.get(k).copied().unwrap_or(out.len());
        let b = group_start.get(k + 1).copied().unwrap_or(out.len());
        out.get(a..b).unwrap_or("")
    };
    let changed = |k: usize| match input.get(k) {
        Some(&(b, c)) => group(k) != text.get(b..b + c.len_utf8()).unwrap_or(""),
        None => false,
    };

    let mut changes: Vec<Change> = Vec::new();
    let mut k = 0;
    while k < n {
        if !changed(k) {
            k += 1;
            continue;
        }
        let first = k;
        let mut replacement = String::new();
        while k < n && changed(k) {
            replacement.push_str(group(k));
            k += 1;
        }
        changes.push(Change {
            char_index: first,
            char_len: k - first,
            byte_index: byte_at(first),
            byte_len: byte_at(k) - byte_at(first),
            replacement,
            fixes: Vec::new(),
        });
    }
    // Text added at the very end belongs to no input character.
    let tail = group(n);
    if !tail.is_empty() {
        changes.push(Change {
            char_index: n.saturating_sub(1),
            char_len: usize::from(n > 0),
            byte_index: byte_at(n.saturating_sub(1)),
            byte_len: text.len() - byte_at(n.saturating_sub(1)),
            replacement: [group(n.saturating_sub(1)), tail].concat(),
            fixes: Vec::new(),
        });
    }

    // Hand each repair to the change it overlaps; a repair that changed
    // nothing (only reported) becomes a change of its own.
    let overlaps = |c: &Change, f: &Fix| {
        f.char_index < c.char_index + c.char_len.max(1) && c.char_index < f.char_index + f.char_len
    };
    let mut lone: Vec<Change> = Vec::new();
    for f in fixes {
        if let Some(c) = changes.iter_mut().find(|c| overlaps(c, &f)) {
            c.fixes.push(f);
        } else if let Some(c) = lone.iter_mut().find(|c| overlaps(c, &f)) {
            c.fixes.push(f);
        } else {
            let end = f.byte_index + f.byte_len;
            lone.push(Change {
                char_index: f.char_index,
                char_len: f.char_len,
                byte_index: f.byte_index,
                byte_len: f.byte_len,
                replacement: String::from(text.get(f.byte_index..end).unwrap_or("")),
                fixes: alloc::vec![f],
            });
        }
    }
    changes.extend(lone);
    changes.sort_by_key(|c| (c.char_index, c.char_len));
    (out, changes)
}
