//! Grouping engine output and repairs into non-overlapping [`Change`] spans.

use alloc::string::String;
use alloc::vec::Vec;

use super::Change;
use crate::{Fix, FixKind, Level};

struct SpanMap<'a> {
    text: &'a str,
    out: &'a str,
    input: Vec<(usize, char)>,
    group_start: Vec<usize>,
    piece_of: Option<&'a [usize]>,
    piece_start: Option<&'a [usize]>,
}

impl<'a> SpanMap<'a> {
    fn new(
        text: &'a str,
        out: &'a str,
        origin: &[usize],
        piece_of: Option<&'a [usize]>,
        piece_start: Option<&'a [usize]>,
    ) -> Self {
        let input: Vec<(usize, char)> = text.char_indices().collect();
        let n = input.len();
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
        Self {
            text,
            out,
            input,
            group_start,
            piece_of,
            piece_start,
        }
    }

    fn byte_at(&self, k: usize) -> usize {
        self.input.get(k).map_or(self.text.len(), |&(b, _)| b)
    }

    fn piece_at(&self, k: usize) -> usize {
        self.piece_of.and_then(|po| po.get(k)).copied().unwrap_or(0)
    }

    fn piece_offset(&self, p: usize, byte_idx: usize) -> usize {
        self.piece_start
            .and_then(|ps| ps.get(p))
            .copied()
            .map_or(byte_idx, |start| byte_idx.saturating_sub(start))
    }

    fn group(&self, k: usize) -> &str {
        let a = self.group_start.get(k).copied().unwrap_or(self.out.len());
        let b = self
            .group_start
            .get(k + 1)
            .copied()
            .unwrap_or(self.out.len());
        self.out.get(a..b).unwrap_or("")
    }

    fn span_output(&self, start: usize, end: usize) -> String {
        let a = self
            .group_start
            .get(start)
            .copied()
            .unwrap_or(self.out.len());
        let b = self.group_start.get(end).copied().unwrap_or(self.out.len());
        String::from(self.out.get(a..b).unwrap_or(""))
    }

    fn changed(&self, k: usize) -> bool {
        match self.input.get(k) {
            Some(&(b, c)) => self.group(k) != self.text.get(b..b + c.len_utf8()).unwrap_or(""),
            None => false,
        }
    }
}

pub(crate) fn build_changes(
    text: &str,
    out: &str,
    origin: &[usize],
    fixes: Vec<Fix>,
    piece_of: Option<&[usize]>,
    piece_start: Option<&[usize]>,
) -> Vec<Change> {
    let map = SpanMap::new(text, out, origin, piece_of, piece_start);
    let tag_moved_spans: Vec<(usize, usize)> = if map.piece_of.is_some() {
        fixes
            .iter()
            .filter(|f| f.kind == FixKind::TagMoved)
            .map(|f| (f.char_index, f.char_index + f.char_len))
            .collect()
    } else {
        Vec::new()
    };
    let mut changes = initial_changes(&map, &tag_moved_spans);
    attach_fixes(&map, &mut changes, fixes, &tag_moved_spans);
    if map.piece_of.is_some() {
        mark_cross_piece_tags(&map, &mut changes);
    }
    changes.sort_by_key(|c| (c.char_index, c.char_len));
    changes
}

fn initial_changes(map: &SpanMap<'_>, tag_moved_spans: &[(usize, usize)]) -> Vec<Change> {
    let n = map.input.len();
    let tag_group = |k: usize| tag_moved_spans.iter().position(|&(a, b)| k >= a && k < b);
    let mut changes: Vec<Change> = Vec::new();
    let mut k = 0;
    while k < n {
        if !map.changed(k) {
            k += 1;
            continue;
        }
        let first = k;
        let first_piece = map.piece_at(first);
        let first_tag = tag_group(first);
        let mut replacement = String::new();
        while k < n
            && map.changed(k)
            && (map.piece_of.is_none()
                || (map.piece_at(k) == first_piece && tag_group(k) == first_tag))
        {
            replacement.push_str(map.group(k));
            k += 1;
        }
        let byte_index = map.byte_at(first);
        changes.push(Change {
            char_index: first,
            char_len: k - first,
            byte_index,
            byte_len: map.byte_at(k) - byte_index,
            replacement,
            fixes: Vec::new(),
            piece: first_piece,
            piece_byte_index: map.piece_offset(first_piece, byte_index),
        });
    }
    changes
}

