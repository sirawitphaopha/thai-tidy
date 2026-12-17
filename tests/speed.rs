//! Speed on long text. Ignored by default because timings in a debug build
//! mean little; run with
//! `cargo test --release --test speed -- --ignored --nocapture`.

use std::time::Instant;
use thai_tidy::{normalize_pieces, normalize_report, normalize_with, Options};

fn long_text(bytes: usize, line: &str) -> String {
    let mut s = String::with_capacity(bytes + line.len());
    while s.len() < bytes {
        s.push_str(line);
    }
    s
}

#[test]
#[ignore]
fn three_megabytes() {
    let clean = long_text(3_000_000, "แม่น้ำเจ้าพระยาไหลผ่านกรุงเทพมหานคร ศักดิ์สิทธิ์ ฤๅษี ปู่ ขี้\n");
    let dirty = long_text(
        3_000_000,
        "เเม่น\u{0E33}\u{0E49}ไหล \"ไปๆ มาๆ...\" จอ 24\" ราคา 100 บาท\n",
    );

    let t = Instant::now();
    assert!(matches!(
        normalize_with(&clean, Options::novel()),
        std::borrow::Cow::Borrowed(_)
    ));
    let clean_ms = t.elapsed().as_millis();

    let t = Instant::now();
    let fixed = normalize_with(&dirty, Options::novel()).into_owned();
    let dirty_ms = t.elapsed().as_millis();

    let t = Instant::now();
    let (_, fixes) = normalize_report(&dirty, Options::novel());
    let report_ms = t.elapsed().as_millis();

    let pieces: Vec<&str> = dirty.split_inclusive('\n').collect();
    let t = Instant::now();
    let (out, _) = normalize_pieces(&pieces, Options::novel());
    let pieces_ms = t.elapsed().as_millis();
    assert_eq!(out.concat(), fixed);

    println!(
        "clean {clean_ms} ms · dirty {dirty_ms} ms · report {report_ms} ms ({} fixes) · pieces {pieces_ms} ms ({} pieces)",
        fixes.len(),
        pieces.len()
    );
    // Generous ceilings so a slow machine does not fail, but a blow-up does.
    assert!(clean_ms < 500, "clean text took {clean_ms} ms");
    assert!(dirty_ms < 3000 && report_ms < 5000 && pieces_ms < 5000);
}
