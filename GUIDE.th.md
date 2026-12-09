# คู่มือ thai-tidy

[English](GUIDE.md) | **ไทย**

คู่มือฉบับเต็มของ crate `thai-tidy` รุ่น 0.1.3 ฟังก์ชันทุกตัว ตัวเลือกทุกข้อ รายงานจุดที่แก้ และประวัติว่าแต่ละรุ่นเพิ่มอะไร

ตัวอย่างโค้ดทุกชิ้นในไฟล์นี้ถูกรันเป็นข้อทดสอบทุกครั้งที่สั่ง `cargo test` ถ้าโค้ดเปลี่ยนจนตัวอย่างไม่ตรง ทดสอบจะฟ้องทันที

## สารบัญ

1. ติดตั้ง
2. ฟังก์ชัน
3. ตัวเลือก (Options)
4. รายงานจุดที่แก้ (Fix FixKind และ Level)
5. ข้อความที่มีแท็ก (normalize_pieces)
6. ตัวอย่างงานจริง
7. ฟีเจอร์เสริม
8. ข้อจำกัด
9. ประวัติรุ่น

---

## 1. ติดตั้ง

ใส่ใน `Cargo.toml` ของโปรแกรมที่จะใช้

```toml
[dependencies]
thai-tidy = "0.1"
```

ถ้ายังไม่ได้ปล่อยขึ้น crates.io ให้ชี้ไปที่โฟลเดอร์ในเครื่องแทน

```toml
[dependencies]
thai-tidy = { path = "../thai-tidy" }
```

---

## 2. ฟังก์ชัน

crate นี้มีฟังก์ชันให้เรียก 6 ตัว

| ฟังก์ชัน | ทำอะไร | คืนค่า |
| --- | --- | --- |
| `normalize(ข้อความ)` | แก้ด้วยค่าเริ่มต้น | ข้อความที่แก้แล้ว |
| `normalize_with(ข้อความ, ตัวเลือก)` | แก้ตามตัวเลือกที่กำหนด | ข้อความที่แก้แล้ว |
| `normalize_report(ข้อความ, ตัวเลือก)` | แก้และบอกว่าแก้ตรงไหนบ้าง เรียงตามตำแหน่ง | ข้อความที่แก้แล้ว กับรายการจุดที่แก้ |
| `normalize_pieces(ท่อน, ตัวเลือก)` | แก้ข้อความที่ผู้เรียกตัดเป็นท่อนตรงแท็ก (หัวข้อ 5) | ท่อนจำนวนเท่าเดิม กับรายการจุดที่แก้ |
| `is_normalized(ข้อความ)` | เช็กว่าถูกอยู่แล้วไหม (ค่าเริ่มต้น) | จริง หรือ เท็จ |
| `is_normalized_with(ข้อความ, ตัวเลือก)` | เช็กว่าถูกอยู่แล้วไหม (ตามตัวเลือก) | จริง หรือ เท็จ |

### normalize

แก้การเข้ารหัสไทยทั้งหมด และเว้นวรรคไม้ยมกแบบราชบัณฑิต

```rust
use thai_tidy::normalize;

assert_eq!(normalize("เเม่"), "แม่");             // เ เ กลายเป็น แ
assert_eq!(normalize("เด็กๆชอบ"), "เด็ก ๆ ชอบ");   // ไม้ยมกเว้นวรรค
assert_eq!(normalize("Hello น้ำ"), "Hello น้ำ");  // ถูกอยู่แล้ว ไม่เปลี่ยน
```

ค่าที่คืนเป็นแบบ `Cow` ถ้าไม่มีอะไรต้องแก้ จะคืนข้อความเดิมแบบยืม ไม่คัดลอกเลย

```rust
use std::borrow::Cow;
use thai_tidy::normalize;

let text = "แม่น้ำ";
assert!(matches!(normalize(text), Cow::Borrowed(_)));   // ไม่คัดลอก

let fixed = normalize("เเม่").into_owned();             // อยากได้ String ก็แปลงได้
assert_eq!(fixed, "แม่");
```

### normalize_with

แก้ตามตัวเลือกที่ส่งเข้าไป ตัวเลือกดูได้ในหัวข้อที่ 3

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

แก้แล้วคืนรายการจุดที่แก้มาด้วย แต่ละจุดบอกว่าแก้แบบไหน และอยู่ตำแหน่งไหน

```rust
use thai_tidy::{normalize_report, FixKind, Options};

let (fixed, fixes) = normalize_report("AB เเม่", Options::new());
assert_eq!(fixed, "AB แม่");
assert_eq!(fixes.len(), 1);
assert_eq!(fixes[0].kind, FixKind::DoubleSaraE);
assert_eq!(fixes[0].char_index, 3);   // ตัวที่ 3 นับแบบตัวอักษร (เริ่มที่ 0)
assert_eq!(fixes[0].byte_index, 3);   // ไบต์ที่ 3
```

### normalize_changes

แยกการแก้ออกเป็นจุด ๆ แต่ละจุดมีข้อความที่เสนอแก้ โปรแกรมจึงแสดงทุกจุดพร้อมปุ่ม "แก้จุดนี้" ของตัวเอง และปุ่ม "แก้ทั้งหมด" ได้ `Change` แต่ละตัวบอกตำแหน่งในข้อความเดิม ข้อความที่เสนอ (`replacement`) จุดที่แก้ที่เป็นเหตุผล (`fixes`) และระดับ (`level()`) ปัญหาที่แจ้งอย่างเดียวคืนมาเป็นจุดที่ไม่เสนอข้อความใหม่ ระดับ `Unfixed`

แก้ครบทุกจุดได้ข้อความเท่ากับแก้ทั้งก้อนพอดี แก้ทีละจุดก็ได้ แต่ควรตรวจใหม่หลังแก้แต่ละครั้ง เพราะจุดหนึ่งมีผลกับอีกจุดได้ (ลบเครื่องหมายลอยแล้ว รหัส PDF เก่าข้าง ๆ อาจไม่ติดข้อความไทยอีก)

