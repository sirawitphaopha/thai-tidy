//! Speed benchmarks on 0.5–5 MB Thai text across 0%–100% fault rates.
//!
//! Ignored by default because timings in a debug build mean little; run with:
//! `cargo test --release --test speed -- --ignored --nocapture`
//!
//! Two corpus layers are supported automatically:
//! - Layer 1 (default, offline): combines the ~355 KB Public Domain / CC0 files
//!   in `tests/data/` and repeats them to 5 MB in memory.
//! - Layer 2 (non-repeating 5 MB+ real corpus): set `THAI_TIDY_CORPUS=<path>` to
//!   a clean 5 MB+ UTF-8 file (e.g. `bench-data/clean/corpus-5mb-clean.txt`).

use std::borrow::Cow;
use std::time::Instant;
use thai_tidy::{find_all, normalize_pieces, normalize_report, normalize_with, Options};

const FIVE_MB: usize = 5_000_000;

const LAYER1_PARTS: &[&str] = &[
    include_str!("data/nirat-phu-khao-thong.txt"),
    include_str!("data/modern-sentences.txt"),
    include_str!("data/thai-laws-pd.txt"),
    include_str!("data/classical-prose-pd.txt"),
    include_str!("data/subtitles-dialogue-cc0.srt"),
];

fn load_clean_5mb() -> (&'static str, String) {
    if let Ok(path) = std::env::var("THAI_TIDY_CORPUS") {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if text.len() >= FIVE_MB {
                return (
                    "Layer 2 (external 5 MB non-repeating)",
                    slice_utf8(&text, FIVE_MB).to_owned(),
                );
            }
        }
    }
    let mut base = String::new();
    for part in LAYER1_PARTS {
        base.push_str(part);
        base.push('\n');
    }
    let mut out = String::with_capacity(FIVE_MB + base.len());
    while out.len() < FIVE_MB {
        out.push_str(&base);
    }
    (
        "Layer 1 (tests/data PD/CC0)",
        slice_utf8(&out, FIVE_MB).to_owned(),
    )
}

fn slice_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn is_upper_or_lower_vowel(c: char) -> bool {
    matches!(c, '\u{0E31}' | '\u{0E34}'..='\u{0E3A}')
}

fn is_tone(c: char) -> bool {
    matches!(c, '\u{0E48}'..='\u{0E4B}')
}

fn tone_to_pdf_pua(c: char) -> char {
    match c {
        '\u{0E48}' => '\u{F70A}',
        '\u{0E49}' => '\u{F70B}',
        '\u{0E4A}' => '\u{F70C}',
        '\u{0E4B}' => '\u{F70D}',
        _ => c,
    }
}

