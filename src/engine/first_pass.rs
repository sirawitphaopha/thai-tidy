//! First pass of the engine: drops invisible characters, turns legacy PDF
//! codes into standard Thai, and optionally removes orphan marks before the
//! main pass reads neighbours.

use alloc::string::String;
use alloc::vec::Vec;

use super::thai::has_placeholder_base;
use crate::glyphs::{is_invisible, joins_emoji, ZWJ};
use crate::old_pdf::{pua_runs_to_convert, pua_to_thai};
use crate::report::{FixKind, Reporter};
use crate::syllable::{is_mark, is_thai_consonant, rebuild_cluster, SARA_AM};
use crate::Options;

/// Is the invisible character at `k` to be removed?
fn drop_invisible(raw: &[char], k: usize, o: Options) -> bool {
    o.remove_invisible
        && raw
            .get(k)
            .is_some_and(|&c| is_invisible(c) && !(c == ZWJ && joins_emoji(raw, k)))
}

/// First pass: drop invisible characters and turn old PDF codes into Thai, so
/// that every later rule looks at the text as it will finally read. Returns
/// the text and the input position of each kept character.
pub(super) fn first_pass(
    text: &str,
    o: Options,
    rep: &mut Reporter<'_>,
) -> (Vec<char>, Vec<usize>) {
    let raw: Vec<char> = text.chars().collect();
    let dropped: Vec<bool> = (0..raw.len()).map(|k| drop_invisible(&raw, k, o)).collect();
    let convert = if o.fix_pdf_codes {
        pua_runs_to_convert(&raw, &dropped)
    } else {
        Vec::new()
    };
    let mut chars: Vec<char> = Vec::with_capacity(raw.len());
    let mut at: Vec<usize> = Vec::with_capacity(raw.len());
    for (k, &c) in raw.iter().enumerate() {
        if dropped.get(k) == Some(&true) {
            rep.fix(FixKind::InvisibleRemoved, k, 1);
            continue;
        }
        let mut c = c;
        if convert.get(k) == Some(&true) {
            if let Some(t) = pua_to_thai(c) {
                c = t;
                rep.fix(FixKind::PdfCode, k, 1);
            }
        }
        chars.push(c);
        at.push(k);
    }
    if o.drop_orphan_marks {
        drop_orphans(&mut chars, &mut at, o.allow_placeholder_base, rep);
    }
    (chars, at)
}

/// Remove marks that no consonant would take, reporting each run. Done in the
/// first pass so that rules looking at neighbours (a quote after a digit)
/// see the text as it will finally read.
fn drop_orphans(
    chars: &mut Vec<char>,
    at: &mut Vec<usize>,
    allow_placeholder: bool,
    rep: &mut Reporter<'_>,
) {
    let mut keep = alloc::vec![true; chars.len()];
    let mut scratch = String::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if is_thai_consonant(c) {
            // The same marks the syllable step will take.
            let rest = chars.get(i + 1..).unwrap_or_default();
            scratch.clear();
            i += 1 + rebuild_cluster(rest, &mut scratch).consumed;
        } else if is_mark(c) || c == SARA_AM {
            let first = i;
            let allowed = allow_placeholder && has_placeholder_base(chars, first);
            while chars.get(i).is_some_and(|&m| is_mark(m) || m == SARA_AM) {
                if !allowed {
                    if let Some(k) = keep.get_mut(i) {
                        *k = false;
                    }
                }
                i += 1;
            }
            if !allowed {
                let start = at.get(first).copied().unwrap_or(0);
                let end = at.get(i - 1).copied().unwrap_or(start);
                rep.fix(FixKind::OrphanMarkRemoved, start, end - start + 1);
            }
        } else {
            i += 1;
        }
    }
    let mut flags = keep.iter();
    chars.retain(|_| flags.next() == Some(&true));
    let mut flags = keep.iter();
    at.retain(|_| flags.next() == Some(&true));
}