```rust
use thai_tidy::{normalize_changes, FixKind, Level, Options};

let text = "เเม่กับลูกๆ \u{0E48}";
let (fixed, changes) = normalize_changes(text, Options::new());
assert_eq!(fixed, "แม่กับลูก ๆ \u{0E48}");
assert_eq!(changes.len(), 3);
assert_eq!(changes[0].replacement, "แ");              // เเ เป็น แ
assert_eq!(changes[0].fixes[0].kind, FixKind::DoubleSaraE);
assert_eq!(changes[2].level(), Level::Unfixed);        // ไม้เอกลอย แจ้งอย่างเดียว

// ปุ่มเดียว แก้เฉพาะจุดแรก
assert_eq!(changes[0].apply_to(text), "แม่กับลูกๆ \u{0E48}");
```

[หน้าลองเล่น](demo/) สร้างบนฟังก์ชันนี้

### search_key และ find_all

ใช้ค้นหา ไม่ได้ใช้แสดงผล `search_key` แปลงข้อความเป็นรูปกลาง ข้อความสองชุดที่บนจอหน้าตาเหมือนกันจะได้กุญแจเดียวกัน แม้ตัวอักษรข้างในต่างกัน เช่น `เเ` ที่พิมพ์แทน `แ` วรรณยุกต์เรียงผิดลำดับ ตัวล่องหน วรรคแปลกหรือวรรคซ้อน ไม้ยมก (ๆ) จะเว้นวรรคหรือไม่ก็ตาม เลขไทยหรือเลขอารบิก คำพูดโค้งหรือตรง `…` หรือ `...` ตัวอังกฤษพิมพ์ใหญ่หรือเล็ก ส่วนคำที่ต่างกันจริงยังได้กุญแจต่างกัน

`find_all` ค้นข้อความด้วยกุญแจนี้ แล้วคืนตำแหน่งของทุกจุดที่เจอในข้อความเดิมตามที่พิมพ์ไว้ เป็นช่วงไบต์ เอาไปไฮไลต์ได้เลย

```rust
use thai_tidy::{find_all, search_key};

assert_eq!(search_key("เเม่"), search_key("แม่"));
assert_eq!(search_key("ตอนที่ ๑๒"), search_key("ตอนที่ 12"));
assert_ne!(search_key("ไม่"), search_key("ไม้"));       // คำต่างกันจริงยังต่างกัน

let title = "ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
let found: Vec<&str> = find_all(title, "แม่").into_iter().map(|r| &title[r]).collect();
assert_eq!(found, ["เเม่", "แม่"]);                     // ตัวที่พิมพ์ผิดก็เจอ
```

เหมาะกับช่องค้นหาชื่อไฟล์หรือชื่อเรื่อง หาคำซ้ำในซับ หรือจับคู่ชื่อที่หลายคนพิมพ์มาไม่เหมือนกัน ช่องค้นในหน้าลองเล่นใช้ `find_all`

### is_normalized และ is_normalized_with

เช็กเร็วๆ ว่าข้อความถูกอยู่แล้วไหม ไม่คัดลอกข้อความ เหมาะกับใช้ขึ้นเครื่องหมายเตือนในโปรแกรม

```rust
use thai_tidy::{is_normalized, is_normalized_with, Options};

assert!(is_normalized("แม่น้ำ"));
assert!(!is_normalized("เเม่"));
assert!(!is_normalized("เด็กๆ"));   // ค่าเริ่มต้นอยากให้ไม้ยมกเว้นวรรค

assert!(is_normalized_with("เด็กๆ", Options::encoding_only()));
```

---

## 3. ตัวเลือก (Options)

### ชุดสำเร็จรูป

| ตัวเลือก | `encoding_only()` | `new()` (ค่าเริ่มต้น) | `novel()` (นิยาย) | `subtitle()` (ซับ) |
| --- | --- | --- | --- | --- |
| แก้การเข้ารหัสไทย | เปิดเสมอ | เปิดเสมอ | เปิดเสมอ | เปิดเสมอ |
| `fix_pdf_codes` รหัส PDF เก่า | เปิด | เปิด | เปิด | เปิด |
| `remove_invisible` ลบตัวล่องหน | ปิด | ปิด | เปิด | เปิด |
| `drop_orphan_marks` ลบเครื่องหมายลอย | ปิด | ปิด | ปิด | ปิด |
| `unify_spaces` ช่องว่างแปลกเป็นปกติ | ปิด | ปิด | เปิด | เปิด |
| `collapse_spaces` เว้นวรรคซ้อนเหลือหนึ่ง | ปิด | ปิด | เปิด | เปิด |
| `yamok` ไม้ยมก | `Keep` ไม่แตะ | `Spaced` เว้นวรรค | `Spaced` เว้นวรรค | `Spaced` เว้นวรรค |
| `ellipsis` จุดไข่ปลา | `Keep` | `Keep` | `Char` เป็น … | `Keep` |
| `quotes` เครื่องหมายคำพูด | `Keep` | `Keep` | `Curly` แบบโค้ง | `Keep` |
| `tight_quotes` ลบวรรคในคำพูด | ปิด | ปิด | เปิด | ปิด |
| `quote_scope` ขอบเขตจับคู่คำพูด | `Line` | `Line` | `Line` | `Line` |
| `digits` ตัวเลข | `Keep` | `Keep` | `Keep` | `Keep` |

`Options::default()` เท่ากับ `Options::new()`

ทุกชุดคือ `Options` ตัวเดียวกัน มีตัวเลือกครบทุกข้อเท่ากัน ต่างกันแค่ข้อไหนเปิดอยู่ตั้งแต่ต้น เปิดหรือปิดข้อไหนเพิ่มบนชุดไหนก็ได้ เช่น `Options::subtitle().ellipsis(Ellipsis::Char)`

### เปิดปิดทีละข้อ

เริ่มจากชุดไหนก็ได้ แล้วต่อชื่อตัวเลือกเป็นสาย

