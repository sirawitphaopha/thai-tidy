# thai-tidy

**English** | [ไทย](README.th.md)

[![Rust](https://img.shields.io/github/actions/workflow/status/sirawitphaopha/thai-tidy/ci.yml?branch=main&logo=github&label=Rust)](https://github.com/sirawitphaopha/thai-tidy/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/thai-tidy?label=crates.io)](https://crates.io/crates/thai-tidy)
[![docs](https://img.shields.io/docsrs/thai-tidy?label=docs)](https://docs.rs/thai-tidy)
[![rust](https://img.shields.io/crates/msrv/thai-tidy?label=rust)](https://github.com/sirawitphaopha/thai-tidy/blob/main/Cargo.toml)

**[Try it in your browser](https://sirawitphaopha.github.io/thai-tidy/demo/)**: paste any Thai text and see every repair, with nothing to install.

Thai text often looks perfect on screen while the characters underneath are in the wrong order. A reader never notices, but search, comparison and sorting quietly fail: `เเม่` typed with two `เ` is not the word `แม่`, and a tone mark typed before its vowel makes a different string from the correct one. `thai-tidy` puts such text back into the standard order, and can also tidy the writing style of a whole manuscript so it reads consistently. It is made for novels, subtitles and file names.

```rust
use thai_tidy::{normalize, normalize_with, Options};

assert_eq!(normalize("เเม่"), "แม่");            // two sara e (เ)  ->  sara ae (แ)
assert_eq!(normalize("Hello น้ำ"), "Hello น้ำ"); // already correct: untouched
assert_eq!(normalize("เด็กๆชอบ"), "เด็ก ๆ ชอบ");  // mai yamok (ๆ) spaced by default

// the preset for novels
assert_eq!(
    normalize_with("\" ไปๆ มาๆ... \"  เขาว่า", Options::novel()),
    "“ไป ๆ มา ๆ…” เขาว่า"
);
```

The full guide, with every function, every option and the version history, is in [GUIDE.md](GUIDE.md).

## What's new

**0.3.4**

- Lower vowel (`ุ`, `ู`) combined with phinthu (`ฺ`) on the same consonant is now left as typed and reported as `FixKind::ImpossibleMarks` (`Level::Unfixed`) without allocating on the fast path
- Added `FixKind::MixedLeadingVowels` (`Level::Unfixed`) to flag adjacent different Thai leading vowels (`เแ`, `ไแ`, `โแ`, `แเ`) without guessing a replacement
- Expanded `SearchOptions` (Rust and `bindings/npm`): `ignore_paiyan_spaces` (`ขนมฯลฯมากมาย` meets `ขนม ฯลฯ มากมาย`, `กรุงเทพฯ` meets `กรุงเทพ ฯ`) and `ignore_am_pm_spaces` (`10:30PM` meets `10:30 PM`) are on by default, and `ignore_tonemarks` (`ว่ากล่าว` meets `วากล่าว`, `แม่น้ำ` meets `แมนำ`) is off by default (with a toggle button in the web playground search bar)
- Always-on encoding repair for `ฤา` -> `ฤๅ` and `ฦา` -> `ฦๅ` (`FixKind::SaraAaForLakkhangyao`, `Level::Sure`), automatically applied in `search_key` and `find_all` as well

**0.3.3**

- Upgraded `find_all_with` (`src/search/find.rs`) to linear-time KMP (`O(N + M)`), eliminating worst-case slowdown on long repetitive text
- `allow_placeholder_base`: treats grammatical placeholders (`-`, en-dash `–`, dotted circle `◌`, and `&nbsp;`) before a Thai mark as a valid base instead of flagging `OrphanMark` (off by default)
- `collapse_repeated_leading_vowels`: collapses repeated identical leading vowels (`แแ` -> `แ`, `โโ` -> `โ`, `ไไ` -> `ไ`, `ใใ` -> `ใ`, including `เเแ` / `แเเ` / `เเเเ` -> `แ`) as `FixKind::RepeatedLeadingVowelCollapsed` (`Level::Check`); on in `new()`, `novel()`, and `subtitle()`, off in `encoding_only()`
- Brought `bindings/npm` to full Rust parity (`SearchOptions`, `searchKeyWith`, `findAllWith`, `applyChange`, `applyChangeToPieces`, and `build.mjs --check` wired into `just check` and CI)
- Expanded the Public Domain / CC0 multi-genre corpus in `tests/data/` (~355 KB), added a live `355 KB` stress-test button in `demo/web`, and added 0.5–5.0 MB / 0%–100% fault-rate benchmarks with Mermaid scaling charts

**0.3.2**

- Fixed idempotence when a clock time with dotted AM/PM meets an ellipsis (`10:30a.m...` -> `10:30 a.m…` on the first pass)
- Fixed idempotence and digit preservation when a spaced-dot ellipsis precedes a clock time (`. . .10:30PM` -> `...10:30 PM`, `. . .10:30 PM` stays Arabic even with `Digits::Thai`)
- Fixed `normalize_pieces_changes` and `Change::apply_to_pieces` so edits that do not move characters across tags (`PaiyanSpacing`, `AmPmSpace`, `TrailingSpace`, `Level::Unfixed`) keep every piece intact without emitting a false `TagMoved`
- Added `#[must_use]` on public pure functions, skipped allocation for `ImpossibleMarks` on the fast path, hardened the WebAssembly FFI bridges, expanded property tests and npm parity checks, and added a `justfile`

**0.3.1**

- Impossible mark combinations (`กิู` `ก่็` `กำุ`) are left as typed with only `FixKind::ImpossibleMarks` (`Level::Unfixed`), no longer reordered
- An ellipsis (`...` or `…`) before a clock time is treated as a word boundary rather than a decimal point (`…10:30PM` and `...10:30PM` stay stable, `1.5pm` still untouched)
- Try-it page 0.1.5: switches for the two 0.3.0 options, names for the three new report kinds, and a toolbar that stays on one row on every screen

**0.3.0**

- `trim_trailing_spaces`: removes trailing spaces, tabs and odd spaces at line ends and the end of the text (on in `Options::subtitle()`, `FixKind::TrailingSpace`)
- `FixKind::ImpossibleMarks` (`Level::Unfixed`): reports incompatible Thai mark combinations (`กิู` `กิำ` `ก็่`) without modifying text
- `paiyan_spacing`: Royal Institute spacing for `ฯลฯ` and `ฯ`, leaving `ฯพณฯ` untouched (off by default, `FixKind::PaiyanSpacing`)
- `normalize_pieces_changes` and `Change::apply_to_pieces` for per-point fixes on tagged lines
- npm WebAssembly package in `bindings/npm/`

**0.2.0**

- Some results differ from 0.1.x; the guide lists them in section 9 under 0.2.0
- `normalize_pieces`: `เเ` split across a tag now emits `TagMoved`
- Time + AM/PM rules now validate real clock times (leaving `1000pm`, `2026am`, `1.5pm` alone) and handle multiple spaces before AM/PM
- Mai yamok (ๆ) no longer adds extra spaces next to unpaired quotes on a line, and recognizes novel brackets (`「」` `『』` `【】` `《》` `〈〉`)
- Fixes for Unicode 15.1 arrow-ZWJ emoji, `QuoteSpacing` report spans with odd spaces, repeated leading vowel runs (`โโโ`), and PUA tone marks before consonants

**0.1.7+hotfix.1**

- The crate builds again with only the `serde` feature on; it failed since 0.1.1 because serde was used without its `alloc` part. Nothing else changes

**0.1.7**

- A space between a time and AM or PM, `10:30PM` to `10:30 PM` (`space_before_am_pm`, on by default, can be turned off)
- A time followed by AM or PM keeps its digits, so `10:30 PM` no longer becomes `๑๐:๓๐ PM`
- A quote that nothing on its line could close is left as typed: dialogue that goes on to the next line no longer gets its closing mark turned into an opening one

**0.1.6**

- Search is configurable: `search_key_with` and `find_all_with` take a `SearchOptions` (what counts as the same), and `. . .` is found by `...`
- An ellipsis written across a tag now asks for the tag to be checked (`TagMoved`)
- Old PDF codes no longer turn into a tone mark standing alone after a space

**0.1.5**

- Old PDF codes from Mac fonts (U+F884 to U+F89E) are turned back into Thai too, by the same option `fix_pdf_codes`
- New corpus tests: an old poem in the public domain and everyday sentences, broken on purpose tens of thousands of times, all come back exactly
- Every push to GitHub runs the tests, clippy, the oldest supported Rust, a `no_std` build and the try-it page

**Earlier versions**

- **0.1.4** read `. . .` as an ellipsis (`spaced_dots`, off by default) · a guide for Word files
- **0.1.3** the subtitle preset `Options::subtitle()` · two search fixes
- **0.1.2** `search_key` and `find_all`: text typed with the wrong codes is still found
- **0.1.1** `normalize_changes` (proposed text for every repair) · `drop_orphan_marks` · the try-it page

Every version in detail: [GUIDE.md](GUIDE.md), section 9.

## Part 1: encoding repairs (always on)

These mistakes look identical to the correct text but are stored differently. Text that is already correct is never changed, not even by one character.

| Mistake | Stored as | Repaired to |
| --- | --- | --- |
| Two sara e (เ) typed for sara ae (แ) | `เ` `เ` `ม` `่` | `แ` `ม` `่` |
| Tone mark before an upper vowel | `ข` `้` `ี` | `ข` `ี` `้` |
| Tone mark before a lower vowel | `ป` `่` `ู` | `ป` `ู` `่` |
| Sara am (ำ) before the tone mark | `น` `ำ` `้` | `น` `้` `ำ` |
| Sara am (ำ) built from nikhahit (ํ) and sara aa (า) | `น` `้` `ํ` `า` | `น` `้` `ำ` |
| The same mark typed twice | `ก` `่` `่` | `ก` `่` |
| Two different tone marks or upper vowels on one consonant | `ก` `่` `้` / `ก` `ิ` `ี` | `ก` `้` / `ก` `ี` (the last one wins, reported as a guess) |
| Nikhahit (ํ) on top of sara am (ำ) | `ก` `ํ` `ำ` | `ก` `ำ` |
| Sara aa (า) typed for lakkhangyao (ๅ) after ฤ or ฦ | `ฤ` `า` `ษ` `ี` | `ฤ` `ๅ` `ษ` `ี` |
| Codes left by old Thai PDF fonts | `ก` `U+F70A` | `ก` `่` |

**Reported only, left untouched (`Level::Unfixed`, always on):**

| Issue | Example | What happens |
| --- | --- | --- |
| Orphan vowel or tone mark with no base consonant | ` ่` at line start or after a space | Reported as `OrphanMark` (removable with `drop_orphan_marks(true)`) |
| Repeated leading vowel | `โโ`, `ใใ`, `ไไ`, `แแ` | Reported as `RepeatedLeadingVowel` |
| Impossible mark combination on one consonant | `กิู`, `ก่็`, `กำุ` | Reported as `ImpossibleMarks` |

### Codes from old Thai PDF fonts

Thai fonts made before OpenType kept their lowered and shifted tone marks, and the forms of ญ and ฐ without their tails, in the private use area: Windows fonts from U+F700 to U+F71A, Mac fonts from U+F884 to U+F89E. Copy text out of a PDF that uses such a font and you get strange symbols where the tone marks should be. All 27 codes of each set are turned back into ordinary Thai letters.

The table was checked entry by entry against two independent sources, HarfBuzz (`hb-ot-shaper-thai.cc`) and libthai (`thrend.c` with `thwchar.c`), and every entry agrees. The Macintosh set (U+F884 to U+F89E) was checked the same way against HarfBuzz and the Thai shaping notes at linux.thai.net, and all 27 entries agree.

Some icon fonts use the same codes. Codes that sit next to each other (spaces between them are ignored) count as one group, and a group is converted only when it touches real Thai text, or when it holds a tail-less ญ or ฐ together with at least one more code. Two icons in an English sentence are therefore left alone. Turn the repair off with `fix_pdf_codes(false)`.

## Part 2: writing style

Two style choices are on by default: mai yamok (ๆ) spaced the Royal Institute way, with a space on both sides, and a space between a time and AM or PM. Everything else is off until you turn it on. To leave the style completely alone, use `Options::encoding_only()`.

| Option | What it does |
| --- | --- |
| `remove_invisible` | Removes invisible characters picked up when copying from the web, such as zero width spaces and soft hyphens. The joiner inside an emoji (👨‍👩‍👧) is kept |
| `drop_orphan_marks` | Removes vowels and tone marks with no consonant in front (a stray mark typed at the start of a line or after a space). Screens hide them, printers show them. Each removal is reported for a check |
| `unify_spaces` | Turns characters that only look like a space (a no-break space, for instance) into a plain space |
| `collapse_spaces` | Turns two or more spaces in a row into one. Line breaks and tabs are left alone |
| `yamok(Yamok::Spaced)` | **On by default.** Royal Institute spacing, `เด็ก ๆ ชอบ`. No space is added before closing punctuation such as `”` `!` `…`, nor after an opening bracket or quote, as in `(ๆ)`. A no-break space in front of ๆ counts as its space. Spaced is the only style offered |
| `yamok(Yamok::Keep)` | Leaves mai yamok (ๆ) alone |
| `ellipsis(Ellipsis::Char)` | Turns `...` or `....` into a single `…`. A deliberate `……` stays |
| `ellipsis(Ellipsis::Dots)` | Turns `…` into three full stops |
| `spaced_dots(true)` | Reads `. . .` (full stops with spaces between) as an ellipsis, written in the chosen style. Lists like `1. 2. 3.` are left alone. Off by default |
| `quotes(Quotes::Curly)` | Curly quotes `“ ”` `‘ ’`. Straight quotes become curly, and curly ones facing the wrong way are turned around |
| `quotes(Quotes::Straight)` | Straight quotes `"` `'` everywhere |
| `tight_quotes(true)` | Removes the spaces just inside quotes, `“ ไปกัน ”` becomes `“ไปกัน”`. Spaces outside stay |
| `quote_scope(QuoteScope::Text)` | Pairs quotes across lines, for one piece of dialogue that spans several lines such as one subtitle event. The default, `Line`, starts again on every line |
| `digits(Digits::Arabic)` | Thai digits become Arabic digits |
| `digits(Digits::Thai)` | Arabic digits become Thai digits. Digits inside English words or codes (`COVID-19`, `x265`, `1080p`), and a time followed by AM or PM (`10:30 PM`), are left alone |
| `space_before_am_pm` | **On by default.** A space between a time and AM or PM: `10:30PM` becomes `10:30 PM`, `9am` becomes `9 am`, `p.m.` works the same. Only a real clock time counts, so codes such as `x265pm` and numbers such as `1000pm` are left alone. Turn off with `space_before_am_pm(false)` |
| `trim_trailing_spaces` | Removes spaces, tabs and odd spaces before line breaks and at the end of the text. On in `Options::subtitle()`, off in other presets |
| `paiyan_spacing` | Spaces `ฯลฯ` and `ฯ` the Royal Institute way (`ขนม ฯลฯ มากมาย`, `กรุงเทพฯ เป็นเมือง`); `ฯพณฯ` is never touched. Off by default |

### How curly quotes are worked out

Within each line the first quote opens and the next one closes, back and forth. That works for Thai dialogue written without spaces: `เขาว่า"ไป"แล้วเดิน` becomes `เขาว่า“ไป”แล้วเดิน`. Counting starts again on every line, so a line that forgets to close its quote does not spill into the next one. A `'` between two English letters, as in `don't`, is an apostrophe and does not count as a quote. Neither does a `'` right after an English letter when no single quote is open, as in `students' books` or `James' car`.

A mark right after a number while no quote is open, as in `จอ 24"` or `5'10"`, is a foot or inch mark. It is not converted and does not count towards the pairing. A closing quote after a number, as in `"100"`, still closes.

Limits:

- By default each line is paired on its own, and a mark that nothing on its line could close is left as typed instead of being turned by guess. Dialogue that opens on one line and closes on the next needs `quote_scope(QuoteScope::Text)` to be turned
- A `'` at the start of an English word, as in `'90s` or `'cause`, cannot be told apart from an opening single quote, and is treated as one when another single quote follows on the line
- The space remover keeps a space when removing it would leave a single quote between two English letters, because it would then read as an apostrophe

### The novel preset, `Options::novel()`

Invisible characters removed, spaces made plain and single, mai yamok (ๆ) spaced the Royal Institute way, `…` for an ellipsis, curly quotes, and no spaces just inside quotes. Digits are left alone. Change any part of it:

```rust
use thai_tidy::{Options, Quotes};
let mine = Options::novel().quotes(Quotes::Straight);
```

### The subtitle preset, `Options::subtitle()`

For subtitles, one line at a time: encoding repaired, invisible characters removed, spaces made plain and single, mai yamok (ๆ) spaced. Ellipses, quotes and digits are off, left to the team's own style. Every preset has every option, they only start with different ones on, so `Options::subtitle().ellipsis(Ellipsis::Char)` works like any other setting. The crate reads no subtitle format: the program that opens the file passes each line's visible text (next section).

## Text with tags (ASS and SRT subtitles, Markdown, HTML, Word)

The crate knows nothing about tags of any kind. It sees only the text a person sees. The program that opens the file already knows its own tags: it hides them, cuts the text into pieces where the tags were, and passes those pieces to `normalize_pieces`. Exactly as many pieces come back, ready for the tags to go back between them. A word that a tag cuts in two is still seen as one word.

```rust
use thai_tidy::{normalize_pieces, Options};
// ASS line  {\i1}เด็กๆ{\b1}เเม่{\b0}ข้ี  with the tags hidden by the caller
let (pieces, fixes) = normalize_pieces(&["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"], Options::new());
assert_eq!(pieces, ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]);
// tags put back:  {\i1}เด็ก ๆ {\b1}แม่{\b0}ขี้
```

## Three warning levels

Every repair in a report has a level, from `fix.kind.level()`.

| Level | Meaning |
| --- | --- |
| `Level::Sure` | Repaired, and certain |
| `Level::Check` | Repaired, but worth a look: two different tone marks where the crate kept the last one, or a syllable cut by a tag that had to move into one piece |
| `Level::Unfixed` | Wrong, but could not be repaired safely, so the text is left as it is: a tone mark with no consonant in front of it, or a leading vowel typed twice (`โโ`) |

## What is deliberately not fixed

- A leading vowel (เ แ โ ใ ไ) typed after its consonant. Correct words such as "ชาวโลก" also have a consonant followed by โ, and telling them apart needs a dictionary. (A doubled leading vowel and a stray mark are reported as `Unfixed`, but not changed.)
- Misspelled words such as "อนุญาติ". The letters are in order; the word is simply spelled wrong.

## Other uses

```rust
use thai_tidy::{is_normalized, normalize_report, Options};

// See what was repaired, for example in a subtitle checker
let (fixed, fixes) = normalize_report("เเม่", Options::new());
for fix in &fixes {
    println!("at {} : {:?}", fix.char_index, fix.kind);
}

// Quick check: is the text already clean?
assert!(is_normalized("แม่น้ำ"));
```

To search text that may be typed with the wrong codes, `search_key` gives one form for comparing (`เเม่` and `แม่` meet) and `find_all` returns where a needle sits in the text as typed. `search_key_with` and `find_all_with` take a `SearchOptions` to choose what counts as the same.

For a checker with a "fix this" button on every point, `normalize_changes` gives each change with the text it proposes. The try-it page in [`demo/`](demo/) is built on it: open `demo/index.html` in a browser, paste a novel, and fix point by point or all at once. Everything runs on your computer.

## Turning options on and off

Options chain together:

```rust
use thai_tidy::{normalize_with, Ellipsis, Options, Quotes};

// start from the default and switch things on one by one
let mine = Options::new()
    .quotes(Quotes::Curly)
    .tight_quotes(true)
    .ellipsis(Ellipsis::Char);
let fixed = normalize_with("\" ไปกัน... \"", mine);
```

When nothing needs repairing, `normalize` and `normalize_with` hand the input back borrowed, without a copy, and the first quick scan reads the text in place without allocating. Three megabytes of clean Thai text take about 11 ms.

Each repair (`Fix`) comes in text order. `char_index` counts characters, which suits showing people; `byte_index` counts bytes, which suits slicing in code. `char_len` and `byte_len` say how long the repaired stretch is, ready for highlighting in a subtitle editor. With `normalize_pieces`, `piece` names the piece and `piece_byte_index` is the position inside it.

Try it from the command line:

```text
echo "เเม่นำ้" | cargo run --example fix
echo '"ไปๆ มาๆ..."' | cargo run --example fix -- --novel
```

## Features

- The crate is `no_std` and needs only `alloc`, so it runs where there is no standard library
- Turn on `serde` to save and load `Options` and `Fix` as JSON or in a settings file. Missing fields take their default values

```toml
thai-tidy = { version = "0.1", features = ["serde"] }
```

## Tests

The tests come in sets:

- Every order in which the vowels and tone marks of a syllable can be typed, generated by the computer, several thousand in all. Each must come back in the standard order (`tests/exhaustive.rs`)
- Correct Thai text must come back exactly as it went in (`tests/exhaustive.rs`)
- Lines shaped like hurried subtitle typing and OCR output (`tests/samples.rs`)
- Every problem found in the review of the pre-release 0.5.1, each proven to fail on the old code (`tests/eval.rs`)
- Randomised tests that build thousands of strange strings from the characters most likely to break things, and check with every preset that
  - repairing twice gives the same result as repairing once
  - the text comes back unchanged exactly when no real repair is reported (`Unfixed` warnings aside), and every reported position points to the right place
  - no `เเ`, invisible character, odd space or double space survives when its option is on
  - text cut into random pieces comes back as just as many pieces, which joined together equal the text repaired in one go
- Clean Thai texts broken on purpose, the way real text goes wrong (two sara e for sara ae, marks out of order, split sara am, doubled marks, invisible characters, old PDF codes), must come back exactly: an old poem in the public domain and everyday sentences, tens of thousands of breaks in all (`tests/corpus.rs`, texts in `tests/data/`)
- Every code example in both guides runs as a test
- On GitHub every push runs the tests, clippy, a build with the oldest supported Rust, a `no_std` build and the try-it page (`.github/workflows/ci.yml`)

```text
cargo test --all-features
PROPTEST_CASES=50000 cargo test --release --all-features --test random
cargo test --release --test speed -- --ignored --nocapture
```

Latest run (2026-12-18): 191 tests and 88 code examples (from both guides) pass, with the speed test skipped by default. The randomised tests pass at 20,000 cases each.

## Performance (0.5–5 MB)

Measured on a **5.0 MB non-repeating stratified real Thai corpus** (52.8% Thai Wikipedia `CC BY-SA 4.0`, 23.2% Thai Laws exempt under Copyright Act §7, 20.8% Thai Wikisource Public Domain literature, 3.3% Wikimedia Commons Thai `.srt` subtitles & CC0 dialogue), cleaned to a 0%-error baseline and injected with deterministic compound multi-faults (`เเ`, swapped marks, decomposed `ำ`, legacy PDF PUA codes, and ZWSP) — every level verified 100% exact round-trip back to the clean baseline (`cargo test --release --test speed -- --ignored --nocapture`, Windows x64, 2026-12-17).

### Size scaling (0.5 → 5.0 MB at 25% compound fault rate · `thai-tidy v0.3.2` · measured 2026-12-17)

| Size | Clean 0% (ms) | Dirty 25% (ms) | Report 25% (ms) | Fixes | KMP `find_all` (ms) | Hits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.5 MB | 2.7 | 9.7 | 11.2 | 3,542 | 17.6 | 595 |
| 1.0 MB | 5.5 | 20.0 | 22.5 | 7,378 | 35.0 | 1,388 |
| 2.0 MB | 11.2 | 40.9 | 45.5 | 15,212 | 70.3 | 1,865 |
| 3.0 MB | 18.1 | 63.4 | 71.4 | 22,950 | 111.8 | 2,553 |
| 4.0 MB | 22.4 | 79.7 | 90.3 | 30,296 | 138.2 | 4,353 |
| 5.0 MB | 28.5 | 97.0 | 109.7 | 36,923 | 169.5 | 5,822 |

```mermaid
xychart-beta
    title "thai-tidy linear scaling (0.5 to 5.0 MB real Thai text)"
    x-axis ["0.5 MB", "1.0 MB", "2.0 MB", "3.0 MB", "4.0 MB", "5.0 MB"]
    y-axis "Time (ms)" 0 --> 180
    line "Clean 0% (zero-copy)" [2.7, 5.5, 11.2, 18.1, 22.4, 28.5]
    line "Dirty 25% (normalize_with)" [9.7, 20.0, 40.9, 63.4, 79.7, 97.0]
    line "Report 25% (normalize_report)" [11.2, 22.5, 45.5, 71.4, 90.3, 109.7]
    line "KMP find_all (search)" [17.6, 35.0, 70.3, 111.8, 138.2, 169.5]
```

### Fault-rate scaling on 5.0 MB (0% → 100% · `thai-tidy v0.3.2` · measured 2026-12-17)

| Fault rate | `normalize_with` (ms) | `normalize_report` (ms) | Fixes | `normalize_pieces` (ms) | KMP `find_all` (ms) | Hits |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0% | 28.9 | 98.2 | 0 | 132.7 | 159.4 | 5,899 |
| 10% | 101.1 | 110.7 | 14,555 | 148.8 | 174.6 | 5,899 |
| 25% | 100.8 | 111.9 | 37,417 | 148.1 | 173.3 | 5,899 |
| 50% | 100.9 | 117.9 | 75,118 | 152.4 | 176.6 | 5,899 |
| 75% | 101.9 | 120.6 | 114,111 | 154.8 | 175.2 | 5,899 |
| 100% | 103.7 | 122.2 | 153,036 | 163.4 | 185.4 | 5,899 |

Run it yourself offline with the ~355 KB Public Domain / CC0 multi-genre corpus in `tests/data/`, or point `THAI_TIDY_CORPUS` at any clean 5 MB+ UTF-8 file:

```text
cargo test --release --test speed -- --ignored --nocapture
```

## How the code is laid out

One file per subject:

```text
thai-tidy/
├── src/
│   ├── lib.rs              # public API & crate docs
│   ├── options.rs          # Options & presets (new, novel, subtitle, encoding_only)
│   ├── style.rs            # writing-style enums
│   ├── report.rs           # Fix, FixKind & Level
│   ├── search/
│   │   ├── mod.rs          # SearchOptions & search_key / search_key_with
│   │   └── find.rs         # linear-time KMP find_all / find_all_with
│   ├── pieces.rs           # normalize_pieces & normalize_pieces_changes
│   ├── syllable.rs         # Thai syllable cluster & mark order
│   ├── old_pdf.rs          # legacy Windows/Mac PDF PUA codes
│   ├── changes/
│   │   ├── mod.rs          # Change & apply_to / apply_to_pieces
│   │   └── build.rs        # grouping fixes into non-overlapping changes
│   ├── glyphs/
│   │   ├── mod.rs          # character kinds & digit conversion
│   │   └── clock.rs        # Latin codes, ellipsis boundaries & clock times
│   └── engine/
│       ├── mod.rs          # main pass state & dispatch
│       ├── first_pass.rs   # invisible chars, PDF codes & optional orphan removal
│       ├── scan.rs         # zero-copy fast path for clean text
│       ├── spacing.rs      # spaces, trailing spaces, ๆ & ฯ spacing
│       ├── quotes.rs       # quotation marks, apostrophes, feet & inches
│       ├── symbols.rs      # ellipsis, digits & AM/PM spacing
│       └── thai.rs         # syllables, เเ → แ, orphan marks & repeated vowels
├── demo/                   # WebAssembly bridge & React/Vite/Tailwind playground (v2.0.1)
│   ├── src/lib.rs          # WASM bridge
│   ├── web/                # playground source (React 19 + Vite 6 + TS + Tailwind v4)
│   ├── build.mjs           # single-file bundler & parity checker (--check)
│   └── index.html          # offline single-file playground
├── bindings/npm/           # JavaScript/TypeScript WebAssembly package
├── examples/fix.rs         # CLI example
└── tests/                  # integration, corpus, exhaustive, property & speed tests
```

| File | What it holds |
| --- | --- |
| `src/lib.rs` | Crate documentation and the public functions `normalize` `normalize_with` `normalize_report` `is_normalized` |
| `src/options.rs` | `Options` and its presets |
| `src/style.rs` | The writing-style choices: mai yamok (ๆ), ellipsis, quotes, quote scope, digits |
| `src/report.rs` | The repair report `Fix` `FixKind` and the three warning levels `Level` |
| `src/changes/` | `normalize_changes` and `Change` (`mod.rs`), plus span grouping (`build.rs`) |
| `src/search/` | `SearchOptions` and `search_key` (`mod.rs`), plus linear-time KMP `find_all` (`find.rs`): searching by one form of the text |
| `src/pieces.rs` | `normalize_pieces` and `normalize_pieces_changes`, for text cut into pieces at its tags |
| `src/syllable.rs` | One Thai syllable and the standard order of its marks |
| `src/old_pdf.rs` | Codes left by old Thai PDF fonts, and which groups to convert |
| `src/glyphs/` | Character kinds (`mod.rs`) and neighbour rules for Latin codes, ellipses, and clock times (`clock.rs`) |
| `src/engine/mod.rs` | Reads the text one character at a time and hands each to the file for its kind |
| `src/engine/first_pass.rs` | First pass: invisible characters, old PDF codes, and optional orphan-mark removal |
| `src/engine/scan.rs` | A quick look at whether anything needs repairing, so clean text goes back without a copy |
| `src/engine/spacing.rs` | Spaces, trailing spaces, line breaks and the spacing around mai yamok (ๆ) and paiyan (ฯ) |
| `src/engine/quotes.rs` | Quotation marks: opening, closing, apostrophes, feet and inches |
| `src/engine/symbols.rs` | Ellipsis, digits and AM/PM spacing |
| `src/engine/thai.rs` | Thai syllables, `เเ` for `แ`, stray marks, doubled leading vowels |
| `demo/` | Offline try-it web playground (`demo/web/` React + Vite + TS + Tailwind compiled with WASM into `demo/index.html`) |
| `bindings/npm/` | JavaScript/TypeScript WebAssembly package (built with `node bindings/npm/build.mjs`) |

## Related work

- [PyThaiNLP](https://github.com/PyThaiNLP/pythainlp) (`pythainlp.util.normalize`) is the well-known Python Thai NLP library that inspired `thai-tidy`'s normalization rules and design. `thai-tidy` brings Thai encoding repair, writing-style normalization, tagged-piece support, and structured per-repair reporting to Rust (`no_std`) and WebAssembly
- [kham-core](https://crates.io/crates/kham-core) segments Thai words and has a cleaner that collapses repeated tone marks and joins sara am (ำ). thai-tidy adds the `เเ` repair, mark reordering, writing style and a report of every repair
- [@thai/text-cleaner](https://jsr.io/@thai/text-cleaner) a Thai text cleaner for JavaScript

## Contact

Questions, bug reports and ideas are welcome: open an issue on GitHub, or write to

- siravitphoapha9928@gmail.com
- siravitphoapha9928@hotmail.com

## License

MIT OR Apache-2.0