/// Reverse-engineered fault injection (0 tokens, deterministic, supports
/// compound multi-faults within the same word: e.g. แ→เเ + swapped tone/vowel
/// + decomposed ำ + legacy PDF PUA + ZWSP all on one word).
fn corrupt_line(line: &str, seed: usize) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len() + 32);
    let mut i = 0;
    let mut hit = seed;

    while i < chars.len() {
        let c = chars[i];
        // 1. แ -> เเ (hits every word with แ, skipping rare เแ typos in raw text)
        if c == 'แ' && (i == 0 || chars[i - 1] != 'เ') {
            out.push('เ');
            out.push('เ');
            hit = hit.wrapping_add(1);
            i += 1;
            continue;
        }
        // 2. Tone + ำ -> ำ + tone OR decomposed ํ + า (and optional ZWSP)
        if is_tone(c) && i + 1 < chars.len() && chars[i + 1] == 'ำ' {
            if hit % 2 == 0 {
                out.push('ำ');
                out.push(c);
            } else {
                out.push(c);
                out.push('\u{0E4D}');
                out.push('า');
            }
            hit = hit.wrapping_add(1);
            i += 2;
            continue;
        }
        // 3. Standalone ำ on a Thai consonant -> decomposed ํ + า
        if c == 'ำ' && hit % 3 == 0 && i > 0 && ('\u{0E01}'..='\u{0E2E}').contains(&chars[i - 1])
        {
            out.push('\u{0E4D}');
            out.push('า');
            hit = hit.wrapping_add(1);
            i += 1;
            continue;
        }
        // 4. Upper/lower vowel + tone -> swapped tone + vowel (+ compound duplicate/PUA/ZWSP)
        if is_upper_or_lower_vowel(c) && i + 1 < chars.len() && is_tone(chars[i + 1]) {
            let tone = chars[i + 1];
            match hit % 4 {
                0 => {
                    out.push(tone);
                    out.push(c);
                }
                1 => {
                    out.push(tone_to_pdf_pua(tone));
                    out.push(c);
                }
                2 => {
                    // Compound: swapped + duplicated tone + ZWSP
                    out.push(tone);
                    out.push(tone);
                    out.push(c);
                    out.push('\u{200B}');
                }
                _ => {
                    out.push(c);
                    out.push(tone);
                    out.push(tone);
                }
            }
            hit = hit.wrapping_add(1);
            i += 2;
            continue;
        }
        // 5. Bare tone mark on a Thai consonant -> duplicate or PDF PUA
        if is_tone(c) && i > 0 && ('\u{0E01}'..='\u{0E2E}').contains(&chars[i - 1]) {
            match hit % 5 {
                0 => {
                    out.push(c);
                    out.push(c);
                }
                1 => {
                    out.push(tone_to_pdf_pua(c));
                }
                2 => {
                    out.push(c);
                    out.push('\u{200B}');
                }
                _ => out.push(c),
            }
            hit = hit.wrapping_add(1);
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn inject_faults(clean: &str, pct: usize) -> String {
    if pct == 0 {
        return clean.to_owned();
    }
    let mut out = String::with_capacity(clean.len() + clean.len() / 16);
    for (idx, line) in clean.split_inclusive('\n').enumerate() {
        let bucket = (idx.wrapping_mul(37).wrapping_add(13)) % 100;
        if bucket < pct {
            out.push_str(&corrupt_line(line, idx));
        } else {
            out.push_str(line);
        }
    }
    out
}

fn bench_opts() -> Options {
    Options::encoding_only()
        .remove_invisible(true)
        .unify_spaces(true)
        .allow_placeholder_base(true)
        .collapse_repeated_leading_vowels(true)
}

#[test]
#[ignore]
fn size_scaling_0_5_to_5mb() {
    let (source, clean_5mb) = load_clean_5mb();
    let dirty_5mb = inject_faults(&clean_5mb, 25);
    let opts = bench_opts();
    let sizes: &[(&str, usize)] = &[
        ("0.5 MB", 500_000),
        ("1.0 MB", 1_000_000),
        ("2.0 MB", 2_000_000),
        ("3.0 MB", 3_000_000),
        ("4.0 MB", 4_000_000),
        ("5.0 MB", 5_000_000),
    ];

    println!("\n=== Suite 1: Size scaling (0.5 -> 5.0 MB · 25% dirty · {source}) ===");
    println!("| Size | Clean 0% (ms) | Dirty 25% (ms) | Report 25% (ms) | Fixes | KMP find_all (ms) | Hits |");
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: |");

    for &(label, bytes) in sizes {
        let c_slice = slice_utf8(&clean_5mb, bytes);
        let d_slice = slice_utf8(&dirty_5mb, bytes);

        let t = Instant::now();
        let res = normalize_with(c_slice, opts);
        let clean_ms = t.elapsed().as_secs_f64() * 1000.0;
        assert!(matches!(res, Cow::Borrowed(_)));

        let t = Instant::now();
        let _fixed = normalize_with(d_slice, opts).into_owned();
        let dirty_ms = t.elapsed().as_secs_f64() * 1000.0;

        let t = Instant::now();
        let (_, fixes) = normalize_report(d_slice, opts);
        let report_ms = t.elapsed().as_secs_f64() * 1000.0;

        let t = Instant::now();
        let hits = find_all(d_slice, "และ");
        let kmp_ms = t.elapsed().as_secs_f64() * 1000.0;

        println!(
            "| {label} | {clean_ms:.1} | {dirty_ms:.1} | {report_ms:.1} | {} | {kmp_ms:.1} | {} |",
            fixes.len(),
            hits.len()
        );
        assert!(clean_ms < 2000.0, "{label} clean took {clean_ms:.1} ms");
        assert!(dirty_ms < 10_000.0, "{label} dirty took {dirty_ms:.1} ms");
    }
}

#[test]
#[ignore]
fn error_rate_scaling_5mb() {
    let (source, clean_5mb) = load_clean_5mb();
    let opts = bench_opts();
    let rates: &[usize] = &[0, 10, 25, 50, 75, 100];

    println!("\n=== Suite 2: Error-rate scaling on 5.0 MB (0% -> 100% · {source}) ===");
    println!("| Fault rate | normalize_with (ms) | normalize_report (ms) | Fixes | normalize_pieces (ms) | KMP find_all (ms) | Hits |");
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: |");

    for &pct in rates {
        let text = inject_faults(&clean_5mb, pct);

        let t = Instant::now();
        let fixed_cow = normalize_with(&text, opts);
        let norm_ms = t.elapsed().as_secs_f64() * 1000.0;
        if pct == 0 {
            assert!(matches!(fixed_cow, Cow::Borrowed(_)));
        }
        let fixed = fixed_cow.into_owned();
        if fixed != clean_5mb {
            for (ln, (a, b)) in fixed.lines().zip(clean_5mb.lines()).enumerate() {
                if a != b {
                    panic!(
                        "round-trip mismatch at {pct}% line {}:\n  got:  {a}\n  want: {b}",
                        ln + 1
                    );
                }
            }
            panic!(
                "round-trip length mismatch at {pct}%: {} vs {}",
                fixed.len(),
                clean_5mb.len()
            );
        }

        let t = Instant::now();
        let (_, fixes) = normalize_report(&text, opts);
        let report_ms = t.elapsed().as_secs_f64() * 1000.0;

        let pieces: Vec<&str> = text.split_inclusive('\n').collect();
        let t = Instant::now();
        let (out, _) = normalize_pieces(&pieces, opts);
        let pieces_ms = t.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(out.concat(), fixed);

        let t = Instant::now();
        let hits = find_all(&text, "และ");
        let kmp_ms = t.elapsed().as_secs_f64() * 1000.0;

        println!(
            "| {pct}% | {norm_ms:.1} | {report_ms:.1} | {} | {pieces_ms:.1} | {kmp_ms:.1} | {} |",
            fixes.len(),
            hits.len()
        );
        assert!(norm_ms < 10_000.0, "{pct}% norm took {norm_ms:.1} ms");
    }
}