```rust
use thai_tidy::{normalize_with, Digits, Ellipsis, Options, Quotes, Yamok};

let mine = Options::novel()
    .yamok(Yamok::Keep)          // ไม่แตะไม้ยมก
    .digits(Digits::Thai)        // เลขอารบิกเป็นเลขไทย
    .ellipsis(Ellipsis::Dots);   // … เป็น ...

assert_eq!(normalize_with("ตอนที่ 12 เด็กๆ…", mine), "ตอนที่ ๑๒ เด็กๆ...");
```

### ตัวเลือกทุกข้อ

**`fix_pdf_codes(bool)`** แปลงรหัสเพี้ยนจาก PDF ไทยรุ่นเก่า (U+F700 ถึง U+F71A) กลับเป็นตัวไทย รหัสที่อยู่ติดกันนับเป็นกลุ่มเดียว แปลงทั้งกลุ่มก็ต่อเมื่ออยู่ติดตัวไทยจริง หรือในกลุ่มมีพยัญชนะ ฐ หรือ ญ แบบไม่มีเชิงพร้อมรหัสอื่นอีกตัว เพราะฟอนต์ไอคอนใช้รหัสช่วงเดียวกัน

```rust
use thai_tidy::normalize;

// "ป่าไม้ที่สูง" ที่ก๊อปมาจาก PDF ฟอนต์เก่า
let copied = "ป\u{F705}าไม\u{F70B}ที\u{F713}สูง";
assert_eq!(normalize(copied), "ป่าไม้ที่สูง");

// รหัสเดียวกันที่อยู่ในข้อความอังกฤษ (อาจเป็นไอคอน) ไม่แตะ แม้มาเป็นคู่
assert_eq!(normalize("icon \u{F70A} here"), "icon \u{F70A} here");
assert_eq!(normalize("icon \u{F70A}\u{F70B} here"), "icon \u{F70A}\u{F70B} here");

// ฐุ ที่เป็นรหัสเก่าทั้งคู่ แปลงได้ เพราะมีพยัญชนะอยู่ในกลุ่ม
assert_eq!(normalize("\u{F700}\u{F718}"), "ฐุ");
```

**`remove_invisible(bool)`** ลบตัวที่มองไม่เห็น ได้แก่ zero width space / zero width joiner / zero width non-joiner / word joiner / byte order mark และขีดตัดคำล่องหน (soft hyphen) · zero width joiner ที่อยู่ระหว่างอีโมจิสองตัวเก็บไว้ เพราะเป็นส่วนหนึ่งของอีโมจิ เช่น ครอบครัว 👨‍👩‍👧

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::new().remove_invisible(true);
assert_eq!(normalize_with("แม่\u{200B}น้ำ\u{00AD}ใจ", o), "แม่น้ำใจ");

let family = "ครอบครัว 👨\u{200D}👩\u{200D}👧";
assert_eq!(normalize_with(family, o), family);   // อีโมจิไม่แตก
```

**`drop_orphan_marks(bool)`** ลบสระหรือวรรณยุกต์ที่ไม่มีพยัญชนะนำ เช่น ต้นบรรทัด หลังเว้นวรรค หลังตัวเลข หรือหลังสระหน้า ตัวแบบนี้จอส่วนใหญ่ไม่วาดอะไรให้เห็น พิมพ์งานอยู่จึงไม่รู้ตัว แต่พอสั่งพิมพ์ออกกระดาษหรือเปิดในโปรแกรมอื่น กลับโผล่เป็นเครื่องหมายลอยหรือวงกลมประ ทุกจุดที่ลบรายงานเป็น `OrphanMarkRemoved` ระดับ `Check` เพราะเครื่องหมายนั้นอาจเป็นของตัวอักษรที่หายไป ควรเปิดดูสักครั้ง เครื่องหมายที่มีพยัญชนะเป็นเจ้าของไม่ถูกลบเด็ดขาด แม้เรียงผิดหรือพิมพ์ซ้ำ · ปิดในทุกชุดค่า ถ้าปิดไว้ ตัวลอยคงอยู่และรายงานเป็น `OrphanMark` ระดับ `Unfixed`

```rust
use thai_tidy::{normalize_report, FixKind, Level, Options};

let o = Options::new().drop_orphan_marks(true);
let (fixed, fixes) = normalize_report("\u{0E48}สวัสดี", o);   // เผลอพิมพ์ไม้เอก (่) ก่อนพยัญชนะ
assert_eq!(fixed, "สวัสดี");
assert_eq!(fixes[0].kind, FixKind::OrphanMarkRemoved);
assert_eq!(fixes[0].kind.level(), Level::Check);
```

**`unify_spaces(bool)`** ช่องว่างที่หน้าตาเหมือนเว้นวรรคแต่ไม่ใช่ (เช่น no-break space และ ideographic space) เปลี่ยนเป็นเว้นวรรคธรรมดา

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::new().unify_spaces(true);
assert_eq!(normalize_with("แม่\u{00A0}น้ำ", o), "แม่ น้ำ");
```

**`collapse_spaces(bool)`** เว้นวรรคซ้อนสองทีขึ้นไปเหลือทีเดียว ไม่แตะการขึ้นบรรทัดและแท็บ

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::new().collapse_spaces(true);
assert_eq!(normalize_with("ไป    กัน\n\nนะ", o), "ไป กัน\n\nนะ");
```

**`yamok(Yamok)`** การเว้นวรรครอบไม้ยมก

- `Yamok::Spaced` แบบราชบัณฑิต เว้นหน้าและหลัง ไม่เติมวรรคหลังถ้าตามด้วยเครื่องหมายปิด ไม่เติมวรรคหน้าถ้าอยู่หลังวงเล็บเปิดหรือคำพูดเปิด (ทั้งแบบโค้งและแบบตรง) · no-break space ที่อยู่หน้าไม้ยมกอยู่แล้ว นับเป็นวรรคหน้าและเก็บไว้
- `Yamok::Keep` ไม่แตะ

ไม้ยมกมีแบบเว้นวรรคแบบเดียว ไม่มีแบบติดคำ

```rust
use thai_tidy::{normalize_with, Options, Yamok};

