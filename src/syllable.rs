//! One Thai syllable: a consonant and the vowel and tone marks on it, put
//! back in the standard order.

use alloc::string::String;

pub(crate) const SARA_E: char = '\u{0E40}'; // เ
pub(crate) const SARA_AE: char = '\u{0E41}'; // แ
pub(crate) const SARA_AA: char = '\u{0E32}'; // า
pub(crate) const SARA_AM: char = '\u{0E33}'; // ำ
const NIKHAHIT: char = '\u{0E4D}'; // ํ

/// Position of a combining mark inside a Thai cluster, in canonical order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Slot {
    /// ุ ู
    Below = 0,
    /// ฺ (phinthu)
    Phinthu = 1,
    /// ั ิ ี ึ ื ็
    Above = 2,
    /// ํ when it is not part of sara am
    Nikhahit = 3,
    /// ่ ้ ๊ ๋
    Tone = 4,
    /// ์ ๎
    Silent = 5,
}

const SLOT_COUNT: usize = 6;

fn slot_of(c: char) -> Option<Slot> {
    match c {
        '\u{0E38}' | '\u{0E39}' => Some(Slot::Below),
        '\u{0E3A}' => Some(Slot::Phinthu),
        '\u{0E31}' | '\u{0E34}'..='\u{0E37}' | '\u{0E47}' => Some(Slot::Above),
        NIKHAHIT => Some(Slot::Nikhahit),
        '\u{0E48}'..='\u{0E4B}' => Some(Slot::Tone),
        '\u{0E4C}' | '\u{0E4E}' => Some(Slot::Silent),
        _ => None,
    }
}

pub(crate) fn is_mark(c: char) -> bool {
    slot_of(c).is_some()
}

/// Thai consonants ก to ฮ (ฤ and ฦ included).
pub(crate) fn is_thai_consonant(c: char) -> bool {
    ('\u{0E01}'..='\u{0E2E}').contains(&c)
}

/// The order in which mark places were seen in one cluster. A cluster has at
/// most one mark per place, so a small fixed array is enough and nothing is
/// allocated per cluster.
struct SeenOrder {
    buf: [Slot; SLOT_COUNT],
    len: usize,
}

impl SeenOrder {
    fn new() -> Self {
        SeenOrder {
            buf: [Slot::Below; SLOT_COUNT],
            len: 0,
        }
    }

    fn remove(&mut self, target: Slot) {
        let mut w = 0;
        for r in 0..self.len {
            if self.buf[r] != target {
                self.buf[w] = self.buf[r];
                w += 1;
            }
        }
        self.len = w;
    }

    fn push(&mut self, slot: Slot) {
        if self.len < SLOT_COUNT {
            self.buf[self.len] = slot;
            self.len += 1;
        }
    }

    fn out_of_order(&self) -> bool {
        self.buf[..self.len].windows(2).any(|w| w[0] > w[1])
    }
}

/// What happened while rebuilding one cluster.
#[derive(Default)]
pub(crate) struct ClusterResult {
    /// Number of input characters consumed after the consonant.
    pub consumed: usize,
    pub reordered: bool,
    /// The same mark was typed twice, or a nikhahit sat under sara am.
    pub duplicate: bool,
    /// Two different marks competed for one place (two tone marks, two upper
    /// vowels); the last one was kept. This is a guess.
    pub conflict: bool,
    pub composed: bool,
    /// Marks on this consonant cannot coexist in Thai (reported only).
    pub impossible: bool,
}

impl ClusterResult {
    pub fn changed(&self) -> bool {
        self.reordered || self.duplicate || self.conflict || self.composed
    }
}

