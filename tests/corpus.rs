//! Corpus tests: clean Thai text is broken on purpose, the way real text
//! goes wrong, and every line must come back exactly. The texts and where
//! they come from are listed in tests/data/README.md.

use thai_tidy::{is_normalized_with, normalize_report, normalize_with, Level, Options};

const NIRAT: &str = include_str!("data/nirat-phu-khao-thong.txt");
const MODERN: &str = include_str!("data/modern-sentences.txt");

/// The repairs that must undo every break below.
fn repair() -> Options {
    Options::encoding_only().remove_invisible(true)
}

/// A small, fixed random source, so every run breaks the text the same way.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
}

fn is_mark(c: char) -> bool {
    matches!(c, '\u{0E31}' | '\u{0E33}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}')
}

fn is_consonant(c: char) -> bool {
    ('\u{0E01}'..='\u{0E2E}').contains(&c)
}

/// Tone marks and their low variants in the old PDF codes, from Windows
/// fonts or from Mac fonts.
fn low_tone_code(c: char, mac: bool) -> Option<char> {
    let (win, mac_code) = match c {
        '\u{0E48}' => ('\u{F70A}', '\u{F88B}'),
        '\u{0E49}' => ('\u{F70B}', '\u{F88E}'),
        '\u{0E4A}' => ('\u{F70C}', '\u{F891}'),
        '\u{0E4B}' => ('\u{F70D}', '\u{F894}'),
        '\u{0E4C}' => ('\u{F70E}', '\u{F897}'),
        _ => return None,
    };
    Some(if mac { mac_code } else { win })
}

#[derive(Default, Debug)]
struct Count {
    double_sara_e: usize,
    shuffled: usize,
    split_sara_am: usize,
    doubled_mark: usize,
    invisible: usize,
    pdf_code: usize,
}

/// Break one clean line in the ways real text breaks.
fn corrupt(line: &str, rng: &mut Rng, count: &mut Count) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == 'แ' && rng.chance(50) {
            out.push_str("เเ");
            count.double_sara_e += 1;
            i += 1;
            continue;
        }
        if is_consonant(c) {
            out.push(c);
            let mut marks: Vec<char> = chars[i + 1..]
                .iter()
                .copied()
                .take_while(|&m| is_mark(m))
                .collect();
            i += 1 + marks.len();
            if marks.len() >= 2 && rng.chance(50) {
                marks.reverse();
                count.shuffled += 1;
            }
            if let Some(k) = marks.iter().position(|&m| m == 'ำ') {
                if rng.chance(40) {
                    // ำ typed as nikhahit + sara aa; sara aa is not a mark, so it goes last
                    marks[k] = '\u{0E4D}';
                    marks.push('า');
                    count.split_sara_am += 1;
                }
            }
            if let Some(&m) = marks.first() {
                if rng.chance(15) {
                    marks.insert(0, m);
                    count.doubled_mark += 1;
                }
            }
            for m in marks {
                let mac = rng.chance(50);
                match low_tone_code(m, mac) {
                    Some(code) if rng.chance(15) => {
                        out.push(code);
                        count.pdf_code += 1;
                    }
                    _ => out.push(m),
                }
                if rng.chance(5) {
                    out.push('\u{200B}');
                    count.invisible += 1;
                }
            }
            continue;
        }
        out.push(c);
        if rng.chance(3) {
            out.push('\u{200B}');
            count.invisible += 1;
        }
        i += 1;
    }
    out
}

/// Break every line many times and check that each one comes back exactly.
/// Returns how many lines were not clean to begin with, and the counts.
fn round_trip(text: &str, rounds: u64) -> (usize, usize, Count) {
    let mut count = Count::default();
    let mut unclean = 0;
    let mut lines = 0;
    for (n, line) in text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        lines += 1;
        if !is_normalized_with(line, repair()) {
            unclean += 1;
            continue;
        }
        for round in 0..rounds {
            let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ ((n as u64) << 20) ^ (round + 1));
            let broken = corrupt(line, &mut rng, &mut count);
            let fixed = normalize_with(&broken, repair());
            assert_eq!(fixed, line, "line {n} round {round}: broken {broken:?}");
            // Every repair of these breaks is certain: nothing to check by hand.
            let (_, fixes) = normalize_report(&broken, repair());
            assert!(
                fixes.iter().all(|f| f.kind.level() == Level::Sure),
                "line {n} round {round}: {fixes:?}"
            );
        }
    }
    (lines, unclean, count)
}

#[test]
fn an_old_poem_broken_on_purpose_comes_back_exactly() {
    let (lines, unclean, count) = round_trip(NIRAT, 30);
    assert_eq!(lines, 351);
    // The transcription itself is clean: no line needs a repair.
    assert_eq!(unclean, 0, "lines of the source that need repair");
    eprintln!("นิราศภูเขาทอง: {lines} lines x 30 rounds, breaks {count:?}");
    assert!(count.double_sara_e > 100 && count.shuffled > 1000 && count.split_sara_am > 100);
    assert!(count.doubled_mark > 100 && count.invisible > 1000 && count.pdf_code > 100);
}

#[test]
fn everyday_sentences_broken_on_purpose_come_back_exactly() {
    let (lines, unclean, count) = round_trip(MODERN, 100);
    assert_eq!(lines, 40);
    assert_eq!(unclean, 0, "lines of the source that need repair");
    eprintln!("modern sentences: {lines} lines x 100 rounds, breaks {count:?}");
    assert!(count.double_sara_e > 100 && count.shuffled > 100 && count.split_sara_am > 100);
    assert!(count.doubled_mark > 100 && count.invisible > 100 && count.pdf_code > 100);
}

#[test]
fn clean_texts_come_back_untouched_with_every_preset() {
    for o in [
        Options::encoding_only(),
        Options::new(),
        Options::novel(),
        Options::subtitle(),
    ] {
        for text in [NIRAT, MODERN] {
            for line in text.lines() {
                // Style presets may change spacing or punctuation, never the letters.
                let fixed = normalize_with(line, o);
                let letters = |s: &str| {
                    s.chars()
                        .filter(|c| ('\u{0E01}'..='\u{0E4E}').contains(c))
                        .collect::<String>()
                };
                assert_eq!(letters(&fixed), letters(line), "{line:?} with {o:?}");
            }
        }
    }
}

#[test]
fn corpus_texts_have_no_impossible_marks() {
    let o = Options::encoding_only();
    for text in [NIRAT, MODERN] {
        for line in text.lines() {
            let (_, fixes) = normalize_report(line, o);
            assert!(
                fixes
                    .iter()
                    .all(|f| f.kind != thai_tidy::FixKind::ImpossibleMarks),
                "{line:?}: {fixes:?}"
            );
        }
    }
}