let spaced = Options::encoding_only().yamok(Yamok::Spaced);
assert_eq!(normalize_with("เด็กๆชอบ", spaced), "เด็ก ๆ ชอบ");
assert_eq!(normalize_with("ช้าๆ!", spaced), "ช้า ๆ!");     // ไม่เติมวรรคก่อน !
assert_eq!(normalize_with("(ๆ)", spaced), "(ๆ)");         // หลังวงเล็บเปิด ไม่เติมวรรค
assert_eq!(normalize_with("\"ๆ\"", spaced), "\"ๆ\"");     // หลังคำพูดเปิดแบบตรง ไม่เติมวรรค
assert_eq!(normalize_with("เด็ก\u{00A0}ๆ ชอบ", spaced), "เด็ก\u{00A0}ๆ ชอบ"); // no-break space นับเป็นวรรค
```

ไม้ยมกเว้นวรรคก่อนเครื่องหมายคำพูดเปิด แต่ไม่เว้นก่อนเครื่องหมายปิด (จับคู่คำพูดเสมอ ไม่ว่าเปิดตัวเลือกเครื่องหมายคำพูดหรือไม่)

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::novel();
assert_eq!(normalize_with("ไปๆ\"เขาว่า\"", o), "ไป ๆ “เขาว่า”");
assert_eq!(normalize_with("\"ไปๆ\" เขาว่า", o), "“ไป ๆ” เขาว่า");
```

**`ellipsis(Ellipsis)`** จุดไข่ปลา

- `Ellipsis::Char` จุดตั้งแต่ 3 ตัวขึ้นไปเป็น … ตัวเดียว ส่วน …… ที่ตั้งใจพิมพ์คงไว้
- `Ellipsis::Dots` … เป็นจุดสามตัว
- `Ellipsis::Keep` ไม่แตะ

```rust
use thai_tidy::{normalize_with, Ellipsis, Options};

let to_char = Options::new().ellipsis(Ellipsis::Char);
assert_eq!(normalize_with("เดี๋ยวก่อน.....", to_char), "เดี๋ยวก่อน…");
assert_eq!(normalize_with("จบ..", to_char), "จบ..");         // สองจุดไม่ใช่จุดไข่ปลา

let to_dots = Options::new().ellipsis(Ellipsis::Dots);
assert_eq!(normalize_with("เดี๋ยวก่อน…", to_dots), "เดี๋ยวก่อน...");
```

**`quotes(Quotes)`** เครื่องหมายคำพูด

- `Quotes::Curly` แบบโค้ง ในแต่ละบรรทัด ตัวแรกเป็นตัวเปิด ตัวถัดไปเป็นตัวปิด สลับไปเรื่อยๆ ตัวที่หันผิดด้านจะถูกหันกลับ
- `Quotes::Straight` แบบตรงทั้งหมด
- `Quotes::Keep` ไม่แตะ

```rust
use thai_tidy::{normalize_with, Options, Quotes};

let curly = Options::new().quotes(Quotes::Curly);
assert_eq!(normalize_with("เขาว่า\"ไป\"แล้วเดิน", curly), "เขาว่า“ไป”แล้วเดิน");
assert_eq!(normalize_with("“ไปกัน“ เขาว่า", curly), "“ไปกัน” เขาว่า");   // หันกลับ
assert_eq!(normalize_with("students' books", curly), "students’ books"); // อะพอสทรอฟี

let straight = Options::new().quotes(Quotes::Straight);
assert_eq!(normalize_with("“ไป” ‘มา’", straight), "\"ไป\" 'มา'");
```

เครื่องหมายที่ตามหลังตัวเลขทันที ตอนที่ยังไม่มีคำพูดเปิดค้างอยู่ คือเครื่องหมายฟุตกับนิ้ว ไม่ใช่เครื่องหมายคำพูด ไม่แปลงและไม่นับในการจับคู่ ส่วนตัวปิดคำพูดที่ตามหลังตัวเลขยังปิดตามปกติ

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::novel();
assert_eq!(normalize_with("จอ 24\" ราคา \"ถูก\"", o), "จอ 24\" ราคา “ถูก”");
assert_eq!(normalize_with("สูง 5'10\"", o), "สูง 5'10\"");
assert_eq!(normalize_with("ราคา \"100\" บาท", o), "ราคา “100” บาท");
```

**`quote_scope(QuoteScope)`** ขอบเขตการจับคู่คำพูด

- `QuoteScope::Line` เริ่มนับใหม่ทุกบรรทัด (ค่าเริ่มต้น) บรรทัดที่ลืมปิดคำพูดไม่ลามไปบรรทัดอื่น
- `QuoteScope::Text` นับต่อกันทั้งข้อความที่ส่งเข้ามา ใช้เมื่อส่งบทพูดหนึ่งก้อนที่อาจยาวหลายบรรทัด เช่นซับหนึ่งช่วง

```rust
use thai_tidy::{normalize_with, Options, QuoteScope};

let event = "\"ไปกัน\nเร็วเข้า\"";
assert_eq!(normalize_with(event, Options::novel()), "“ไปกัน\nเร็วเข้า“");     // นับใหม่ที่บรรทัดสอง
let o = Options::novel().quote_scope(QuoteScope::Text);
assert_eq!(normalize_with(event, o), "“ไปกัน\nเร็วเข้า”");
```

**`tight_quotes(bool)`** ลบเว้นวรรคด้านในคำพูด เว้นวรรคด้านนอกคงไว้

```rust
use thai_tidy::{normalize_with, Options};

let o = Options::encoding_only().tight_quotes(true);
assert_eq!(normalize_with("“ ไปกัน ” เขาว่า", o), "“ไปกัน” เขาว่า");
```

**`digits(Digits)`** ตัวเลข

- `Digits::Arabic` เลขไทยเป็นอารบิก
- `Digits::Thai` เลขอารบิกเป็นเลขไทย
- `Digits::Keep` ไม่แตะ

ตัวเลขที่เป็นส่วนหนึ่งของคำอังกฤษหรือรหัส เช่น `x265` `1080p` `COVID-19` `H.264` ไม่แปลงเสมอ

```rust
use thai_tidy::{normalize_with, Digits, Options};