/// Rebuild the marks that follow a Thai consonant.
///
/// `rest` starts right after the consonant.
pub(crate) fn rebuild_cluster(rest: &[char], out: &mut String) -> ClusterResult {
    let mut slots: [Option<char>; SLOT_COUNT] = [None; SLOT_COUNT];
    let mut seen_order = SeenOrder::new();
    let mut has_am = false;
    let mut am_before_marks = false;
    let mut res = ClusterResult::default();
    let mut i = 0;

    while i < rest.len() {
        let m = rest[i];
        if m == SARA_AM {
            if has_am {
                res.duplicate = true;
            }
            has_am = true;
            i += 1;
            continue;
        }
        if m == SARA_AA && slots[Slot::Nikhahit as usize].is_some() && !has_am {
            // ํ + า  ->  ำ
            slots[Slot::Nikhahit as usize] = None;
            seen_order.remove(Slot::Nikhahit);
            has_am = true;
            res.composed = true;
            i += 1;
            continue;
        }
        match slot_of(m) {
            Some(slot) => {
                if has_am {
                    am_before_marks = true;
                }
                let idx = slot as usize;
                if let Some(old) = slots[idx] {
                    if old == m {
                        res.duplicate = true;
                    } else {
                        res.conflict = true;
                    }
                    seen_order.remove(slot);
                }
                slots[idx] = Some(m); // last one wins
                seen_order.push(slot);
                i += 1;
            }
            None => break,
        }
    }

    // Sara am already carries a nikhahit; a second one draws two circles.
    if has_am && slots[Slot::Nikhahit as usize].is_some() {
        slots[Slot::Nikhahit as usize] = None;
        seen_order.remove(Slot::Nikhahit);
        res.duplicate = true;
    }

    let has_above = slots[Slot::Above as usize].is_some();
    let has_below_vowel = slots[Slot::Below as usize].is_some();
    let has_phinthu = slots[Slot::Phinthu as usize].is_some();
    let has_below = has_below_vowel || has_phinthu;
    let maitaikhu_with_tone =
        slots[Slot::Above as usize] == Some('\u{0E47}') && slots[Slot::Tone as usize].is_some();
    res.impossible = (has_above && has_below)
        || (has_below_vowel && has_phinthu)
        || (has_am && (has_above || has_below))
        || maitaikhu_with_tone;

    if res.impossible {
        // Leave impossible mark sets exactly as typed so the user sees the
        // original text with an Unfixed warning rather than a guessed reorder.
        out.extend(rest.get(..i).unwrap_or_default().iter().copied());
        return ClusterResult {
            consumed: i,
            impossible: true,
            ..ClusterResult::default()
        };
    }

    res.reordered = am_before_marks || seen_order.out_of_order();
    for m in slots.iter().flatten() {
        out.push(*m);
    }
    if has_am {
        out.push(SARA_AM);
    }
    res.consumed = i;
    res
}

/// Would [`rebuild_cluster`] change the marks after this consonant? Same
/// rules, but only reads: no copy is made. `rest` yields the characters right
/// after the consonant.
pub(crate) fn cluster_needs_fix(rest: impl Iterator<Item = char>) -> bool {
    let mut last: Option<Slot> = None;
    let mut has_am = false;
    let mut has_nikhahit = false;
    let mut last_above: Option<char> = None;
    let mut has_below_vowel = false;
    let mut has_phinthu = false;
    let mut has_tone = false;
    let mut dirty = false;
    for m in rest {
        if m == SARA_AM {
            if has_am || has_nikhahit {
                dirty = true;
            }
            has_am = true;
            continue;
        }
        if m == SARA_AA && has_nikhahit && !has_am {
            has_nikhahit = false;
            has_am = true;
            dirty = true;
            continue;
        }
        match slot_of(m) {
            Some(slot) => {
                if has_am || last.is_some_and(|l| slot <= l) {
                    dirty = true;
                }
                match slot {
                    Slot::Above => last_above = Some(m),
                    Slot::Below => has_below_vowel = true,
                    Slot::Phinthu => has_phinthu = true,
                    Slot::Tone => has_tone = true,
                    Slot::Nikhahit => has_nikhahit = true,
                    Slot::Silent => {}
                }
                last = Some(slot);
            }
            None => break,
        }
    }
    let has_above = last_above.is_some();
    let has_below = has_below_vowel || has_phinthu;
    let impossible = (has_above && has_below)
        || (has_below_vowel && has_phinthu)
        || (has_am && (has_above || has_below))
        || (last_above == Some('\u{0E47}') && has_tone);
    dirty && !impossible
}
