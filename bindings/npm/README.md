# thai-tidy (npm / WebAssembly)

**English** | [ไทย](https://github.com/sirawitphaopha/thai-tidy/blob/main/bindings/npm/README.th.md)

Fix Thai typing and encoding mistakes (`เเ` to `แ`, misordered vowels and tone marks, duplicated marks, decomposed sara am, old Thai PDF codes) and optionally tidy writing style for novels, subtitles and manuscripts. Compiled from the [`thai-tidy`](https://crates.io/crates/thai-tidy) Rust crate to WebAssembly with zero runtime dependencies.

> **Status:** This package is not published to npm yet. To build and test it locally from the repository:
>
> ```sh
> node bindings/npm/build.mjs
> node bindings/npm/build.mjs --check
> cd bindings/npm && node --test
> ```

## Install

Once published to npm:

```sh
npm install thai-tidy
```

Works in both Node.js (ESM) and modern browsers. The WebAssembly module is loaded automatically when imported, so every exported function can be called synchronously without a separate async init call.

## Quick start

```js
import {
  normalize,
  normalizeReport,
  normalizeChanges,
  normalizePieces,
  normalizePiecesChanges,
  searchKey,
  searchKeyWith,
  findAll,
  findAllWith,
  applyChange,
  applyChangeToPieces,
} from "thai-tidy";

// 1. Default normalization (encoding fixes + Royal Institute mai yamok + AM/PM space)
normalize("เเม่"); // "แม่"
normalize("เด็กๆชอบ"); // "เด็ก ๆ ชอบ"
normalize("Hello น้ำ"); // "Hello น้ำ"

// 2. Presets and custom options
normalize('" ไปๆ มาๆ... "  เขาว่า', { preset: "novel" });
// "“ไป ๆ มา ๆ…” เขาว่า"

normalize("ไปกัน  \nเร็วเข้า\t", { preset: "subtitle" });
// "ไปกัน\nเร็วเข้า"

normalize("ขนมฯลฯมากมาย", { paiyanSpacing: true });
// "ขนม ฯลฯ มากมาย"

// 3. Report every repair
const rep = normalizeReport("🙂 ดูแลเเม่", { preset: "encodingOnly" });
// rep.fixed === "🙂 ดูแลแม่"
// "🙂 ดูแลเเม่".slice(rep.fixes[0].index, rep.fixes[0].index + rep.fixes[0].length) === "เเ"

// 4. Per-point changes (for a "fix this" button)
const { fixed, changes } = normalizeChanges("เเม่กับลูกๆ");
applyChange("เเม่กับลูกๆ", changes[0]); // "แม่กับลูกๆ"
// changes[0] -> { index: 0, length: 2, replacement: "แ", level: "sure", ... }
// changes[1] -> { index: 7, length: 1, replacement: " ๆ", level: "sure", ... }

// 5. Search across wrongly typed Thai (positions work directly with String.prototype.slice)
searchKey("เเม่") === searchKey("แม่"); // true
searchKeyWith("ตอนที่ ๑๒", { sameDigits: false }) !== searchKeyWith("ตอนที่ 12", { sameDigits: false }); // true
const text = "🙂 ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
const hits = findAll(text, "แม่");
hits.map((h) => text.slice(h.start, h.end)); // ["เเม่", "แม่"]
findAllWith("Shin GODZILLA, shin godzilla", "shin", { ignoreCase: false }); // matches only "shin"

// 6. Tagged text such as ASS/SRT subtitles, Markdown or HTML
// Hide tags first, pass the visible pieces, then put tags back between returned pieces.
const { pieces, fixes } = normalizePieces(["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"]);
// pieces === ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]

const tagged = normalizePiecesChanges(["🙂 เด็กๆ", "👨‍👩‍👧 เเม่"]);
applyChangeToPieces(["🙂 เด็กๆ", "👨‍👩‍👧 เเม่"], tagged.changes[1]);
// ["🙂 เด็กๆ", "👨‍👩‍👧 แม่"]
```

## Options (16 options)

Pass an optional `Options` object to `normalize`, `normalizeReport`, `normalizeChanges`, `normalizePieces` and `normalizePiecesChanges`. Any option you set overrides the chosen `preset`.

| Option | Values | Default (`new`) | What it does |
| --- | --- | --- | --- |
| `preset` | `"new" \| "novel" \| "subtitle" \| "encodingOnly"` | `"new"` | Starting preset; individual options below override it |
| `fixPdfCodes` | `boolean` | `true` | Convert old Windows (U+F700 to U+F71A) and Mac (U+F884 to U+F89E) Thai PDF codes back to Thai |
| `removeInvisible` | `boolean` | `false` | Remove invisible characters (ZWSP, ZWNJ, ZWJ, WJ, BOM, soft hyphen); emoji joiners are kept |
| `dropOrphanMarks` | `boolean` | `false` | Remove Thai vowels and tone marks with no consonant in front (reported as `OrphanMarkRemoved`) |
| `unifySpaces` | `boolean` | `false` | Turn look-alike spaces (no-break space, ideographic space, etc.) into plain spaces |
| `collapseSpaces` | `boolean` | `false` | Collapse two or more plain spaces in a row into one; line breaks and tabs stay |
| `yamok` | `"keep" \| "spaced"` | `"spaced"` | Space mai yamok (ๆ) the Royal Institute way (`เด็ก ๆ ชอบ`), or leave it alone |
| `ellipsis` | `"keep" \| "char" \| "dots"` | `"keep"` | Rewrite `...` to `…` (`"char"`), `…` to `...` (`"dots"`), or leave as typed |
| `spacedDots` | `boolean` | `false` | Read `. . .` (full stops with spaces between) as an ellipsis in the chosen style |
| `quotes` | `"keep" \| "curly" \| "straight"` | `"keep"` | Convert quotes to curly `“ ”` `‘ ’` (fixing wrong-way quotes), straight `"` `'`, or leave alone |
| `tightQuotes` | `boolean` | `false` | Remove spaces immediately inside quotation marks (`“ ไป ”` to `“ไป”`) |
| `quoteScope` | `"line" \| "text"` | `"line"` | Pair quotes within each line (`"line"`) or across the whole text (`"text"`) |
| `digits` | `"keep" \| "arabic" \| "thai"` | `"keep"` | Convert between Thai and Arabic digits; codes (`COVID-19`, `x265`) and times before AM/PM stay |
| `spaceBeforeAmPm` | `boolean` | `true` | Put a space between a real clock time and AM or PM (`10:30PM` to `10:30 PM`) |
| `trimTrailingSpaces` | `boolean` | `false` | Remove spaces, tabs and odd spaces before line breaks and at the end of the text |
| `paiyanSpacing` | `boolean` | `false` | Space `ฯลฯ` and `ฯ` the Royal Institute way while leaving `ฯพณฯ` untouched |

## Presets

| Option | `"encodingOnly"` | `"new"` (default) | `"novel"` | `"subtitle"` |
| --- | --- | --- | --- | --- |
| Thai encoding repairs | always on | always on | always on | always on |
| `fixPdfCodes` | `true` | `true` | `true` | `true` |
| `removeInvisible` | `false` | `false` | `true` | `true` |
| `dropOrphanMarks` | `false` | `false` | `false` | `false` |
| `unifySpaces` | `false` | `false` | `true` | `true` |
| `collapseSpaces` | `false` | `false` | `true` | `true` |
| `yamok` | `"keep"` | `"spaced"` | `"spaced"` | `"spaced"` |
| `ellipsis` | `"keep"` | `"keep"` | `"char"` | `"keep"` |
| `spacedDots` | `false` | `false` | `false` | `false` |
| `quotes` | `"keep"` | `"keep"` | `"curly"` | `"keep"` |
| `tightQuotes` | `false` | `false` | `true` | `false` |
| `quoteScope` | `"line"` | `"line"` | `"line"` | `"line"` |
| `digits` | `"keep"` | `"keep"` | `"keep"` | `"keep"` |
| `spaceBeforeAmPm` | `false` | `true` | `true` | `true` |
| `trimTrailingSpaces` | `false` | `false` | `false` | `true` |
| `paiyanSpacing` | `false` | `false` | `false` | `false` |

## Return shapes and positions

All character positions (`index`, `length`, `pieceIndex`, `start`, `end`) are **JavaScript UTF-16 code units**, ready to pass directly to `String.prototype.slice` even when non-BMP or ZWJ emoji appear before the match. Fields prefixed with `byte` (`byteIndex`, `byteLen`, `pieceByteIndex`, `byteStart`, `byteEnd`) are **UTF-8 byte offsets**.

- **`Fix`**: `{ kind, level, index, length, byteIndex, byteLen, piece, pieceIndex, pieceByteIndex }`
- **`Change`**: `{ index, length, byteIndex, byteLen, piece, pieceIndex, pieceByteIndex, level, replacement, fixes }`
- **`MatchRange`** (from `findAll`): `{ start, end, byteStart, byteEnd }`
- **`level`**:
  - `"sure"`: repaired and certain
  - `"check"`: repaired, worth a human look (conflicting marks guess, `TagMoved`, or `OrphanMarkRemoved`)
  - `"unfixed"`: wrong, left untouched and reported (`OrphanMark`, `RepeatedLeadingVowel`, `ImpossibleMarks`)

## Links

- [Full guide (GUIDE.md)](https://github.com/sirawitphaopha/thai-tidy/blob/main/GUIDE.md)
- [Try it in your browser](https://sirawitphaopha.github.io/thai-tidy/demo/)
- [Rust crate on crates.io](https://crates.io/crates/thai-tidy)
- [Rust API docs on docs.rs](https://docs.rs/thai-tidy)

## License

MIT OR Apache-2.0