assert_eq!(normalize_with("พ.ศ. ๒๕๖๙", Options::new().digits(Digits::Arabic)), "พ.ศ. 2569");
assert_eq!(normalize_with("ตอนที่ 12", Options::new().digits(Digits::Thai)), "ตอนที่ ๑๒");
assert_eq!(normalize_with("COVID-19 ตอน 3", Options::new().digits(Digits::Thai)), "COVID-19 ตอน ๓");
```

---

## 4. รายงานจุดที่แก้ (Fix และ FixKind)

`normalize_report` คืนรายการ `Fix` เรียงตามตำแหน่งในข้อความ แต่ละตัวมีเจ็ดช่อง

| ช่อง | ความหมาย |
| --- | --- |
| `kind` | แก้แบบไหน (ดูตารางข้างล่าง) |
| `char_index` | ตำแหน่งในข้อความต้นฉบับ นับเป็นตัวอักษร เหมาะกับแสดงให้คนอ่าน |
| `byte_index` | ตำแหน่งในข้อความต้นฉบับ นับเป็นไบต์ เหมาะกับเอาไปตัดข้อความในโค้ด |
| `char_len` | ช่วงที่ถูกแก้ยาวกี่ตัวอักษร ทั้งพยางค์สำหรับการแก้เครื่องหมาย `เเ` ทั้งคู่ จุดทั้งแถวของจุดไข่ปลา ตัวไม้ยมกเองสำหรับวรรครอบไม้ยมก |
| `byte_len` | ความยาวเดียวกันเป็นไบต์ `ข้อความ[byte_index..byte_index + byte_len]` คือส่วนที่ไฮไลต์ได้ |
| `piece` | ใช้กับ `normalize_pieces` บอกว่าอยู่ท่อนที่เท่าไหร่ (เริ่มที่ 0) ฟังก์ชันอื่นเป็น 0 เสมอ |
| `piece_byte_index` | ตำแหน่งเป็นไบต์ในท่อนนั้น ฟังก์ชันอื่นเท่ากับ `byte_index` |

### ระดับ (Level) ใบเตือนสามระดับ

ทุกชนิดของการแก้มีระดับ บอกว่าต้องให้คนดูไหม เรียกด้วย `kind.level()`

| Level | ความหมาย | ข้อความเปลี่ยนไหม |
| --- | --- | --- |
| `Sure` | แก้แล้ว แน่นอน ไม่ต้องดู | เปลี่ยน |
| `Check` | แก้แล้ว แต่ให้คนดู crate เดาว่าตั้งใจใส่ตัวไหน หรือแท็กระหว่างท่อนขยับ | เปลี่ยน |
| `Unfixed` | ผิดแต่แก้เองไม่ได้ ปล่อยไว้แล้วบอก | ไม่เปลี่ยน |

### ชนิดของการแก้ (FixKind)

| FixKind | ระดับ | ความหมาย | ตัวอย่าง |
| --- | --- | --- | --- |
| `DoubleSaraE` | Sure | เ เ เป็น แ | `เเม่` เป็น `แม่` |
| `Reordered` | Sure | จัดลำดับสระกับวรรณยุกต์ใหม่ | `น` `ำ` `้` เป็น `น้ำ` |
| `DuplicateMark` | Sure | ลบเครื่องหมายเดิมที่พิมพ์ซ้ำ | `ก่่` เป็น `ก่` |
| `ConflictingMarks` | Check | เครื่องหมายต่างกันแย่งที่เดียวกัน เก็บตัวหลัง (เดา) | `ก่้` เป็น `ก้` |
| `SaraAmComposed` | Sure | รวม ํ กับ า เป็น ำ | `น` `้` `ํ` `า` เป็น `น้ำ` |
| `PdfCode` | Sure | แปลงรหัส PDF เก่า | `ก` `U+F70A` เป็น `ก่` |
| `InvisibleRemoved` | Sure | ลบตัวล่องหน | zero width space หายไป |
| `Space` | Sure | ช่องว่างแปลกหรือเว้นวรรคซ้อน | no-break space เป็นเว้นวรรค |
| `YamokSpacing` | Sure | ปรับวรรครอบไม้ยมก | `เด็กๆชอบ` เป็น `เด็ก ๆ ชอบ` |
| `Ellipsis` | Sure | แปลงจุดไข่ปลา | `...` เป็น `…` |
| `Quote` | Sure | เปลี่ยนเครื่องหมายคำพูด | `"` เป็น `“` |
| `QuoteSpacing` | Sure | ลบวรรคในคำพูด | `“ ไป ”` เป็น `“ไป”` |
| `Digit` | Sure | แปลงตัวเลข | `๑` เป็น `1` |
| `TagMoved` | Check | พยางค์ที่ถูกแท็กตัดกลางต้องแก้ ทั้งพยางค์ย้ายไปท่อนของพยัญชนะ (หัวข้อ 5) | |
| `OrphanMarkRemoved` | Check | เฉพาะตอนเปิด `drop_orphan_marks` สระหรือวรรณยุกต์ที่ไม่มีพยัญชนะนำถูกลบ อาจเป็นของตัวอักษรที่หายไป | `่สวัสดี` เป็น `สวัสดี` |
| `OrphanMark` | Unfixed | สระหรือวรรณยุกต์ที่ไม่มีพยัญชนะนำ | วรรณยุกต์ต้นบรรทัด หลังเว้นวรรค หลังสระหน้า |
| `RepeatedLeadingVowel` | Unfixed | สระหน้าซ้ำ | `โโ` `ใใ` `ไไ` `แแ` |

```rust
use thai_tidy::{normalize_report, FixKind, Level, Options};

let (fixed, fixes) = normalize_report("ก\u{0E48}\u{0E49} \u{0E49}ว", Options::encoding_only());
assert_eq!(fixed, "ก\u{0E49} \u{0E49}ว");   // เดาเก็บไม้โท · ไม้โทลอยหลังเว้นวรรคปล่อยไว้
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

ตำแหน่งในรายงานชี้ไปที่ข้อความต้นฉบับเสมอ แม้จะมีตัวล่องหนถูกลบไปก่อนหน้าก็ตาม

```rust
use thai_tidy::{normalize_report, FixKind, Options};

