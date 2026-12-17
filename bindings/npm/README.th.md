# thai-tidy (npm / WebAssembly)

[English](https://github.com/sirawitphaopha/thai-tidy/blob/main/bindings/npm/README.md) | **ไทย**

ซ่อมข้อความภาษาไทยที่เก็บผิดลำดับ (`เเ` เป็น `แ`, สระกับวรรณยุกต์สลับที่, เครื่องหมายซ้ำ, สระอำแตก, รหัสเพี้ยนจาก PDF ไทยรุ่นเก่า) และจัดรูปแบบการเขียนสำหรับนิยาย ซับไตเติล และต้นฉบับ คอมไพล์จาก crate Rust [`thai-tidy`](https://crates.io/crates/thai-tidy) เป็น WebAssembly โดยไม่มี dependency เพิ่มตอนรัน

> **สถานะ:** แพ็กเกจนี้ยังไม่ได้ขึ้น npm หากต้องการสร้างและทดสอบเองจากที่เก็บ ให้รัน
>
> ```sh
> node bindings/npm/build.mjs
> node bindings/npm/build.mjs --check
> cd bindings/npm && node --test
> ```

## การติดตั้ง

เมื่อขึ้น npm แล้ว:

```sh
npm install thai-tidy
```

ใช้งานได้ทั้งใน Node.js (ESM) และเบราว์เซอร์สมัยใหม่ โมดูล WebAssembly จะถูกโหลดให้เองตอน `import` ฟังก์ชันทุกตัวเรียกใช้งานได้ทันทีโดยไม่ต้องสั่งโหลดแบบ async แยก

## ตัวอย่างการใช้งาน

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

// 1. ค่าเริ่มต้น (ซ่อมการเข้ารหัส + ไม้ยมกแบบราชบัณฑิต + วรรคก่อน AM/PM)
normalize("เเม่"); // "แม่"
normalize("เด็กๆชอบ"); // "เด็ก ๆ ชอบ"
normalize("Hello น้ำ"); // "Hello น้ำ"

// 2. ชุดสำเร็จรูปและตัวเลือกรายข้อ
normalize('" ไปๆ มาๆ... "  เขาว่า', { preset: "novel" });
// "“ไป ๆ มา ๆ…” เขาว่า"

normalize("ไปกัน  \nเร็วเข้า\t", { preset: "subtitle" });
// "ไปกัน\nเร็วเข้า"

normalize("ขนมฯลฯมากมาย", { paiyanSpacing: true });
// "ขนม ฯลฯ มากมาย"

// 3. รายงานทุกจุดที่แก้
const rep = normalizeReport("🙂 ดูแลเเม่", { preset: "encodingOnly" });
// rep.fixed === "🙂 ดูแลแม่"
// "🙂 ดูแลเเม่".slice(rep.fixes[0].index, rep.fixes[0].index + rep.fixes[0].length) === "เเ"

// 4. จุดเปลี่ยนรายจุด (สำหรับทำปุ่มแก้ทีละจุด)
const { fixed, changes } = normalizeChanges("เเม่กับลูกๆ");
applyChange("เเม่กับลูกๆ", changes[0]); // "แม่กับลูกๆ"
// changes[0] -> { index: 0, length: 2, replacement: "แ", level: "sure", ... }
// changes[1] -> { index: 7, length: 1, replacement: " ๆ", level: "sure", ... }

// 5. ค้นหาข้อความที่พิมพ์ผิดรหัส (ตำแหน่งใช้กับ String.prototype.slice ได้ตรง)
searchKey("เเม่") === searchKey("แม่"); // true
searchKeyWith("ตอนที่ ๑๒", { sameDigits: false }) !== searchKeyWith("ตอนที่ 12", { sameDigits: false }); // true
const text = "🙂 ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
const hits = findAll(text, "แม่");
hits.map((h) => text.slice(h.start, h.end)); // ["เเม่", "แม่"]
findAllWith("Shin GODZILLA, shin godzilla", "shin", { ignoreCase: false }); // เจอเฉพาะ "shin"

// 6. ข้อความที่มีแท็ก เช่น ซับ ASS/SRT, Markdown หรือ HTML
// ซ่อนแท็กเองก่อน ส่งเฉพาะท่อนข้อความที่ตาเห็น แล้วเสียบแท็กกลับระหว่างท่อนที่ได้คืน
const { pieces, fixes } = normalizePieces(["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"]);
// pieces === ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]

const tagged = normalizePiecesChanges(["🙂 เด็กๆ", "👨‍👩‍👧 เเม่"]);
applyChangeToPieces(["🙂 เด็กๆ", "👨‍👩‍👧 เเม่"], tagged.changes[1]);
// ["🙂 เด็กๆ", "👨‍👩‍👧 แม่"]
```

## ตัวเลือกทั้งหมด (16 ตัวเลือก)

ส่งออบเจกต์ `Options` ให้ `normalize`, `normalizeReport`, `normalizeChanges`, `normalizePieces` และ `normalizePiecesChanges` ตัวเลือกที่ระบุเองจะทับค่าของ `preset` ที่เลือก

| ตัวเลือก | ค่าที่ใส่ได้ | ค่าเริ่มต้น (`new`) | หน้าที่ |
| --- | --- | --- | --- |
| `preset` | `"new" \| "novel" \| "subtitle" \| "encodingOnly"` | `"new"` | ชุดค่าตั้งต้น ตัวเลือกรายข้อข้างล่างจะทับค่าของชุดนี้ |
| `fixPdfCodes` | `boolean` | `true` | แปลงรหัส PDF ไทยรุ่นเก่าของ Windows (U+F700 ถึง U+F71A) และ Mac (U+F884 ถึง U+F89E) กลับเป็นตัวไทย |
| `removeInvisible` | `boolean` | `false` | ลบอักขระล่องหน (ZWSP, ZWNJ, ZWJ, WJ, BOM, soft hyphen) โดยเก็บตัวเชื่อมในอีโมจิไว้ |
| `dropOrphanMarks` | `boolean` | `false` | ลบสระและวรรณยุกต์ที่ไม่มีพยัญชนะนำ (รายงานเป็น `OrphanMarkRemoved`) |
| `unifySpaces` | `boolean` | `false` | เปลี่ยนช่องว่างแปลก (no-break space, ideographic space ฯลฯ) เป็นเว้นวรรคธรรมดา |
| `collapseSpaces` | `boolean` | `false` | ยุบเว้นวรรคซ้อนสองตัวขึ้นไปเหลือหนึ่ง ไม่แตะการขึ้นบรรทัดและแท็บ |
| `yamok` | `"keep" \| "spaced"` | `"spaced"` | เว้นวรรคไม้ยมก (ๆ) แบบราชบัณฑิต (`เด็ก ๆ ชอบ`) หรือไม่แตะ |
| `ellipsis` | `"keep" \| "char" \| "dots"` | `"keep"` | แปลง `...` เป็น `…` (`"char"`), `…` เป็น `...` (`"dots"`) หรือคงเดิม |
| `spacedDots` | `boolean` | `false` | อ่าน `. . .` (จุดที่มีวรรคคั่น) เป็นจุดไข่ปลาในสไตล์ที่เลือก |
| `quotes` | `"keep" \| "curly" \| "straight"` | `"keep"` | แปลงเครื่องหมายคำพูดเป็นตัวโค้ง `“ ”` `‘ ’` (หันกลับให้ถูกด้าน), ตัวตรง `"` `'` หรือคงเดิม |
| `tightQuotes` | `boolean` | `false` | ลบเว้นวรรคด้านในเครื่องหมายคำพูด (`“ ไป ”` เป็น `“ไป”`) |
| `quoteScope` | `"line" \| "text"` | `"line"` | จับคู่คำพูดทีละบรรทัด (`"line"`) หรือข้ามบรรทัดทั้งข้อความ (`"text"`) |
| `digits` | `"keep" \| "arabic" \| "thai"` | `"keep"` | แปลงเลขไทยกับเลขอารบิก ไม่แตะรหัส (`COVID-19`, `x265`) และเวลาที่ตามด้วย AM/PM |
| `spaceBeforeAmPm` | `boolean` | `true` | เติมวรรคระหว่างเวลาจริงกับ AM หรือ PM (`10:30PM` เป็น `10:30 PM`) |
| `trimTrailingSpaces` | `boolean` | `false` | ลบวรรค แท็บ และช่องว่างแปลกหน้าตัวขึ้นบรรทัดและท้ายข้อความ |
| `paiyanSpacing` | `boolean` | `false` | จัดวรรค `ฯลฯ` และ `ฯ` แบบราชบัณฑิต โดยไม่แตะ `ฯพณฯ` |

## ชุดค่าสำเร็จรูป (4 ชุด)

| ตัวเลือก | `"encodingOnly"` | `"new"` (ค่าเริ่มต้น) | `"novel"` | `"subtitle"` |
| --- | --- | --- | --- | --- |
| ซ่อมการเข้ารหัสไทย | เปิดเสมอ | เปิดเสมอ | เปิดเสมอ | เปิดเสมอ |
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

## รูปแบบผลลัพธ์และหน่วยตำแหน่ง

ตำแหน่งตัวอักษรทุกช่อง (`index`, `length`, `pieceIndex`, `start`, `end`) เป็น **หน่วย UTF-16 ของ JavaScript** นำไปใช้กับ `String.prototype.slice` ได้ตรงแม้มีอีโมจินอกช่วง BMP หรืออีโมจิ ZWJ อยู่ข้างหน้า ส่วนช่องที่ขึ้นต้นด้วย `byte` (`byteIndex`, `byteLen`, `pieceByteIndex`, `byteStart`, `byteEnd`) เป็น **ตำแหน่งไบต์ของ UTF-8**

- **`Fix`**: `{ kind, level, index, length, byteIndex, byteLen, piece, pieceIndex, pieceByteIndex }`
- **`Change`**: `{ index, length, byteIndex, byteLen, piece, pieceIndex, pieceByteIndex, level, replacement, fixes }`
- **`MatchRange`** (จาก `findAll`): `{ start, end, byteStart, byteEnd }`
- **`level`**:
  - `"sure"`: แก้แล้ว แน่นอน
  - `"check"`: แก้แล้ว ควรให้คนตรวจดู (เดาวรรณยุกต์, `TagMoved`, หรือ `OrphanMarkRemoved`)
  - `"unfixed"`: ผิดแต่ปล่อยไว้และรายงาน (`OrphanMark`, `RepeatedLeadingVowel`, `ImpossibleMarks`)

## ลิงก์ที่เกี่ยวข้อง

- [คู่มือฉบับเต็ม (GUIDE.th.md)](https://github.com/sirawitphaopha/thai-tidy/blob/main/GUIDE.th.md) / [English guide (GUIDE.md)](https://github.com/sirawitphaopha/thai-tidy/blob/main/GUIDE.md)
- [หน้าลองเล่นในเบราว์เซอร์](https://sirawitphaopha.github.io/thai-tidy/demo/)
- [crate Rust บน crates.io](https://crates.io/crates/thai-tidy)
- [เอกสาร API บน docs.rs](https://docs.rs/thai-tidy)

## สัญญาอนุญาต

MIT OR Apache-2.0