/// Hand each repair to the change it overlaps, widening or merging changes so
/// every repair sits inside its change's span and changes never overlap.
fn attach_fixes(
    map: &SpanMap<'_>,
    changes: &mut Vec<Change>,
    fixes: Vec<Fix>,
    tag_moved_spans: &[(usize, usize)],
) {
    for f in fixes {
        let f_start = f.char_index;
        let f_end = f.char_index + f.char_len;
        let cross_piece = map.piece_of.is_some()
            && f_end > f_start
            && map.piece_at(f_start) != map.piece_at(f_end - 1);
        let moves_tag = tag_moved_spans
            .iter()
            .any(|&(a, b)| f_start < b && a < f_end);
        if cross_piece && !moves_tag {
            // Nothing actually moved across pieces: attach a piece-clipped
            // slice of this repair to each piece's own change without merging
            // changes across piece boundaries.
            let mut seg_start = f_start;
            let mut attached = false;
            while seg_start < f_end {
                let p = map.piece_at(seg_start);
                let mut seg_end = seg_start + 1;
                while seg_end < f_end && map.piece_at(seg_end) == p {
                    seg_end += 1;
                }
                let has_hit = changes.iter().any(|c| {
                    c.piece == p
                        && seg_start < c.char_index + c.char_len.max(1)
                        && c.char_index < seg_end
                });
                if has_hit {
                    let byte_index = map.byte_at(seg_start);
                    let clipped = Fix {
                        kind: f.kind,
                        char_index: seg_start,
                        byte_index,
                        char_len: seg_end - seg_start,
                        byte_len: map.byte_at(seg_end) - byte_index,
                        piece: p,
                        piece_byte_index: map.piece_offset(p, byte_index),
                    };
                    attach_one_fix(map, changes, clipped);
                    attached = true;
                }
                seg_start = seg_end;
            }
            if attached {
                continue;
            }
        }
        attach_one_fix(map, changes, f);
    }
}

fn attach_one_fix(map: &SpanMap<'_>, changes: &mut Vec<Change>, f: Fix) {
    let overlaps = |c: &Change, start: usize, end: usize| {
        start < c.char_index + c.char_len.max(1) && c.char_index < end
    };
    let f_start = f.char_index;
    let f_end = f.char_index + f.char_len;
    let mut hit = Vec::new();
    for (idx, c) in changes.iter().enumerate() {
        if overlaps(c, f_start, f_end) {
            hit.push(idx);
        }
    }
    if let Some(&first_idx) = hit.first() {
        let mut start = f_start;
        let mut end = f_end;
        let mut merged_fixes = Vec::new();
        for &idx in &hit {
            if let Some(c) = changes.get(idx) {
                start = start.min(c.char_index);
                end = end.max(c.char_index + c.char_len);
                merged_fixes.extend(c.fixes.iter().copied());
            }
        }
        merged_fixes.push(f);
        merged_fixes.sort_by_key(|x| x.byte_index);
        for &idx in hit.iter().skip(1).rev() {
            changes.remove(idx);
        }
        if let Some(c) = changes.get_mut(first_idx) {
            let byte_index = map.byte_at(start);
            let p = map.piece_at(start);
            c.char_index = start;
            c.char_len = end - start;
            c.byte_index = byte_index;
            c.byte_len = map.byte_at(end) - byte_index;
            c.replacement = map.span_output(start, end);
            c.fixes = merged_fixes;
            c.piece = p;
            c.piece_byte_index = map.piece_offset(p, byte_index);
        }
    } else {
        let end = f.byte_index + f.byte_len;
        let p = map.piece_at(f.char_index);
        changes.push(Change {
            char_index: f.char_index,
            char_len: f.char_len,
            byte_index: f.byte_index,
            byte_len: f.byte_len,
            replacement: String::from(map.text.get(f.byte_index..end).unwrap_or("")),
            fixes: alloc::vec![f],
            piece: p,
            piece_byte_index: map.piece_offset(p, f.byte_index),
        });
    }
}

/// Any real change spanning multiple pieces moves its replacement into the
/// starting piece, so make sure TagMoved is reported for it.
fn mark_cross_piece_tags(map: &SpanMap<'_>, changes: &mut [Change]) {
    for c in changes {
        let spans = (c.char_index..c.char_index + c.char_len).any(|k| map.piece_at(k) != c.piece);
        if spans
            && c.level() != Level::Unfixed
            && !c.fixes.iter().any(|f| f.kind == FixKind::TagMoved)
        {
            c.fixes.push(Fix {
                kind: FixKind::TagMoved,
                char_index: c.char_index,
                byte_index: c.byte_index,
                char_len: c.char_len,
                byte_len: c.byte_len,
                piece: c.piece,
                piece_byte_index: c.piece_byte_index,
            });
            c.fixes.sort_by_key(|x| x.byte_index);
        }
    }
}