let text = "a\u{200B}เเ";
let (_, fixes) = normalize_report(text, Options::encoding_only().remove_invisible(true));
let f = fixes.iter().find(|f| f.kind == FixKind::DoubleSaraE).unwrap();
assert_eq!(f.char_index, 2);
assert!(text[f.byte_index..].starts_with("เเ"));
```

---

## 5. ข้อความที่มีแท็ก (normalize_pieces)

crate นี้ไม่รู้จักแท็กชนิดไหนเลย เห็นแค่ข้อความที่คนเห็น โปรแกรมที่เปิดไฟล์ (ตัวแก้ซับ ตัวเปิด Markdown HTML หรือ Word) รู้จักแท็กของตัวเองอยู่แล้ว ให้โปรแกรมนั้นซ่อนแท็ก ตัดข้อความเป็นท่อนตรงที่แท็กเคยอยู่ ส่งท่อนมา แล้วเสียบแท็กกลับระหว่างท่อนที่ได้คืน

- ได้ท่อนคืนจำนวนเท่าเดิมเสมอ ท่อนอาจว่างได้
- แก้ทั้งประโยคต่อกัน คำที่แท็กคั่นกลางยังถูกเห็นเป็นคำเดียว
- ข้อความที่ไม่ต้องแก้อยู่ท่อนเดิมทุกตัว
- พยางค์ที่ถูกแท็กตัดกลางแล้วต้องแก้ ทั้งพยางค์ย้ายไปท่อนของพยัญชนะ และได้รายการ `TagMoved` ระดับ `Check` ให้ไปดูแท็ก
- ต่อท่อนที่ได้คืนเข้าด้วยกัน จะได้เท่ากับแก้ทั้งข้อความทีเดียวเสมอ (มีทดสอบแบบสุ่มคุม)

```rust
use thai_tidy::{normalize_pieces, FixKind, Options};

// ซับ ASS  {\i1}เด็กๆ{\b1}เเม่{\b0}ข้ี   ({\i1} เริ่มตัวเอียง {\b1} เริ่มตัวหนา {\b0} เลิกตัวหนา)
// ผู้เรียกซ่อนแท็ก เหลือสามท่อน
let (pieces, _) = normalize_pieces(&["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"], Options::new());
assert_eq!(pieces, ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]);
// เสียบแท็กกลับ ได้  {\i1}เด็ก ๆ {\b1}แม่{\b0}ขี้

// ข {\b1} ไม้โท {\b0} สระอี : แท็กตัดกลางพยางค์ที่พิมพ์ผิดลำดับ
let (pieces, fixes) = normalize_pieces(&["ข", "\u{0E49}", "\u{0E35}"], Options::new());
assert_eq!(pieces, ["ข\u{0E35}\u{0E49}", "", ""]);
assert!(fixes.iter().any(|f| f.kind == FixKind::TagMoved));
```

---

## 6. ตัวอย่างงานจริง

### ตรวจซับไตเติลทีละบรรทัด

```rust
use thai_tidy::{normalize_report, Options};

let subtitle = "ฉันจะไปเเล้วนะ\nเดี๋ยวก่อน...\nไปๆ มาๆ";
let opts = Options::novel();

let mut notes = Vec::new();
for (line_no, line) in subtitle.lines().enumerate() {
    let (fixed, fixes) = normalize_report(line, opts);
    if !fixes.is_empty() {
        notes.push(format!("บรรทัด {} แก้ {} จุด: {}", line_no + 1, fixes.len(), fixed));
    }
}
assert_eq!(notes.len(), 3);
assert_eq!(notes[0], "บรรทัด 1 แก้ 1 จุด: ฉันจะไปแล้วนะ");
```

### ใช้ชุดค่าของตัวเองทั้งโปรแกรม

```rust
use thai_tidy::{normalize_with, Options, Quotes};

const MY_STYLE: Options = Options::novel().quotes(Quotes::Straight);

assert_eq!(normalize_with("“เด็กๆ วิ่ง...”", MY_STYLE), "\"เด็ก ๆ วิ่ง…\"");
```

### เช็กก่อนว่าต้องเซฟไฟล์ใหม่ไหม

```rust
use std::borrow::Cow;
use thai_tidy::{normalize_with, Options};

let text = "แม่น้ำ";
match normalize_with(text, Options::novel()) {
    Cow::Borrowed(_) => { /* ถูกอยู่แล้ว ไม่ต้องเขียนไฟล์ */ }
    Cow::Owned(fixed) => { let _ = fixed; /* เขียนไฟล์ใหม่ */ }
}
```

---

## 7. ฟีเจอร์เสริม

### serde

เปิดฟีเจอร์ `serde` เพื่อบันทึกและโหลด `Options` และ `Fix` เป็น JSON หรือไฟล์ตั้งค่า

```toml
thai-tidy = { version = "0.1", features = ["serde"] }
```

ใส่แค่บางช่องก็ได้ ช่องที่ไม่ใส่จะใช้ค่าของ `Options::new()`

```text
{"yamok": "Keep", "quotes": "Curly", "quote_scope": "Text"}
```

### no_std

crate นี้เป็น `no_std` ต้องการแค่ `alloc` และไม่ต้องพึ่ง crate อื่น (ยกเว้นเมื่อเปิด serde)

---

## 8. ข้อจำกัด

- crate ไม่รู้จักแท็กของไฟล์ชนิดไหนเลย ผู้เรียกต้องซ่อนแท็กเองแล้วส่งแค่ข้อความ (หัวข้อ 5)
- สระหน้า (เ แ โ ใ ไ) ที่พิมพ์ตามหลังพยัญชนะ ไม่แก้ เพราะต้องใช้พจนานุกรมถึงแยกออกจากคำที่ถูกอย่าง "ชาวโลก"
- สระหน้าซ้ำ (`โโ` `ใใ` `ไไ` `แแ`) กับเครื่องหมายลอยไม่มีพยัญชนะนำ ไม่แก้ แต่รายงานระดับ `Unfixed`
- คำสะกดผิด เช่น "อนุญาติ" ไม่แก้
- ค่าเริ่มต้นเริ่มจับคู่คำพูดใหม่ทุกบรรทัด บทพูดที่เปิดบรรทัดหนึ่งไปปิดอีกบรรทัดต้องตั้ง `QuoteScope::Text`
- `'` ที่ขึ้นต้นคำอังกฤษ เช่น `'90s` หรือ `'cause` ถูกนับเป็นเครื่องหมายเปิดคำพูดเดี่ยว
- ตัวลบวรรคในคำพูดจะเว้นวรรคนั้นไว้ ถ้าลบแล้วเครื่องหมายคำพูดเดี่ยวจะไปติดระหว่างตัวอักษรอังกฤษสองตัว
- รหัส PDF ชุดของ Mac (U+F884 ถึง U+F89E) ยังไม่รองรับ
- รหัส PDF ที่เป็นวรรณยุกต์ลอยๆ โดยไม่มีตัวไทยอยู่ข้างๆ จะไม่ถูกแปลง เพราะแยกไม่ออกจากไอคอน

