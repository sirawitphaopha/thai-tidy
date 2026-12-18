# The thai-tidy guide

**English** | [ไทย](GUIDE.th.md)

Everything about `thai-tidy` 0.3.4: every function, every option, the repair report, and what each version brought.

Every code example in this guide runs as a test whenever `cargo test` runs, so if the code ever drifts away from the guide, the tests say so at once.

## Contents

1. Installing
2. Functions
3. Options
4. The repair report (Fix, FixKind and Level)
5. Text with tags (normalize_pieces)
6. Real-world recipes
7. Optional features
8. Limits
9. Version history

---

## 1. Installing

Add it to the `Cargo.toml` of your program:

```toml
[dependencies]
thai-tidy = "0.3"
```

or run `cargo add thai-tidy`. The crate is on [crates.io](https://crates.io/crates/thai-tidy), with the API reference on [docs.rs](https://docs.rs/thai-tidy). Add `features = ["serde"]` to save `Options` and the repair report as JSON.

---

## 2. Functions

There are twelve functions to call.

| Function | What it does | Returns |
| --- | --- | --- |
| `normalize(text)` | Repairs with the default settings | The repaired text |
| `normalize_with(text, options)` | Repairs with the settings you choose | The repaired text |
| `normalize_report(text, options)` | Repairs and lists every repair, in text order | The repaired text and the list of repairs |
| `normalize_changes(text, options)` | Repairs and splits what changed into separate changes with proposed text | The repaired text and the list of changes |
| `normalize_pieces(pieces, options)` | Repairs text the caller has cut into pieces at its tags (section 5) | Just as many pieces, and the list of repairs |
| `normalize_pieces_changes(pieces, options)` | Repairs tagged pieces and splits what changed into per-point changes (section 5) | Just as many pieces, and the list of changes |
| `is_normalized(text)` | Is the text already clean? (default settings) | true or false |
| `is_normalized_with(text, options)` | Is the text already clean? (your settings) | true or false |
| `search_key(text)` | Builds one canonical search form with the default search rules | The search key |
| `search_key_with(text, options)` | Builds a search key with custom `SearchOptions` | The search key |
| `find_all(haystack, needle)` | Finds every match of `needle` in `haystack` by their search keys | Byte ranges in `haystack` |
| `find_all_with(haystack, needle, options)` | Finds matches with custom `SearchOptions` | Byte ranges in `haystack` |

### normalize

Repairs every encoding mistake and spaces mai yamok (ๆ) the Royal Institute way.

```rust
use thai_tidy::normalize;

assert_eq!(normalize("เเม่"), "แม่");             // two sara e (เ) become sara ae (แ)
assert_eq!(normalize("เด็กๆชอบ"), "เด็ก ๆ ชอบ");   // mai yamok (ๆ) gets its spaces
assert_eq!(normalize("Hello น้ำ"), "Hello น้ำ");  // already correct: untouched
```

The result is a `Cow`. When there is nothing to repair you get the original text back, borrowed, with no copy at all.

```rust
use std::borrow::Cow;
use thai_tidy::normalize;

let text = "แม่น้ำ";
assert!(matches!(normalize(text), Cow::Borrowed(_)));   // no copy

let fixed = normalize("เเม่").into_owned();             // need a String? just convert
assert_eq!(fixed, "แม่");
```

### normalize_with

Repairs with the options you pass in. Section 3 lists them all.

```rust
use thai_tidy::{normalize_with, Options, Quotes};

let mine = Options::new().quotes(Quotes::Curly);
assert_eq!(normalize_with("\"ไปกัน\" เขาว่า", mine), "“ไปกัน” เขาว่า");

assert_eq!(
    normalize_with("\" ไปๆ มาๆ... \"  เขาว่า", Options::novel()),
    "“ไป ๆ มา ๆ…” เขาว่า"
);
```

### normalize_report

Repairs the text and also hands back the list of repairs: what kind each one was, and where it sits.

```rust
use thai_tidy::{normalize_report, FixKind, Options};

let (fixed, fixes) = normalize_report("AB เเม่", Options::new());
assert_eq!(fixed, "AB แม่");
assert_eq!(fixes.len(), 1);
assert_eq!(fixes[0].kind, FixKind::DoubleSaraE);
assert_eq!(fixes[0].char_index, 3);   // the 4th character (counting from 0)
assert_eq!(fixes[0].byte_index, 3);   // byte 3
```

### normalize_changes

Splits the repair into separate changes, each with the text it proposes, so a program can show every point with its own "fix this" button and a "fix all" button. Each `Change` holds where it sits in the input, the proposed `replacement`, the repairs that explain it (`fixes`) and a `level()`. Problems that are only reported come back as changes that propose no new text, with level `Unfixed`.

Making every change gives exactly the fixed text. Making only one is safe too; check the result again afterwards, because one change can affect another (removing a stray mark can stop an old PDF code from touching Thai text).

```rust
use thai_tidy::{normalize_changes, FixKind, Level, Options};

let text = "เเม่กับลูกๆ \u{0E48}";
let (fixed, changes) = normalize_changes(text, Options::new());
assert_eq!(fixed, "แม่กับลูก ๆ \u{0E48}");
assert_eq!(changes.len(), 3);
assert_eq!(changes[0].replacement, "แ");              // เเ -> แ
assert_eq!(changes[0].fixes[0].kind, FixKind::DoubleSaraE);
assert_eq!(changes[2].level(), Level::Unfixed);        // a stray mai ek, only reported

// One button: make just the first change
assert_eq!(changes[0].apply_to(text), "แม่กับลูกๆ \u{0E48}");
```

The [try-it page](demo/) is built on this function.

### search_key and find_all

For searching, not for showing. `search_key` turns a text into one form so that two texts that look the same on screen compare equal, even when their characters differ underneath: `เเ` typed for `แ`, marks in the wrong order, invisible characters, odd or repeated spaces, mai yamok (ๆ) with or without spaces, Thai or Arabic digits, curly or straight quotes, `…`, `...` or `. . .`, upper or lower case. Words that really differ keep different keys.

`find_all` searches a text by these keys and returns where each match sits in the text as typed, as byte ranges, so the range is ready for highlighting.

```rust
use thai_tidy::{find_all, search_key};

assert_eq!(search_key("เเม่"), search_key("แม่"));
assert_eq!(search_key("ตอนที่ ๑๒"), search_key("ตอนที่ 12"));
assert_ne!(search_key("ไม่"), search_key("ไม้"));       // a different word stays different

let title = "ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
let found: Vec<&str> = find_all(title, "แม่").into_iter().map(|r| &title[r]).collect();
assert_eq!(found, ["เเม่", "แม่"]);                     // the misspelled one is found too
```

Good for a search box over file names or titles, finding repeated words in subtitles, or matching names typed by different people. The try-it page uses `find_all` for its search box.

**What counts as the same is yours to choose.** `search_key_with` and `find_all_with` take a `SearchOptions`. Its field `repairs` is an ordinary `Options` (the repairs made first), and four switches fold characters one at a time afterwards: `same_quotes`, `same_digits`, `ignore_case` and `ignore_yamok_spaces`. `SearchOptions::new()` has everything on, and is what `search_key` and `find_all` use.

```rust
use thai_tidy::{find_all_with, search_key_with, SearchOptions};

// keep Thai and Arabic digits apart
let apart = SearchOptions::new().same_digits(false);
assert_ne!(search_key_with("ตอนที่ ๑๒", apart), search_key_with("ตอนที่ 12", apart));

// match case exactly
let exact = SearchOptions::new().ignore_case(false);
let text = "Shin GODZILLA, shin godzilla";
let found: Vec<&str> = find_all_with(text, "shin", exact).into_iter().map(|r| &text[r]).collect();
assert_eq!(found, ["shin"]);

// do not read `. . .` as an ellipsis
let o = SearchOptions::new();
let literal = o.repairs(o.repairs.spaced_dots(false));
assert!(find_all_with("ไปนอน. . .", "ไปนอน...", literal).is_empty());
```

A repair that looks at neighbours can give one character different keys in different places. The default keeps one on purpose: `. . .` reads as an ellipsis, so `...` finds it, while a needle of only part of the run (`. .`) does not.

### is_normalized and is_normalized_with

A quick check of whether the text is already clean, without copying it. Handy for showing a warning sign in a program.

```rust
use thai_tidy::{is_normalized, is_normalized_with, Options};

assert!(is_normalized("แม่น้ำ"));
assert!(!is_normalized("เเม่"));
assert!(!is_normalized("เด็กๆ"));   // the default wants mai yamok (ๆ) spaced

assert!(is_normalized_with("เด็กๆ", Options::encoding_only()));
```

---

## 3. Options

### Presets

| Option | `encoding_only()` | `new()` (default) | `novel()` | `subtitle()` |
| --- | --- | --- | --- | --- |
| Thai encoding repairs | always on | always on | always on | always on |
| `fix_pdf_codes` old PDF codes | on | on | on | on |
| `remove_invisible` invisible characters | off | off | on | on |
| `drop_orphan_marks` marks with no consonant removed | off | off | off | off |
| `unify_spaces` odd spaces made plain | off | off | on | on |
| `collapse_spaces` repeated spaces made one | off | off | on | on |
| `yamok` mai yamok (ๆ) | `Keep` | `Spaced` | `Spaced` | `Spaced` |
| `ellipsis` ellipsis | `Keep` | `Keep` | `Char` … | `Keep` |
| `spaced_dots` `. . .` read as an ellipsis | off | off | off | off |
| `quotes` quotation marks | `Keep` | `Keep` | `Curly` | `Keep` |
| `tight_quotes` spaces inside quotes removed | off | off | on | off |
| `quote_scope` how far quotes pair | `Line` | `Line` | `Line` | `Line` |
| `digits` digits | `Keep` | `Keep` | `Keep` | `Keep` |
| `space_before_am_pm` space between a time and AM or PM | off | on | on | on |
| `trim_trailing_spaces` trailing spaces at line ends removed | off | off | off | on |
| `paiyan_spacing` spacing around `ฯ` and `ฯลฯ` | off | off | off | off |

`Options::default()` is the same as `Options::new()`.

Every preset is the same `Options` with every option in it; the presets differ only in which options start on. Any option can be turned on or off on top of any preset, for example `Options::subtitle().ellipsis(Ellipsis::Char)`.

### Switching options one by one

Start from any preset and chain the options you want:

```rust
use thai_tidy::{normalize_with, Digits, Ellipsis, Options, Quotes, Yamok};

let mine = Options::novel()
    .yamok(Yamok::Keep)          // leave mai yamok (ๆ) alone
    .digits(Digits::Thai)        // Arabic digits become Thai
    .ellipsis(Ellipsis::Dots);   // … becomes ...

assert_eq!(normalize_with("ตอนที่ 12 เด็กๆ…", mine), "ตอนที่ ๑๒ เด็กๆ...");
```

### Every option

**`fix_pdf_codes(bool)`** turns the codes left by old Thai PDF fonts back into Thai letters: Windows fonts used U+F700 to U+F71A, Mac fonts U+F884 to U+F89E, the same 27 glyphs in each set. Codes right next to each other form one group, and a group is converted only when it touches real Thai text with nothing between, not even a space (a tone mark after a space would belong to no consonant; ๆ ฯ ฿ do not count, no mark sits on them), or when it holds a tail-less ฐ or ญ together with another code, because icon fonts use the same range.

```rust
use thai_tidy::normalize;

// "ป่าไม้ที่สูง" copied out of a PDF with an old font
let copied = "ป\u{F705}าไม\u{F70B}ที\u{F713}สูง";
assert_eq!(normalize(copied), "ป่าไม้ที่สูง");

// the same codes in English text (likely icons) are left alone, even in pairs
assert_eq!(normalize("icon \u{F70A} here"), "icon \u{F70A} here");
assert_eq!(normalize("icon \u{F70A}\u{F70B} here"), "icon \u{F70A}\u{F70B} here");

// ฐุ written entirely in old codes converts, because the group holds a consonant
assert_eq!(normalize("\u{F700}\u{F718}"), "ฐุ");

// the same word from a Mac font
assert_eq!(normalize("ป\u{F88C}าไม\u{F88E}ที\u{F88A}สูง"), "ป่าไม้ที่สูง");
```

**`remove_invisible(bool)`** removes characters you cannot see: zero width space, zero width joiner, zero width non-joiner, word joiner, byte order mark and soft hyphen. A zero width joiner between two emoji stays, because it is part of the emoji, as in the family 👨‍👩‍👧.

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::new().remove_invisible(true);
assert_eq!(normalize_with("แม่\u{200B}น้ำ\u{00AD}ใจ", o), "แม่น้ำใจ");

let family = "ครอบครัว 👨\u{200D}👩\u{200D}👧";
assert_eq!(normalize_with(family, o), family);   // the emoji stays whole
```

**`drop_orphan_marks(bool)`** removes vowels and tone marks that have no consonant in front of them: at the start of a line, after a space, after a digit or after a leading vowel. Screens usually draw nothing for such a mark, so it goes unnoticed while you edit, then turns up as a stray mark or a dotted circle when the text is printed or opened in another program. Each removal is reported as `OrphanMarkRemoved`, level `Check`, because the mark may have belonged to a letter that was lost and is worth a look. Marks that belong to a consonant are never removed, even when they are out of order or doubled. Off in every preset; when off, such marks stay and are reported as `OrphanMark`, level `Unfixed`.

```rust
use thai_tidy::{normalize_report, FixKind, Level, Options};

let o = Options::new().drop_orphan_marks(true);
let (fixed, fixes) = normalize_report("\u{0E48}สวัสดี", o);   // a stray mai ek (่) typed first
assert_eq!(fixed, "สวัสดี");
assert_eq!(fixes[0].kind, FixKind::OrphanMarkRemoved);
assert_eq!(fixes[0].kind.level(), Level::Check);
```

**`unify_spaces(bool)`** turns characters that only look like a space (a no-break space or an ideographic space, for instance) into a plain space.

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::new().unify_spaces(true);
assert_eq!(normalize_with("แม่\u{00A0}น้ำ", o), "แม่ น้ำ");
```

**`collapse_spaces(bool)`** turns two or more spaces in a row into one. Line breaks and tabs are left alone.

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::new().collapse_spaces(true);
assert_eq!(normalize_with("ไป    กัน\n\nนะ", o), "ไป กัน\n\nนะ");
```

**`yamok(Yamok)`** the spacing around mai yamok (ๆ).

- `Yamok::Spaced` the Royal Institute way, a space before and after. No space is added after ๆ when closing punctuation follows, nor before it when it comes right after an opening bracket or quote (curly or straight). A no-break space already in front of ๆ counts as its space and is kept
- `Yamok::Keep` leaves it alone

Spaced is the only style there is; there is no joined style.

```rust
use thai_tidy::{normalize_with, Options, Yamok};

let spaced = Options::encoding_only().yamok(Yamok::Spaced);
assert_eq!(normalize_with("เด็กๆชอบ", spaced), "เด็ก ๆ ชอบ");
assert_eq!(normalize_with("ช้าๆ!", spaced), "ช้า ๆ!");     // no space before !
assert_eq!(normalize_with("(ๆ)", spaced), "(ๆ)");         // none after an opening bracket
assert_eq!(normalize_with("\"ๆ\"", spaced), "\"ๆ\"");     // none after a straight opening quote
assert_eq!(normalize_with("เด็ก\u{00A0}ๆ ชอบ", spaced), "เด็ก\u{00A0}ๆ ชอบ"); // a no-break space counts
```

Mai yamok (ๆ) gets a space before an opening quote but not before a closing one. Quotes are always paired for this, whether or not a quote option is on.

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::novel();
assert_eq!(normalize_with("ไปๆ\"เขาว่า\"", o), "ไป ๆ “เขาว่า”");
assert_eq!(normalize_with("\"ไปๆ\" เขาว่า", o), "“ไป ๆ” เขาว่า");
```

**`ellipsis(Ellipsis)`** how to write an ellipsis.

- `Ellipsis::Char` three or more full stops become a single …, while a deliberate …… stays
- `Ellipsis::Dots` … becomes three full stops
- `Ellipsis::Keep` leaves it alone

```rust
use thai_tidy::{normalize_with, Ellipsis, Options};

let to_char = Options::new().ellipsis(Ellipsis::Char);
assert_eq!(normalize_with("เดี๋ยวก่อน.....", to_char), "เดี๋ยวก่อน…");
assert_eq!(normalize_with("จบ..", to_char), "จบ..");         // two dots are not an ellipsis

let to_dots = Options::new().ellipsis(Ellipsis::Dots);
assert_eq!(normalize_with("เดี๋ยวก่อน…", to_dots), "เดี๋ยวก่อน...");
```

**`spaced_dots(bool)`** reads full stops with spaces between them (`. . .`, at least three) as an ellipsis, as scanned books and typewriter habits leave them, and writes it in the chosen ellipsis style: `…` with `Ellipsis::Char`, otherwise `...`. Only full stops and spaces may stand in the run, so a numbered list `1. 2. 3.` and initials `A. B. C.` are left alone. With `collapse_spaces` the gaps may hold several spaces, with `unify_spaces` look-alike spaces. Off in every preset.

```rust
use thai_tidy::{normalize_with, Ellipsis, Options};

let o = Options::new().spaced_dots(true);
assert_eq!(normalize_with("รอก่อน. . . แล้วค่อยไป", o), "รอก่อน... แล้วค่อยไป");
assert_eq!(normalize_with("รอก่อน. . .", o.ellipsis(Ellipsis::Char)), "รอก่อน…");
assert_eq!(normalize_with("ข้อ 1. 2. 3.", o), "ข้อ 1. 2. 3.");   // a list, left alone
```

**`quotes(Quotes)`** how to write quotation marks.

- `Quotes::Curly` curly quotes. Within each line the first mark opens and the next one closes, back and forth, and marks facing the wrong way are turned around
- `Quotes::Straight` straight quotes everywhere
- `Quotes::Keep` leaves them alone

```rust
use thai_tidy::{normalize_with, Options, Quotes};

let curly = Options::new().quotes(Quotes::Curly);
assert_eq!(normalize_with("เขาว่า\"ไป\"แล้วเดิน", curly), "เขาว่า“ไป”แล้วเดิน");
assert_eq!(normalize_with("“ไปกัน“ เขาว่า", curly), "“ไปกัน” เขาว่า");   // turned around
assert_eq!(normalize_with("students' books", curly), "students’ books"); // an apostrophe

let straight = Options::new().quotes(Quotes::Straight);
assert_eq!(normalize_with("“ไป” ‘มา’", straight), "\"ไป\" 'มา'");
```

A mark right after a number, while no quote is open, is a foot or inch mark rather than a quotation mark. It is not converted and does not count towards the pairing. A closing quote after a number still closes.

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::novel();
assert_eq!(normalize_with("จอ 24\" ราคา \"ถูก\"", o), "จอ 24\" ราคา “ถูก”");
assert_eq!(normalize_with("สูง 5'10\"", o), "สูง 5'10\"");
assert_eq!(normalize_with("ราคา \"100\" บาท", o), "ราคา “100” บาท");
```

**`quote_scope(QuoteScope)`** how far a pair of quotes may reach.

- `QuoteScope::Line` start again on every line (the default), so a line that forgets to close its quote does not spill into the next
- `QuoteScope::Text` count across the whole text passed in. Use it for one piece of dialogue that may run over several lines, such as one subtitle event

```rust
use thai_tidy::{normalize_with, Options, QuoteScope};

let event = "\"ไปกัน\nเร็วเข้า\"";
assert_eq!(normalize_with(event, Options::novel()), event);     // no partner on either line: left as typed
let o = Options::novel().quote_scope(QuoteScope::Text);
assert_eq!(normalize_with(event, o), "“ไปกัน\nเร็วเข้า”");
```

**`tight_quotes(bool)`** removes the spaces just inside quotes. Spaces outside stay.

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::encoding_only().tight_quotes(true);
assert_eq!(normalize_with("“ ไปกัน ” เขาว่า", o), "“ไปกัน” เขาว่า");
```

**`digits(Digits)`** which digits to use.

- `Digits::Arabic` Thai digits become Arabic
- `Digits::Thai` Arabic digits become Thai
- `Digits::Keep` leaves them alone

Digits that belong to an English word or a code, such as `x265`, `1080p`, `COVID-19` or `H.264`, are never converted, nor is a time followed by AM or PM (`10:30 PM`, `10:30PM`).

```rust
use thai_tidy::{normalize_with, Digits, Options};

assert_eq!(normalize_with("พ.ศ. ๒๕๖๙", Options::new().digits(Digits::Arabic)), "พ.ศ. 2569");
assert_eq!(normalize_with("ตอนที่ 12", Options::new().digits(Digits::Thai)), "ตอนที่ ๑๒");
assert_eq!(normalize_with("COVID-19 ตอน 3", Options::new().digits(Digits::Thai)), "COVID-19 ตอน ๓");
assert_eq!(normalize_with("นัด 10:30 PM", Options::new().digits(Digits::Thai)), "นัด 10:30 PM");
```

**`space_before_am_pm(bool)`** puts a space between a time and AM or PM, as English style guides write it. The letters stay as typed; `am` `pm` `a.m.` `p.m.` work in lower or upper case (not mixed, as `Am` is more likely a word). Only a real clock time counts: an hour from 0 to 23, then optional minutes and seconds from 00 to 59 after `:` or `.`. Codes such as `x265pm` and numbers such as `1000pm` or `100pm` are left alone. On in every preset except `encoding_only()`, reported as `AmPmSpace`.

```rust
use thai_tidy::{normalize, normalize_with, Options};

assert_eq!(normalize("นัด 10:30PM"), "นัด 10:30 PM");
assert_eq!(normalize("ตื่น 9a.m."), "ตื่น 9 a.m.");
assert_eq!(normalize("x265pm"), "x265pm");
assert_eq!(normalize_with("10:30PM", Options::new().space_before_am_pm(false)), "10:30PM");
```

**`trim_trailing_spaces(bool)`** removes spaces, tabs and look-alike spaces right before a line break (`\n`, `\r\n`) or at the very end of the text, reported as `TrailingSpace`. On in `subtitle()`, off in the other presets. With `normalize_pieces`, spaces at the end of a piece followed by another piece on the same line are kept.

```rust
use thai_tidy::{normalize_with, Options};

assert_eq!(normalize_with("ไปกัน  \nเร็วเข้า\t", Options::subtitle()), "ไปกัน\nเร็วเข้า");
assert_eq!(normalize_with("เด็กๆ \n", Options::subtitle()), "เด็ก ๆ\n");
```

**`paiyan_spacing(bool)`** spaces paiyanyai (`ฯลฯ`) and paiyannoi (`ฯ`) the Royal Institute way, reported as `PaiyanSpacing`. `ฯลฯ` gets a space before and after (except at line/phrase edges), standalone `ฯ` attaches to the preceding word with a space after when followed by a word, and `ฯพณฯ` is never touched. Off in every preset.

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::new().paiyan_spacing(true);
assert_eq!(normalize_with("ขนมฯลฯมากมาย", o), "ขนม ฯลฯ มากมาย");
assert_eq!(normalize_with("กรุงเทพ ฯ เป็นเมือง", o), "กรุงเทพฯ เป็นเมือง");
assert_eq!(normalize_with("ฯพณฯ นายกรัฐมนตรี", o), "ฯพณฯ นายกรัฐมนตรี");
```

---

## 4. The repair report (Fix, FixKind and Level)

`normalize_report` returns a list of `Fix`, in the order the repairs appear in the text. Each one has seven fields.

| Field | Meaning |
| --- | --- |
| `kind` | What kind of repair (see the table below) |
| `char_index` | Where it is in the original text, counted in characters. Good for showing people |
| `byte_index` | Where it is in the original text, counted in bytes. Good for slicing in code |
| `char_len` | How many characters the repaired stretch covers: the whole syllable for a mark repair, both `เ` of `เเ`, the whole run of dots for an ellipsis, mai yamok (ๆ) itself for its spacing |
| `byte_len` | The same length in bytes, so `text[byte_index..byte_index + byte_len]` is the part to highlight |
| `piece` | With `normalize_pieces`, which piece the repair is in (from 0). Always 0 otherwise |
| `piece_byte_index` | The position in bytes inside that piece. Otherwise the same as `byte_index` |

### Three warning levels (Level)

Every kind of repair has a level that says whether a person should look at it. Ask with `kind.level()`.

| Level | Meaning | Is the text changed? |
| --- | --- | --- |
| `Sure` | Repaired, and certain. Nothing to check | Yes |
| `Check` | Repaired, but worth a look: the crate guessed which mark was meant, or a tag between pieces moved | Yes |
| `Unfixed` | Wrong, but could not be repaired safely, so it was left and reported | No |

### Kinds of repair (FixKind)

| FixKind | Level | Meaning | Example |
| --- | --- | --- | --- |
| `DoubleSaraE` | Sure | Two sara e (เ) become sara ae (แ) | `เเม่` to `แม่` |
| `Reordered` | Sure | Vowels and tone marks put back in order | `น` `ำ` `้` to `น้ำ` |
| `DuplicateMark` | Sure | The same mark typed twice, removed | `ก่่` to `ก่` |
| `ConflictingMarks` | Check | Different marks competing for one place; the last one is kept (a guess) | `ก่้` to `ก้` |
| `SaraAmComposed` | Sure | Nikhahit (ํ) and sara aa (า) joined into sara am (ำ) | `น` `้` `ํ` `า` to `น้ำ` |
| `PdfCode` | Sure | An old PDF code converted | `ก` `U+F70A` to `ก่` |
| `InvisibleRemoved` | Sure | An invisible character removed | a zero width space disappears |
| `Space` | Sure | An odd space made plain, or repeated spaces collapsed | a no-break space becomes a space |
| `TrailingSpace` | Sure | Spaces, tabs or look-alike spaces at a line end or end of text removed | `ไป  \n` to `ไป\n` |
| `YamokSpacing` | Sure | Spacing around mai yamok (ๆ) changed | `เด็กๆชอบ` to `เด็ก ๆ ชอบ` |
| `PaiyanSpacing` | Sure | Spacing around `ฯ` or `ฯลฯ` changed | `ขนมฯลฯมากมาย` to `ขนม ฯลฯ มากมาย` |
| `Ellipsis` | Sure | An ellipsis rewritten | `...` to `…` |
| `Quote` | Sure | A quotation mark changed | `"` to `“` |
| `QuoteSpacing` | Sure | A space inside quotes removed | `“ ไป ”` to `“ไป”` |
| `Digit` | Sure | A digit converted | `๑` to `1` |
| `AmPmSpace` | Sure | A space put between a time and AM or PM | `10:30PM` to `10:30 PM` |
| `TagMoved` | Check | A syllable cut by a tag had to be repaired, so it moved whole into its consonant's piece, or an ellipsis ran across a tag and now stands in the first piece (section 5) | |
| `OrphanMarkRemoved` | Check | Only with `drop_orphan_marks`: a vowel or tone mark with no consonant in front was removed. It may have belonged to a lost letter | `่สวัสดี` to `สวัสดี` |
| `OrphanMark` | Unfixed | A vowel or tone mark with no consonant in front | a tone mark at the start of a line, after a space, after a leading vowel |
| `RepeatedLeadingVowel` | Unfixed | A leading vowel typed twice | `โโ` `ใใ` `ไไ` `แแ` |
| `ImpossibleMarks` | Unfixed | Marks on one consonant that cannot appear together in Thai (upper + lower vowel, sara am + upper/lower vowel, or mai tai khu + tone mark) | `กิู` `กิำ` `ก็่` |

```rust
use thai_tidy::{normalize_report, FixKind, Level, Options};

let (fixed, fixes) = normalize_report("ก\u{0E48}\u{0E49} \u{0E49}ว", Options::encoding_only());
assert_eq!(fixed, "ก\u{0E49} \u{0E49}ว");   // kept mai tho (้) as a guess; the stray one after a space stays
assert_eq!(fixes[0].kind, FixKind::ConflictingMarks);
assert_eq!(fixes[0].kind.level(), Level::Check);
assert_eq!(fixes[1].kind, FixKind::OrphanMark);
assert_eq!(fixes[1].kind.level(), Level::Unfixed);
```

```rust
use thai_tidy::{normalize_report, FixKind, Options};

let (fixed, fixes) = normalize_report("\" เเม่ๆ... “", Options::novel());
assert_eq!(fixed, "“แม่ ๆ…”");

let kinds: Vec<FixKind> = fixes.iter().map(|f| f.kind).collect();
assert!(kinds.contains(&FixKind::Quote));
assert!(kinds.contains(&FixKind::QuoteSpacing));
assert!(kinds.contains(&FixKind::DoubleSaraE));
assert!(kinds.contains(&FixKind::YamokSpacing));
assert!(kinds.contains(&FixKind::Ellipsis));
```

Positions always point into the original text, even when invisible characters before them were removed.

```rust
use thai_tidy::{normalize_report, FixKind, Options};

let text = "a\u{200B}เเ";
let (_, fixes) = normalize_report(text, Options::encoding_only().remove_invisible(true));
let f = fixes.iter().find(|f| f.kind == FixKind::DoubleSaraE).unwrap();
assert_eq!(f.char_index, 2);
assert!(text[f.byte_index..].starts_with("เเ"));
```

---

## 5. Text with tags (normalize_pieces)

The crate knows nothing about tags of any kind; it sees only the text a person sees. The program that opens the file (a subtitle editor, a Markdown, HTML or Word reader) already knows its own tags. It hides them, cuts the text into pieces where the tags were, passes the pieces in, and puts the tags back between the pieces it gets back.

- Exactly as many pieces always come back. A piece may come back empty
- The pieces are repaired as one sentence, so a word cut by a tag is still seen as one word
- Text that needs no repair stays in its own piece
- A syllable cut by a tag that has to be repaired moves whole into the piece of its consonant, with a `TagMoved` repair at level `Check` asking for the tag to be looked at
- An ellipsis written across a tag (`. {\i1}. .` read as `…`, or `.{\i1}..`) lands in the piece of its first dot, with the same `TagMoved` repair
- Joined back together, the pieces always equal the text repaired in one go (the randomised tests make sure of it)

```rust
use thai_tidy::{normalize_pieces, FixKind, Options};

// ASS line  {\i1}เด็กๆ{\b1}เเม่{\b0}ข้ี   ({\i1} starts italics, {\b1} starts bold, {\b0} ends bold)
// the caller hides the tags, leaving three pieces
let (pieces, _) = normalize_pieces(&["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"], Options::new());
assert_eq!(pieces, ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]);
// tags put back:  {\i1}เด็ก ๆ {\b1}แม่{\b0}ขี้

// ข {\b1} mai tho (้) {\b0} sara i (ี) : a tag cuts a syllable typed out of order
let (pieces, fixes) = normalize_pieces(&["ข", "\u{0E49}", "\u{0E35}"], Options::new());
assert_eq!(pieces, ["ข\u{0E35}\u{0E49}", "", ""]);
assert!(fixes.iter().any(|f| f.kind == FixKind::TagMoved));
```

To offer a per-point "fix this" button on tagged lines, use `normalize_pieces_changes` and `Change::apply_to_pieces`:

```rust
use thai_tidy::{normalize_pieces_changes, Options};

let pieces = ["เด็กๆ", "เเม่"];
let (fixed, changes) = normalize_pieces_changes(&pieces, Options::new());
assert_eq!(fixed, ["เด็ก ๆ ", "แม่"]);
assert_eq!(changes[1].piece, 1);
assert_eq!(changes[1].apply_to_pieces(&pieces), ["เด็กๆ", "แม่"]);
```

---

## 6. Real-world recipes

### Checking subtitles line by line

```rust
use thai_tidy::{normalize_report, Options};

let subtitle = "ฉันจะไปเเล้วนะ\nเดี๋ยวก่อน...\nไปๆ มาๆ";
let opts = Options::novel();

let mut notes = Vec::new();
for (line_no, line) in subtitle.lines().enumerate() {
    let (fixed, fixes) = normalize_report(line, opts);
    if !fixes.is_empty() {
        notes.push(format!("line {}: {} repairs: {}", line_no + 1, fixes.len(), fixed));
    }
}
assert_eq!(notes.len(), 3);
assert_eq!(notes[0], "line 1: 1 repairs: ฉันจะไปแล้วนะ");
```

### One house style for the whole program

```rust
use thai_tidy::{normalize_with, Options, Quotes};

const MY_STYLE: Options = Options::novel().quotes(Quotes::Straight);

assert_eq!(normalize_with("“เด็กๆ วิ่ง...”", MY_STYLE), "\"เด็ก ๆ วิ่ง…\"");
```

### Only rewrite the file when something changed

```rust
use std::borrow::Cow;
use thai_tidy::{normalize_with, Options};

let text = "แม่น้ำ";
match normalize_with(text, Options::novel()) {
    Cow::Borrowed(_) => { /* already clean: no need to write the file */ }
    Cow::Owned(fixed) => { let _ = fixed; /* write the file */ }
}
```

### Word files (.docx)

Word keeps a paragraph as a row of runs (`<w:r>` in `word/document.xml`), each with its own formatting. A new run starts wherever the formatting changes, and often where nothing visible changes at all: after spell-checking, tracked changes or pasting. So a tone mark can sit in a different run from its consonant, and repairing each run alone would miss it, or break the syllable.

Pass the runs of one paragraph as pieces instead:

1. Read the text of each `<w:t>` in the paragraph, in order. Each one is a piece. Leave field codes (`<w:instrText>`) out
2. Start a new paragraph-sentence at a line break (`<w:br/>`) or a tab, the way a reader sees it
3. Call `normalize_pieces` with the pieces and the options you use
4. Write each returned piece back into its own `<w:t>`, and keep every run's formatting as it was. A piece may come back empty
5. Show every `TagMoved` repair: a syllable moved across a formatting edge, so check that the bold or colour still covers the right letters

```rust
use thai_tidy::{normalize_pieces, FixKind, Options};

// One paragraph in three runs: "น" plain, sara am and mai tho typed first in bold, "ตาไหล" plain
let runs = ["น", "\u{0E33}\u{0E49}", "ตาไหล"];
let (fixed, fixes) = normalize_pieces(&runs, Options::new());
assert_eq!(fixed, ["น\u{0E49}\u{0E33}", "", "ตาไหล"]);      // the syllable moved into the run of its consonant
assert!(fixes.iter().any(|f| f.kind == FixKind::TagMoved));  // so the bold edge should be checked
```

The crate opens no files itself; any library that reads and writes `.docx` (or a zip library with an XML reader) does the reading and writing.

---

## 7. Optional features

### serde

Turn on the `serde` feature to save and load `Options` and `Fix` as JSON or in a settings file.

```toml
thai-tidy = { version = "0.1", features = ["serde"] }
```

You may give only some fields; the rest take the values of `Options::new()`.

```text
{"yamok": "Keep", "quotes": "Curly", "quote_scope": "Text"}
```

### no_std

The crate is `no_std`. It needs only `alloc` and depends on no other crate (except serde, when you turn it on).

---

## 8. Limits

- The crate knows no tags of any file type. The caller hides its tags and passes only text (section 5)
- A leading vowel (เ แ โ ใ ไ) typed after its consonant is not repaired, because telling it apart from correct words such as "ชาวโลก" needs a dictionary
- A doubled leading vowel (`โโ` `ใใ` `ไไ` `แแ`) and a mark with no consonant in front are not repaired, only reported as `Unfixed`
- Misspelled words such as "อนุญาติ" are not repaired
- By default quotes pair within each line. A mark that nothing on its line could close is left as typed, because which way it faces would be a guess. Dialogue that opens on one line and closes on another needs `QuoteScope::Text` to be turned
- A `'` at the start of an English word, as in `'90s` or `'cause`, is counted as an opening single quote when another single quote follows on the line
- The space remover keeps a space inside quotes when removing it would leave a single quote between two English letters
- A PDF code that is a lone tone mark with no Thai text beside it is not converted, because it cannot be told apart from an icon

```rust
use thai_tidy::{normalize_with, Options};

// the 'cause and '90s limit: alone on the line it is left as typed,
// with another single quote after it, it is counted as an opening quote
let o = Options::novel();
assert_eq!(normalize_with("the '90s songs", o), "the '90s songs");
let once = normalize_with("the '90s and 'cause", o).into_owned();
assert_eq!(once, "the ‘90s and ’cause");
assert_eq!(normalize_with(&once, o), once);
```

---

## 9. Version history

### 0.3.4 (2026-12-18)

Added

- `FixKind::MixedLeadingVowels` (`Level::Unfixed`): flags two different Thai leading vowels next to each other (`เแ`, `ไแ`, `โแ`, `แเ`) without guessing a replacement
- Three new `SearchOptions` flags (in both Rust and `bindings/npm`): `ignore_paiyan_spaces` and `ignore_am_pm_spaces` (on by default), plus `ignore_tonemarks` (off by default, with a toggle in the web playground search bar)
- Always-on encoding repair for `ฤา` -> `ฤๅ` and `ฦา` -> `ฦๅ` (`FixKind::SaraAaForLakkhangyao`, `Level::Sure`), also unified automatically in `search_key` and `find_all`

Fixed

- Lower vowels (`ุ`, `ู`) paired with phinthu (`ฺ`) on the same consonant are now treated as `FixKind::ImpossibleMarks` (`Level::Unfixed`) and left untouched rather than reordered

### 0.3.3 (2026-12-17)

Added

- `Options::allow_placeholder_base` (off by default): treats grammatical placeholder characters (`-`, en-dash `–`, dotted circle `◌`, and `&nbsp;`) right before a Thai mark as a valid base instead of flagging `FixKind::OrphanMark`
- `Options::collapse_repeated_leading_vowels` and `FixKind::RepeatedLeadingVowelCollapsed` (`Level::Check`): collapses repeated identical leading vowels (`แแ` -> `แ`, `โโ` -> `โ`, `ไไ` -> `ไ`, `ใใ` -> `ใ`, including `เเแ` / `แเเ` / `เเเเ` -> `แ`) down to one; on in `new()`, `novel()`, and `subtitle()`, off in `encoding_only()`
- Full Rust parity in `bindings/npm` (`SearchOptions`, `searchKeyWith`, `findAllWith`, `applyChange`, `applyChangeToPieces`, and `bindings/npm/build.mjs --check`)
- Multi-genre Public Domain / CC0 corpus (~355 KB) in `tests/data/`, a live `355 KB` stress-test button in `demo/web`, and 0.5–5.0 MB / 0%–100% fault-rate scaling benchmarks in `tests/speed.rs`

Improved

- Upgraded `find_all_with` (`src/search/find.rs`) to linear-time KMP (`O(N + M)`) for fast search on large repetitive documents

### 0.3.2 (2026-12-16)

Fixed

- Clock times with dotted AM/PM right before an ellipsis (`10:30a.m...`, `10:30p.m...`, `10:30a.m. . .`) now convert the ellipsis on the first pass and stay identical on repeated runs
- A spaced-dot ellipsis (`. . .`) before a clock time is treated as a word boundary when `spaced_dots` is on, so `. . .10:30PM` becomes `...10:30 PM` on the first pass and `. . .10:30 PM` keeps Arabic digits even with `Digits::Thai`
- `normalize_pieces_changes` and `Change::apply_to_pieces` no longer merge edits across tags or emit a false `TagMoved` when characters did not move across pieces (`PaiyanSpacing`, `AmPmSpace`, `TrailingSpace`, and `Level::Unfixed` spans)

Improved

- Added `#[must_use]` on public pure functions and option builders, avoided allocating on the fast path for `ImpossibleMarks`, hardened length/offset checks in the WebAssembly bridges, expanded property tests and npm `Options`/`FixKind` parity checks, and added a `justfile`

### 0.3.1 (2026-12-09)

Fixed

- Impossible mark combinations on one consonant (such as `กิู` `ก่็` `กำุ`) are left as typed and reported only as `FixKind::ImpossibleMarks` (`Level::Unfixed`), no longer reordered
- An ellipsis (`...` or `…`) before a clock time (`...10:30PM`, `…1PM`) is treated as a word boundary rather than a decimal point, keeping results identical across passes while still leaving `1.5pm` untouched

Try-it page (web 0.1.5)

- Switches for `trim_trailing_spaces` and `paiyan_spacing` (reading preset defaults from the crate), plus Thai and English descriptions for `TrailingSpace`, `PaiyanSpacing` and `ImpossibleMarks`, and a build check that fails if any `Options` switch or `FixKind` is missing from the page
- The toolbar above the text stays on one row on every screen: it tightens first, then the secondary buttons show only their icons (the word stays as a tooltip and accessible name), down to icons only on the narrowest phones

### 0.3.0 (2026-12-09)

New

- `Options::trim_trailing_spaces` removes spaces, tabs and look-alike spaces before line breaks and at the end of the text (`FixKind::TrailingSpace`, level `Sure`). On in `Options::subtitle()`, off in the other presets
- `FixKind::ImpossibleMarks` (level `Unfixed`) reports marks on one consonant that cannot coexist in Thai (upper + lower vowel, sara am + upper/lower vowel, or mai tai khu + tone mark) without changing the text
- `Options::paiyan_spacing` spaces `ฯลฯ` and `ฯ` the Royal Institute way while leaving `ฯพณฯ` untouched (`FixKind::PaiyanSpacing`, level `Sure`). Off in every preset
- `normalize_pieces_changes` and `Change::apply_to_pieces` (with `Change::piece` and `Change::piece_byte_index`) for per-point fixes on tagged text
- npm WebAssembly package in `bindings/npm/` (built with `node bindings/npm/build.mjs`, tested with `node --test`, excluded from crates.io)


### 0.2.0 (2026-12-09)

Results that differ from 0.1.x

The defaults now give different results in a few places, so read this before upgrading from 0.1.2 or earlier (the last version on GitHub before 0.1.3):

- `Options::new()`, `novel()` and `subtitle()` put a space between a clock time and AM or PM (`10:30PM` to `10:30 PM`), including in English-only text; turn it off with `space_before_am_pm(false)` (since 0.1.7)
- With curly quotes, a quote that nothing on its line could close is left as typed instead of being turned by guess (since 0.1.7)
- Old PDF codes convert only right next to Thai text: never across a space, and a tone-mark code before a consonant stays (since 0.1.6, extended in 0.2.0)
- Repeated leading vowels (`โโโ`) are one report covering the run, and `normalize_changes` may join stretches so that every repair sits inside its change
- New report kinds can appear: `AmPmSpace`, and `TagMoved` for `เเ` or an ellipsis cut by a tag

Fixed

- `normalize_pieces`: two sara e (`เเ`) split across a tag now emits `FixKind::TagMoved` (level `Check`), matching syllables and ellipses across tags
- Multiple spaces or odd spaces between a clock time and AM or PM (`10:30  PM`) still keep the time's digits unchanged
- `space_before_am_pm` and digit preservation now check for a real clock time (hours 0 to 23, optional 2-digit minutes and seconds 00 to 59), so plain numbers such as `1000pm`, `2026am`, `100pm`, `99:99pm` and `1.5pm` are left alone
- Mai yamok (ๆ) next to an unpaired closing quote on a line (`"ไปกัน\nเร็วๆ"`) no longer inserts an extra space before the quote, and an unpaired opening quote right before ๆ (`"ๆ`) no longer inserts a space after it
- Mai yamok (ๆ) now recognizes East Asian / novel brackets (`「」` `『』` `【】` `《》` `〈〉`), so `「ไปๆ」` becomes `「ไป ๆ」`
- `remove_invisible` keeps zero width joiners next to arrow symbols (U+2190 to U+21FF), so Unicode 15.1 head-shaking emoji (`🙂‍↔️` `🙂‍↕️`) stay intact
- `tight_quotes` reports only the spaces actually removed before a closing quote, leaving untouched no-break spaces outside the `FixKind::QuoteSpacing` span
- Three or more repeated leading vowels (`โโโ`) are reported once covering the full run, `normalize_changes` widens or merges spans so every `Fix` sits inside its `Change`, and `เเแแม่` reports `RepeatedLeadingVowel` consistently on the first pass
- Old PDF tone-mark codes right before a Thai consonant after a space (` \u{F70A}ก`) are no longer turned into orphan marks; tail-less consonants (`\u{F70F}า` to `ญา`) still convert
- Updated the crate docs in `src/lib.rs`, `src/old_pdf.rs` and section 2 of both guides to match the current defaults and public functions

### 0.1.7+hotfix.1 (2026-12-09)

Fixed

- The crate did not build with only the `serde` feature on: `Change` holds a `String` and a `Vec`, and serde was used without its `alloc` part. The tests did not notice because a test-only dependency turned that part on. The no_std check in CI now builds with `serde` too. Nothing else changes; build metadata after `+` does not count as a new version, so this is 0.1.7 with the fix

### 0.1.7 (2026-12-09)

New

- The option `space_before_am_pm` puts a space between a time and AM or PM (`10:30PM` to `10:30 PM`), reported as the new kind `FixKind::AmPmSpace`. On in `new()`, `novel()` and `subtitle()`, off in `encoding_only()`. It is the first rule that changes English text, so English-only text is no longer always left untouched by `new()`

Fixed

- A time followed by a space and AM or PM keeps its digits: `10:30 PM` used to become `๑๐:๓๐ PM` with Thai digits
- README: the Mac PDF codes were still listed as not supported, though 0.1.5 added them
- README: the test counts were those of 2026-12-08

Try-it page (web 0.1.4)

- A switch for the space before AM or PM; the presets come from the crate itself; old Mac PDF codes are shown as code points like the Windows ones
- A quote that nothing within reach could close (the line, or the whole text with `QuoteScope::Text`) is left as typed when quotes are made curly. Dialogue going on to the next line used to get its closing mark turned into an opening one, reported as `Sure`. Straight quotes need no direction and are still made straight

### 0.1.6 (2026-12-09)

New

- `search_key_with` and `find_all_with` take a `SearchOptions`, so what counts as the same is configurable: the repairs, and the switches `same_quotes`, `same_digits`, `ignore_case`, `ignore_yamok_spaces`
- Search keys read `. . .` as an ellipsis, so `...` and `…` find it, and the range covers the whole run
- An ellipsis written across a tag in `normalize_pieces` now comes with a `TagMoved` repair (level `Check`); before, the tag moved with no warning

Fixed

- `fix_pdf_codes` no longer looks past spaces: `ก` then a space then a code used to give a tone mark standing alone after the space. A code now converts only right next to a Thai letter or mark, and ๆ ฯ ฿ do not count

### 0.1.5 (2026-12-09)

New

- `fix_pdf_codes` also turns the old PDF codes of Mac fonts (U+F884 to U+F89E) back into Thai, the same 27 glyphs as the Windows set, checked against HarfBuzz and linux.thai.net
- Corpus tests: an old poem in the public domain and everyday sentences, broken on purpose in six ways tens of thousands of times, must come back exactly (`tests/corpus.rs`)
- GitHub runs the tests, clippy, Rust 1.82, a `no_std` build and the try-it page on every push

### 0.1.4 (2026-12-09)

New

- The option `spaced_dots` reads `. . .` as an ellipsis and writes it in the chosen style. Lists such as `1. 2. 3.` are left alone. Off in every preset
- The guide shows how to repair Word files, where a tone mark can sit in a different run from its consonant

### 0.1.3 (2026-12-09)

New

- The preset `Options::subtitle()` for subtitle lines: encoding repairs, invisible characters removed, spaces made plain and single, mai yamok (ๆ) spaced. Ellipses, quotes and digits are off, left to the team's own style

Fixed

- `find_all`: two matches that share one typed character (an ellipsis `…` is three dots in the key) now join into one range; before, the second range could be cut so short that it no longer held the needle
- `search_key` and `find_all`: quotes and Thai digits now get one key wherever they stand; before, a `“` after a number could read as an inch mark in one place and as a quote in another, so the same text could miss

### 0.1.2 (2026-12-09)

New

- `search_key` gives one form of a text for searching and comparing, so text typed with the wrong codes is still found; `find_all` finds a needle by these keys and returns the ranges in the text as typed
- The try-it page has a search box built on `find_all`, with every hit framed in the text

### 0.1.1 (2026-12-09)

New

- `normalize_changes` splits the repair into separate changes with the text each one proposes, for a "fix this" button per point. Its type `Change` has `apply_to` to make one change alone
- A try-it web page in `demo/`: the real crate compiled to WebAssembly, in Thai and English
- The reported span of a space removed before a closing quote, or before mai yamok (ๆ), now covers the space as well
- The option `drop_orphan_marks` removes vowels and tone marks with no consonant in front, reported as the new kind `FixKind::OrphanMarkRemoved` (level `Check`). Off in every preset, so existing results do not change

### 0.1.0 (2026-12-09) the first release as thai-tidy

Grew out of the pre-release 0.5.1, which was still called thai-text-fix and never went to crates.io, with everything its review turned up put right.

Changes that need your code to change

- The crate is renamed from `thai-text-fix` to `thai-tidy` (use `thai_tidy::` in code)
- `Yamok::Attached` is gone; spaced is the only mai yamok (ๆ) style
- `Fix` has new fields `piece` and `piece_byte_index`
- Mai yamok (ๆ) always pairs quotes, whether or not a quote option is on, so it now gets a space before a straight opening quote too

New

- `normalize_pieces` repairs text the caller has cut into pieces at its tags, and gives back as many pieces
- `Level`, three warning levels, with `FixKind::level`
- `FixKind::ConflictingMarks`, `TagMoved`, `OrphanMark` and `RepeatedLeadingVowel`
- `quote_scope` with `QuoteScope::Text`, to pair quotes across lines
- `Fix::char_len` and `Fix::byte_len`, how long each repaired stretch is
- Guard rails in Cargo.toml forbidding unsafe, unwrap and expect, with clippy.toml

Fixed

- A foot or inch mark after a number (`24"`, `5'10"`) no longer turns every quote on the line around and eats the spaces between words
- The zero width joiner inside an emoji is no longer removed, so the family emoji no longer falls apart
- Digits inside English words (`COVID-19`, `x265`) are no longer turned into Thai digits
- A no-break space before mai yamok (ๆ) no longer ends up as two spaces
- Mai yamok (ๆ) right after a straight opening quote no longer gets an extra space
- A guess between different marks is reported apart from removing a duplicate
- Repairs are listed in text order
- The documentation of `remove_invisible` lists every character it removes

New tests: every way of typing a syllable's marks out of order, generated by the computer; correct Thai text that must not change; random cuts into pieces; subtitle-like and OCR-like samples; and every case from the review.

### Before release, as thai-text-fix

Versions 0.1.0 to 0.5.1 below were trial versions during development and never went to crates.io.

#### 0.5.1 (2026-12-08)

Changes from the review of 0.5.0

- Icon codes from the same range, coming in pairs in English text, are no longer turned into tone marks (decided per group of codes instead of per code)
- No memory is set aside for positions when no report is asked for
- The code documentation of `remove_invisible` mentions the soft hyphen
- The random test's case file is no longer packed into the crates.io package

#### 0.5.0 (2026-12-08)

Good ideas brought in from a trial rewrite

- The soft hyphen (U+00AD) counts as invisible
- Mai yamok (ๆ) gets a space before an opening quote, `ไป ๆ “เขาว่า”` (when a quote option is on)
- Mai yamok (ๆ) right after an opening bracket or quote gets no space before it, `(ๆ)`
- The first scan only sends text on for repair when it finds three full stops in a row
- Marks are reordered without allocating memory per consonant
- This guide, with every example run as a test

#### 0.4.0 (2026-12-08)

Changes from the review of 0.3.0, and new abilities

- Fixed: an invisible character between `เ` and `เ`, or inside `..` and `.`, needed two runs to settle (invisible characters are now removed before checking)
- Fixed: `students' books` lost its space (an apostrophe rule after a letter)
- Fixed: nikhahit (ํ) on top of sara am (ำ)
- New `fix_pdf_codes`, converting 27 codes from old Thai PDF fonts, checked against HarfBuzz and libthai
- New `byte_index` in the report
- New `no_std` support and the `serde` feature
- The first scan no longer copies the text, about 1.7 times faster on clean text
- New randomised tests, which found and fixed six more cases of rules fighting each other

#### 0.3.0 (2026-12-08)

- New `tight_quotes`, removing spaces inside quotes
- Royal Institute spacing of mai yamok (ๆ) on by default
- New `Options::encoding_only()` for no style changes at all

#### 0.2.0 (2026-12-08)

- New writing-style options: mai yamok (ๆ), ellipsis, curly quotes, Thai and Arabic digits, odd spaces, repeated spaces
- New `Options::novel()`, the preset for novels
- The example program takes `--novel`

#### 0.1.0 (2026-12-08)

The first version, repairing Thai encoding

- `เเ` to `แ`
- Upper vowels, lower vowels and tone marks put in order
- Sara am (ำ) typed before the tone mark
- Nikhahit (ํ) and sara aa (า) joined into sara am (ำ)
- Marks typed twice removed
- An option to remove invisible characters
- `normalize_report`, listing every repair with its position