```rust
use thai_tidy::{normalize_with, Options};

// ข้อจำกัด 'cause และ '90s: นับเป็นเครื่องหมายเปิด และผลยังนิ่ง
let o = Options::novel();
let once = normalize_with("the '90s songs", o).into_owned();
assert_eq!(once, "the ‘90s songs");
assert_eq!(normalize_with(&once, o), once);
```

---

## 9. ประวัติรุ่น

### 0.1.3 (2026-12-09)

ของใหม่

- ชุดค่า `Options::subtitle()` สำหรับซับทีละบรรทัด ซ่อมรหัส ลบตัวล่องหน วรรคแปลกเป็นวรรคธรรมดาและเหลือทีเดียว ไม้ยมกแบบราชบัณฑิต ส่วนจุดไข่ปลา คำพูด ตัวเลขปิดไว้ ให้แต่ละทีมเลือกเอง

แก้บั๊ก

- `find_all` จุดที่เจอสองจุดที่ทับตัวอักษรเดียวกันในข้อความจริง (จุดไข่ปลา `…` เป็นจุดสามจุดในกุญแจ) รวมเป็นช่วงเดียวแล้ว เดิมช่วงที่สองถูกตัดจนไม่มีคำค้นอยู่ในช่วงนั้น
- `search_key` กับ `find_all` เครื่องหมายคำพูดกับเลขไทยได้กุญแจเดียวกันไม่ว่าจะอยู่ตรงไหน เดิม `“` หลังตัวเลขที่หนึ่งถูกอ่านเป็นเครื่องหมายนิ้ว อีกที่ถูกอ่านเป็นคำพูด ข้อความเดียวกันจึงค้นไม่เจอได้

### 0.1.2 (2026-12-09)

ของใหม่

- `search_key` ให้รูปกลางของข้อความไว้ค้นหาหรือเทียบ ข้อความที่พิมพ์ผิดรหัสก็ยังค้นเจอ ส่วน `find_all` ค้นด้วยกุญแจนี้แล้วคืนช่วงในข้อความเดิมตามที่พิมพ์
- หน้าลองเล่นมีช่องค้นในข้อความที่ใช้ `find_all` ทุกจุดที่เจอมีกรอบในข้อความ

### 0.1.1 (2026-12-09)

ของใหม่

- `normalize_changes` แยกการแก้เป็นจุด ๆ พร้อมข้อความที่เสนอแก้ของแต่ละจุด ใช้ทำปุ่มแก้รายจุด ชนิด `Change` มี `apply_to` แก้เฉพาะจุดนั้น
- หน้าเว็บลองเล่นในโฟลเดอร์ `demo/` ใช้ crate ตัวจริงที่คอมไพล์เป็น WebAssembly มีภาษาไทยและอังกฤษ
- ช่วงในรายงานของวรรคที่ลบหน้าคำพูดปิดหรือหน้าไม้ยมก (ๆ) ครอบวรรคนั้นด้วยแล้ว
- ตัวเลือก `drop_orphan_marks` ลบสระหรือวรรณยุกต์ที่ไม่มีพยัญชนะนำ รายงานเป็นชนิดใหม่ `FixKind::OrphanMarkRemoved` (ระดับ `Check`) ปิดในทุกชุดค่า ผลเดิมจึงไม่เปลี่ยน

### 0.1.0 (2026-12-09) รุ่นแรกในชื่อ thai-tidy

เปลี่ยนจากรุ่นทดลอง 0.5.1 ที่ยังใช้ชื่อ thai-text-fix และไม่เคยปล่อยขึ้น crates.io แก้ตามการรีวิวรุ่นนั้น

เปลี่ยนที่ทำให้โค้ดเดิมต้องแก้

- เปลี่ยนชื่อ crate จาก `thai-text-fix` เป็น `thai-tidy` (ใช้ `thai_tidy::` ในโค้ด)
- ตัด `Yamok::Attached` ไม้ยมกเหลือแบบเว้นวรรคแบบเดียว
- `Fix` มีช่องเพิ่ม `piece` กับ `piece_byte_index`
- ไม้ยมกจับคู่คำพูดเสมอ ไม่ว่าเปิดตัวเลือกเครื่องหมายคำพูดหรือไม่ จึงเว้นวรรคก่อนคำพูดเปิดแบบตรงด้วย

เพิ่ม

- `normalize_pieces` แก้ข้อความที่ผู้เรียกตัดเป็นท่อนตรงแท็ก คืนท่อนเท่าเดิม
- `Level` ระดับของการแก้สามระดับ กับ `FixKind::level`
- `FixKind::ConflictingMarks` `TagMoved` `OrphanMark` `RepeatedLeadingVowel`
- `quote_scope` กับ `QuoteScope::Text` จับคู่คำพูดข้ามบรรทัด
- `Fix::char_len` กับ `Fix::byte_len` บอกว่าช่วงที่ถูกแก้ยาวแค่ไหน
- ราวกั้นใน Cargo.toml ห้าม unsafe unwrap expect กับ clippy.toml

แก้บั๊ก

- เครื่องหมายฟุตนิ้วหลังตัวเลข (`24"` `5'10"`) ไม่ทำให้คำพูดทั้งบรรทัดกลับด้านและกินเว้นวรรคแล้ว
- zero width joiner ในอีโมจิไม่ถูกลบ อีโมจิครอบครัวไม่แตกเป็นหลายคน
- ตัวเลขในคำอังกฤษ (`COVID-19` `x265`) ไม่ถูกแปลงเป็นเลขไทย
- no-break space หน้าไม้ยมกไม่กลายเป็นวรรคสองที
- ไม้ยมกหลังคำพูดเปิดแบบตรงไม่ได้วรรคเกิน
- การเดาเมื่อเครื่องหมายต่างกันแย่งที่ รายงานแยกจากการลบตัวซ้ำ
- รายการจุดที่แก้เรียงตามตำแหน่ง
- คำอธิบายของ `remove_invisible` ในโค้ดครบทุกตัว

ทดสอบเพิ่ม ไล่ทุกลำดับการพิมพ์เครื่องหมายผิดที่คอมสร้างเอง ข้อความไทยที่ถูกต้องต้องไม่เปลี่ยน ตัดท่อนแบบสุ่ม ตัวอย่างแบบซับกับผล OCR และกรณีทั้งหมดจากรายงานประเมิน

### ก่อนปล่อย ชื่อ thai-text-fix

รุ่น 0.1.0 ถึง 0.5.1 ข้างล่างเป็นรุ่นทดลองระหว่างพัฒนา ไม่เคยปล่อยขึ้น crates.io

#### 0.5.1 (2026-12-08)

แก้ตามรีวิวรุ่น 0.5.0

- ไอคอนจากช่องรหัสเดียวกันที่มาเป็นคู่ในข้อความอังกฤษ ไม่โดนแปลงเป็นวรรณยุกต์แล้ว (ตัดสินใจทีละกลุ่มรหัสแทนทีละตัว)
- ไม่จองหน่วยความจำเก็บตำแหน่งเมื่อไม่ได้ขอรายงาน
- คำอธิบายในโค้ดของ `remove_invisible` พูดถึงขีดตัดคำล่องหนแล้ว
- ไม่แพ็กไฟล์บันทึกเคสของทดสอบสุ่มขึ้น crates.io

#### 0.5.0 (2026-12-08)

นำไอเดียจากฉบับทดลองแก้มาใส่

- ขีดตัดคำล่องหน (soft hyphen U+00AD) นับเป็นตัวล่องหน
- ไม้ยมกเว้นวรรคก่อนเครื่องหมายเปิดคำพูด `ไป ๆ “เขาว่า”` (เมื่อเปิดตัวเลือกเครื่องหมายคำพูด)
- ไม้ยมกหลังวงเล็บเปิดหรือคำพูดเปิดไม่เติมวรรค `(ๆ)`
- ตัวคัดกรองส่งเข้าไปแก้เฉพาะเมื่อเจอจุดติดกันครบ 3 ตัว
- จัดลำดับเครื่องหมายโดยไม่จองหน่วยความจำต่อกลุ่มพยัญชนะ
- คู่มือฉบับนี้ ตัวอย่างทุกชิ้นถูกรันเป็นข้อทดสอบ

#### 0.4.0 (2026-12-08)

แก้ตามรีวิวรุ่น 0.3.0 และเพิ่มความสามารถ

- แก้บั๊ก ตัวล่องหนคั่นกลาง `เ` ล่องหน `เ` และ `..` ล่องหน `.` แก้ไม่จบในรอบเดียว (ตอนนี้ลบตัวล่องหนก่อนเริ่มตรวจ)
- แก้บั๊ก `students' books` ถูกกินเว้นวรรค (เพิ่มกฎอะพอสทรอฟีหลังตัวอักษร)
- แก้บั๊ก นิคหิตซ้อนสระอำ
- เพิ่ม `fix_pdf_codes` แปลงรหัส PDF ไทยรุ่นเก่า 27 ตัว ตรวจกับ HarfBuzz และ libthai
- เพิ่ม `byte_index` ในรายงาน
- เพิ่ม `no_std` และฟีเจอร์ `serde`
- ตัวคัดกรองไม่คัดลอกข้อความ เร็วขึ้นราว 1.7 เท่ากับข้อความที่ถูกอยู่แล้ว
- เพิ่มทดสอบแบบสุ่ม เจอและแก้บั๊กกฎตีกันอีก 6 เคส

#### 0.3.0 (2026-12-08)

- เพิ่ม `tight_quotes` ลบวรรคในคำพูด
- ไม้ยมกเว้นวรรคแบบราชบัณฑิตเปิดเป็นค่าเริ่มต้น
- เพิ่ม `Options::encoding_only()` สำหรับไม่แตะรูปแบบเลย

#### 0.2.0 (2026-12-08)

- เพิ่มหมวดรูปแบบการเขียน ไม้ยมก จุดไข่ปลา เครื่องหมายคำพูดโค้ง เลขไทยและอารบิก ช่องว่างแปลก เว้นวรรคซ้อน
- เพิ่ม `Options::novel()` ชุดค่าสำหรับนิยาย
- โปรแกรมตัวอย่างรองรับ `--novel`

#### 0.1.0 (2026-12-08)

รุ่นแรก แก้การเข้ารหัสไทย

- เ เ เป็น แ
- จัดลำดับสระบน สระล่าง วรรณยุกต์ ให้ถูก
- สระอำที่พิมพ์ก่อนวรรณยุกต์
- รวม ํ กับ า เป็น ำ
- ลบเครื่องหมายที่พิมพ์ซ้ำ
- ตัวเลือกลบตัวล่องหน
- `normalize_report` รายงานจุดที่แก้พร้อมตำแหน่ง
