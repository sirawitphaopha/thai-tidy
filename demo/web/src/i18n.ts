import type { BoolOptionKey, ChoiceOptionKey, Lang, PresetKey } from "./types";

export const SAMPLE = [
  "บทที่ ๑ ฝนเเรกของปี",
  "",
  "” เธอจะไปจริงๆเหรอ “ แม่ถามขณะยื่นร่มให้... นำ้ตาเริ่มคลอ",
  "ฉันพยักหน้า ่ เเล้วรีบเดินออกไปก่อนจะเปลี่ยนใจ",
  "ถนนหน้าบ้านเปียกโชก  เด็กๆวิ่งเล่นน้้ำกันอยู่ตรงหัวมุม",
  "ป้ายร้านเก่าเขียนว่า \"ร้าน\u200Bกาแฟ\u00A0ลุงชัย\" ตัวหนังสือเลือนจนเกือบอ่านไม่ออก",
  "ลุงชัยทํากาแฟมาสามสิบปี ทุกคนรู้ดีว่าปู่ของเขารออยู่ทุกวัน",
  "\"เขาไม้่ไปไหนหรอก\" เพื่อนบ้านบอก",
  "จอทีวีในร้านขนาด 24\" ยังเปิดข่าวเช้าเหมือนเดิม",
  "ิเสียงฟ้าร้องดังขึ้นอีกครั้ง....",
].join("\n");

export interface ChangelogEntry {
  kind: "web" | "crate";
  version: string;
  date: string;
  badge?: string;
  items: string[];
}

export interface Dict {
  tagline: string;
  tabs: { playground: string; usage: string; changelog: string };
  inputTitle: string;
  run: string;
  fixAll: string;
  undo: string;
  sample: string;
  stressSample: string;
  stressSampleTitle: string;
  stressLoaded: string;
  open: string;
  copy: string;
  save: string;
  paste: string;
  clear: string;
  pasted: string;
  pasteBlocked: string;
  pasteEmpty: string;
  privateNote: string;
  count: (c: number, l: number) => string;
  settings: string;
  preset: string;
  presetInfoTitle: string;
  presetModified: (n: number) => string;
  presetReset: string;
  presets: Record<PresetKey, string>;
  presetDesc: Record<PresetKey, string>;
  findClear: string;
  findPh: string;
  findNone: string;
  findTitle: string;
  findIgnoreTones: string;
  findIgnoreTonesTip: string;
  zoomTitle: [string, string, string];
  took: (ms: number) => string;
  resultTitle: string;
  showCp: string;
  next: string;
  emptyStart: string;
  clean: string;
  all: string;
  lv: [string, string, string];
  was: string;
  now: string;
  where: (l: number, c: number) => string;
  fixOne: string;
  look: string;
  remove: string;
  lookSelf: string;
  more: (n: number) => string;
  fixedAll: (n: number) => string;
  fixedOne: string;
  copied: string;
  undone: string;
  loadFailed: string;
  footer: string;
  opt: Record<BoolOptionKey | ChoiceOptionKey, string>;
  optTip: Partial<Record<BoolOptionKey, string>>;
  choice: Record<ChoiceOptionKey, string[]>;
  why: Record<string, string>;
  usage: {
    title: string;
    subtitle: string;
    liveNote: string;
    rustInstall: string;
    rustCode: string;
    npmTitle: string;
    npmBadge: string;
    npmNote: string;
    copyCode: string;
  };
  changelog: {
    title: string;
    subtitle: string;
    filterAll: string;
    filterWeb: string;
    filterCrate: string;
    entries: ChangelogEntry[];
  };
}

export const TEXT: Record<Lang, Dict> = {
  th: {
    tagline: "ซ่อมคำไทยผิดรหัสและจัดรูปแบบข้อความให้เรียบร้อย ทำงานในเบราว์เซอร์ 100%",
    tabs: { playground: "ลองตรวจข้อความ", usage: "วิธีเอาไปใช้", changelog: "ประวัติรุ่น" },
    inputTitle: "ข้อความที่ต้องการตรวจ",
    run: "ตรวจ",
    fixAll: "แก้ทั้งหมด",
    undo: "ย้อนกลับ",
    sample: "ตัวอย่าง",
    stressSample: "355 KB",
    stressSampleTitle: "โหลดคลังทดสอบสาธารณสมบัติ ~355 KB (5 หมวด พร้อมจุดผิดจริง 25%) แล้วกดตรวจสดๆ",
    stressLoaded: "โหลดข้อความทดสอบ ~355 KB และตรวจครบแล้ว",
    open: "เปิดไฟล์",
    copy: "คัดลอก",
    save: "บันทึก",
    paste: "วาง",
    clear: "ล้าง",
    pasted: "วางและตรวจแล้ว",
    pasteBlocked: "เบราว์เซอร์ไม่อนุญาตให้อ่านคลิปบอร์ด กด Ctrl+V ในช่องข้อความแทนได้",
    pasteEmpty: "ในคลิปบอร์ดไม่มีข้อความ",
    privateNote: "ทำงานบนเครื่องของคุณ 100% ข้อความไม่ถูกส่งออกนอกเบราว์เซอร์",
    count: (c, l) => `${c.toLocaleString()} ตัวอักษร · ${l.toLocaleString()} บรรทัด`,
    settings: "ตั้งค่าการตรวจ",
    preset: "ชุดค่าสำเร็จรูป",
    presetInfoTitle: "คำอธิบายชุดค่าสำเร็จรูป",
    presetModified: (n) => `ปรับ ${n}`,
    presetReset: "คืนค่า",
    presets: {
      novel: "นิยาย novel()",
      subtitle: "ซับไตเติล subtitle()",
      new: "ค่าเริ่มต้น new()",
      encoding: "ซ่อมรหัสเท่านั้น encoding_only()",
    },
    presetDesc: {
      novel: "เหมาะกับต้นฉบับนิยาย: ซ่อมรหัสไทย, ลบตัวล่องหน, จัดวรรค, ไม้ยมก, จุดไข่ปลา (…), คำพูดโค้ง (“ ”) พร้อมลบวรรคในคำพูด, และวรรคก่อน AM/PM (ไม่แตะตัวเลข)",
      subtitle: "เหมาะกับซับไตเติลทีละบรรทัด: ซ่อมรหัสไทย, ลบตัวล่องหน, จัดวรรค, ลบวรรคท้ายบรรทัด, ไม้ยมก และวรรคก่อน AM/PM (ไม่แตะจุดไข่ปลา คำพูด และตัวเลข)",
      new: "ค่าเริ่มต้นของ crate: ซ่อมรหัสไทย + รหัส PDF, เว้นวรรคไม้ยมกแบบราชบัณฑิต และเติมวรรคก่อน AM/PM เท่านั้น",
      encoding: "ซ่อมเฉพาะการเข้ารหัสไทยที่ผิดลำดับ (เเ→แ, สระ/วรรณยุกต์, สระอำ, ตัวซ้ำ) และรหัส PDF เก่า ไม่แตะรูปแบบการเขียนใด ๆ",
    },
    findClear: "ล้างคำค้น",
    findPh: "ค้นหา (search_key: พิมพ์ แม่ เจอ เเม่ ด้วย)",
    findNone: "ไม่เจอ",
    findTitle: "ค้นหาด้วยกุญแจค้นหาของ crate (search_key): พิมพ์ แม่ เจอ เเม่ ด้วย · Enter จุดถัดไป · Shift+Enter จุดก่อนหน้า · Esc ล้าง",
    findIgnoreTones: "ไม่สนวรรณยุกต์",
    findIgnoreTonesTip: "ค้นหาแบบไม่สนไม้เอก โท ตรี จัตวา (เช่น พิมพ์ แมนำ เจอ แม่น้ำ)",
    zoomTitle: ["ตัวเล็ก", "ตัวกลาง", "ตัวใหญ่"],
    took: (ms) =>
      ms < 1000
        ? `ตรวจเสร็จใน ${ms.toFixed(ms < 10 ? 1 : 0)} ms`
        : `ตรวจเสร็จใน ${(ms / 1000).toFixed(2)} s`,
    resultTitle: "ผลการตรวจ",
    showCp: "รหัส Unicode",
    next: "จุดถัดไป",
    emptyStart: "วางข้อความทางซ้าย หรือกด “ตัวอย่าง” แล้วกดตรวจ",
    clean: "ไม่เจอจุดที่ต้องแก้ ข้อความนี้เรียบร้อยแล้ว",
    all: "ทั้งหมด",
    lv: ["แก้ได้แน่นอน", "แก้ได้ ควรดู", "แก้เองไม่ได้"],
    was: "เดิม",
    now: "แก้แล้ว",
    where: (l, c) => `บรรทัด ${l} · ตัวที่ ${c}`,
    fixOne: "แก้จุดนี้",
    look: "ไปดู",
    remove: "ลบออก",
    lookSelf: "ต้องดูเอง",
    more: (n) => `แสดงเพิ่มอีก ${n} จุด`,
    fixedAll: (n) => `แก้แล้ว ${n} จุด`,
    fixedOne: "แก้แล้ว ตรวจใหม่ให้แล้ว",
    copied: "คัดลอกแล้ว",
    undone: "ย้อนกลับแล้ว",
    loadFailed: "โหลดตัวตรวจ WebAssembly ไม่สำเร็จ",
    footer:
      "หน้านี้ไม่รู้จักแท็กของไฟล์ หากวางซับ ASS หรือ SRT จะตรวจแท็กและเวลาไปด้วย โปรแกรมที่ใช้ crate จริงควรซ่อนแท็กก่อนส่งเข้า normalize_pieces",
    opt: {
      fix_pdf_codes: "แปลงรหัส PDF เก่ากลับเป็นไทย",
      remove_invisible: "ลบอักขระล่องหน",
      drop_orphan_marks: "ลบสระ วรรณยุกต์ที่ไม่มีพยัญชนะนำ",
      unify_spaces: "ช่องว่างแปลกเป็นวรรคธรรมดา",
      collapse_spaces: "วรรคซ้อนเหลือวรรคเดียว",
      trim_trailing_spaces: "ลบวรรคท้ายบรรทัด",
      paiyan_spacing: "วรรคไปยาลน้อยแบบราชบัณฑิต",
      tight_quotes: "ลบวรรคด้านในคำพูด",
      quote_scope: "คำพูดจับคู่ข้ามบรรทัด",
      spaced_dots: "อ่าน . . . เป็นจุดไข่ปลา",
      space_before_am_pm: "วรรคก่อน AM PM",
      allow_placeholder_base: "ยกเว้นขีดแทนพยัญชนะ (-่ / –ั / &nbsp;ั)",
      collapse_repeated_leading_vowels: "ยุบสระหน้าซ้ำเหมือนกัน (แแ / โโ / ไไ / ใใ)",
      yamok: "ไม้ยมก (ๆ)",
      ellipsis: "จุดไข่ปลา (…)",
      quotes: "เครื่องหมายคำพูด (“ ”)",
      digits: "ตัวเลข (๐–๙ / 0–9)",
    },
    optTip: {
      trim_trailing_spaces: "ลบวรรค แท็บ และช่องว่างแปลกท้ายบรรทัด เช่น ก ข  ⏎ → ก ข⏎",
      paiyan_spacing: "เว้นวรรครอบ ฯลฯ และหลัง ฯ เช่น ขนม ฯลฯ มากมาย · ฯพณฯ ไม่แตะ",
      allow_placeholder_base: "ยอมรับ - – ◌ และ &nbsp; หน้าสระ/วรรณยุกต์ในตำราไวยากรณ์หรือตารางเว็บ ไม่เตือนเป็นสระลอย",
      collapse_repeated_leading_vowels: "ยุบสระหน้าตัวเดียวกันที่พิมพ์ซ้ำให้เหลือตัวเดียว (แแ→แ, โโ→โ, ไไ→ไ, ใใ→ใ) · ไม่เดาสระต่างชนิดเช่น เแ",
    },
    choice: {
      yamok: ["ไม่แตะ", "เว้นวรรคแบบราชบัณฑิต"],
      ellipsis: ["ไม่แตะ", "… ตัวเดียว", "... จุดสามตัว"],
      quotes: ["ไม่แตะ", "โค้ง “ ”", "ตรง \" \""],
      digits: ["ไม่แตะ", "เลขอารบิก", "เลขไทย"],
    },
    why: {
      DoubleSaraE: "พิมพ์สระเอสองตัว (เเ) แทนสระแอ (แ) ตาเห็นเหมือนกัน แต่ค้นหาคำไม่เจอ ตัดคำผิด",
      Reordered: "สระกับวรรณยุกต์บนพยัญชนะตัวเดียวเรียงผิดลำดับ ตาเห็นเหมือนกัน แต่ค้นหาไม่เจอ และบางฟอนต์วาดซ้อนกัน",
      DuplicateMark: "พิมพ์เครื่องหมายเดียวกันซ้ำบนพยัญชนะตัวเดียว (หรือนิคหิตซ้อนบนสระอำ)",
      ConflictingMarks: "มีวรรณยุกต์หรือสระบนสองตัวแย่งที่เดียวกัน เก็บตัวที่พิมพ์ทีหลังไว้ เป็นการเดา ควรดูว่าถูกตัวไหม",
      TagMoved: "พยางค์ที่แท็กตัดกลางถูกย้ายไปอยู่ท่อนเดียวกัน ควรดูแท็กตรงนี้",
      OrphanMark: "สระหรือวรรณยุกต์ไม่มีพยัญชนะนำ จอมักไม่แสดง แต่พิมพ์ออกกระดาษหรือเปิดโปรแกรมอื่นจะโผล่ แก้อัตโนมัติไม่ได้ ถ้าอยากลบ เปิดตัวเลือก “ลบสระ วรรณยุกต์ที่ไม่มีพยัญชนะนำ”",
      OrphanMarkRemoved: "ลบสระหรือวรรณยุกต์ที่ไม่มีพยัญชนะนำ เครื่องหมายนี้อาจเป็นของตัวอักษรที่หายไป ควรดู",
      RepeatedLeadingVowel: "สระหน้าซ้ำสองตัว (โโ ใใ ไไ แแ) น่าจะพิมพ์ผิด แต่บางคำตั้งใจ ต้องดูเอง",
      RepeatedLeadingVowelCollapsed: "ยุบสระหน้าตัวเดียวกันที่พิมพ์ซ้ำ (แแ โโ ไไ ใใ) ให้เหลือตัวเดียว ควรตรวจสอบอีกครั้ง",
      MixedLeadingVowels: "มีสระหน้าต่างชนิดติดกัน (เช่น เแ ไแ โแ แเ) ซึ่งไม่มีในภาษาไทยและระบบเดาไม่ได้ว่าตั้งใจพิมพ์ตัวไหน ไม่ได้แก้",
      ImpossibleMarks: "เครื่องหมายบนพยัญชนะเดียวกันที่อยู่ด้วยกันไม่ได้ ไม่ได้แก้",
      SaraAmComposed: "นิคหิตกับสระอา (ํ + า) ต่อเป็นสระอำ (ำ) ตัวเดียว",
      SaraAaForLakkhangyao: "พิมพ์สระอา (า) หลัง ฤ หรือ ฦ แทนลากข้างยาว (ๅ) เช่น ฤาษี → ฤๅษี",
      InvisibleRemoved: "ลบอักขระล่องหนที่ติดมาตอนก๊อปจากเว็บหรือ PDF",
      Space: "ช่องว่างแปลก (เช่น no-break space) เป็นวรรคธรรมดา หรือวรรคซ้อนเหลือวรรคเดียว",
      TrailingSpace: "ลบวรรคท้ายบรรทัด",
      YamokSpacing: "เว้นวรรคไม้ยมกแบบราชบัณฑิต เว้นหน้าและหลัง",
      PaiyanSpacing: "ปรับวรรครอบไปยาลน้อย",
      Ellipsis: "เขียนจุดไข่ปลาแบบที่เลือก",
      Quote: "เปลี่ยนเครื่องหมายคำพูดตามที่เลือก หรือหันตัวที่หันผิดด้าน",
      QuoteSpacing: "ลบวรรคด้านในเครื่องหมายคำพูด",
      Digit: "เปลี่ยนตัวเลขตามที่เลือก",
      AmPmSpace: "เติมวรรคระหว่างเวลากับ AM PM",
      PdfCode: "รหัสฟอนต์ PDF เก่า (Windows U+F700 ถึง U+F71A หรือ Mac U+F884 ถึง U+F89E) แปลงกลับเป็นตัวไทย",
    },
    usage: {
      title: "เอา thai-tidy ไปใช้ในโปรเจกต์ของคุณ",
      subtitle: "ตัวอย่างโค้ดข้างล่างอัปเดตสดตามตัวเลือกที่คุณตั้งไว้ในหน้าลองตรวจข้อความ",
      liveNote: "โค้ดนี้ตรงกับชุดค่าและสวิตช์ที่คุณเลือกอยู่ตอนนี้",
      rustInstall: "ติดตั้งผ่าน Cargo (crates.io)",
      rustCode: "โค้ด Rust (สร้างตามค่าตั้งปัจจุบัน)",
      npmTitle: "JavaScript / TypeScript (WebAssembly)",
      npmBadge: "อยู่ใน bindings/npm/",
      npmNote: "คอมไพล์จาก crate Rust ตัวเดียวกัน 100% รันได้ทั้ง Node.js และเบราว์เซอร์ (ยังไม่ขึ้น npm สาธารณะ)",
      copyCode: "คัดลอกโค้ด",
    },
    changelog: {
      title: "ประวัติรุ่น (Changelog)",
      subtitle: "สรุปการเปลี่ยนแปลงแบบละเอียดของ crate thai-tidy และหน้าเว็บลองเล่นทุกรุ่น",
      filterAll: "ทั้งหมด",
      filterWeb: "หน้าเว็บ",
      filterCrate: "เครต (Rust)",
      entries: [
        {
          kind: "web",
          version: "web 2.0.1",
          date: "2026-12-18",
          badge: "รุ่นล่าสุด",
          items: [
            "เพิ่มปุ่มสลับ “ไม่สนวรรณยุกต์” (ignore_tonemarks) ในแถบค้นหา เชื่อมกับฟังก์ชัน WASM find_with ใหม่",
            "รองรับใบเตือนใหม่ของ crate 0.3.4: MixedLeadingVowels (สระหน้าต่างชนิดติดกัน) และ SaraAaForLakkhangyao (ฤา→ฤๅ / ฦา→ฦๅ) พร้อมค้นหาไม่สนวรรค ฯลฯ และ 10:30PM อัตโนมัติ",
          ],
        },
        {
          kind: "crate",
          version: "crate 0.3.4",
          date: "2026-12-18",
          items: [
            "สระล่าง (ุ, ู) คู่กับพินทุ (ฺ) บนพยัญชนะตัวเดียวนับเป็น ImpossibleMarks (ไม่สลับลำดับ)",
            "เพิ่ม FixKind::MixedLeadingVowels (Unfixed) เตือนสระหน้าต่างชนิดติดกัน เช่น เแ ไแ โแ แเ โดยไม่เดาแก้เอง",
            "ขยาย SearchOptions ครบทั้ง Rust และ bindings/npm: ignore_paiyan_spaces และ ignore_am_pm_spaces (เปิดเริ่มต้น), และ ignore_tonemarks (ปิดเริ่มต้น + ปุ่มสลับในช่องค้นหาหน้าเว็บ)",
            "ซ่อม ฤา → ฤๅ และ ฦา → ฦๅ (FixKind::SaraAaForLakkhangyao ระดับ Sure เปิดตลอดทุกชุดรวมการค้นหา)",
          ],
        },
        {
          kind: "crate",
          version: "crate 0.3.3",
          date: "2026-12-17",
          items: [
            "อัปเกรดการค้นหา find_all_with เป็นอัลกอริทึม KMP เวลาเชิงเส้น O(N + M)",
            "เพิ่มตัวเลือก allow_placeholder_base ยอมรับ - – ◌ และ &nbsp; หน้าสระ/วรรณยุกต์ในตำราและตารางเว็บ (ปิดเป็นค่าเริ่มต้น)",
            "เพิ่มตัวเลือก collapse_repeated_leading_vowels ยุบสระหน้าซ้ำเหมือนกัน (แแ/โโ/ไไ/ใใ รวมถึง เเแ/แเเ/เเเเ → แ) ระดับ Check (เปิดเริ่มต้นใน new/novel/subtitle)",
            "อัปเกรด bindings/npm ครบเท่าฝั่ง Rust (searchKeyWith, findAllWith, applyChange, applyChangeToPieces, build.mjs --check) และเพิ่มปุ่มลองเทส 355 KB บนหน้าเว็บ",
          ],
        },
        {
          kind: "web",
          version: "Web v2.0.0",
          date: "2026-12-16",
          badge: "หน้าเว็บใหม่",
          items: [
            "ยกเครื่องหน้าเว็บลองเล่นเป็น React 19 + Vite 6 + TypeScript + Tailwind CSS v4 และชุดไอคอน Lucide โทนสีเทล-น้ำทะเล รองรับทั้งเดสก์ท็อปและมือถือ",
            "เพิ่มแถบนำทาง 3 หน้า: ลองตรวจข้อความ, วิธีเอาไปใช้ (สร้างโค้ด Rust/JS สดตามตัวเลือกที่ตั้ง), และประวัติรุ่นสองภาษาพร้อมตัวกรองเว็บ/เครต",
            "ปรับปรุงการใช้งานฝั่งตรวจข้อความ: แถบเครื่องมือแบบกลุ่ม (ตัวอย่าง · วาง/คัดลอก · เปิดไฟล์/บันทึก), ปุ่มตรวจพร้อมเอฟเฟกต์สแกน, ปรับขนาดอักษร A-/A/A+ ทั้งสองฝั่ง, และตรึงส่วนหัวเมื่อเลื่อนหน้า",
            "ปรับปรุงแผงตั้งค่า: แสดงครบทุกตัวเลือกโดยไม่ต้องเลื่อนในกล่อง, ปุ่มหมายเหตุ ⓘ แบบ Popover, แจ้งเตือนเมื่อปรับค่าต่างจากชุดสำเร็จรูปพร้อมปุ่มคืนค่า",
            "ยังคงฝัง WebAssembly ของ crate ตัวจริงลงไฟล์เดียว (demo/index.html) ทำงานออฟไลน์ 100% ไม่มีข้อมูลส่งออกจากเครื่อง",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.3.2",
          date: "2026-12-16",
          badge: "ล่าสุด",
          items: [
            "แก้ความนิ่งเมื่อเวลาแบบมีจุด (a.m. / p.m.) ติดกับจุดไข่ปลา (10:30a.m... → 10:30 a.m… ตั้งแต่รอบแรก)",
            "แก้จุดไข่ปลาแบบเว้นวรรค (. . .) หน้าเวลาให้ผลนิ่งและคงเลขอารบิก (. . .10:30PM → ...10:30 PM ตั้งแต่รอบแรก และ . . .10:30 PM ไม่แปลงเป็นเลขไทย)",
            "แก้ normalize_pieces_changes และ Change::apply_to_pieces ไม่ให้ย้ายข้อความข้ามแท็กหรือออก TagMoved ปลอม เมื่อการแก้ไม่ได้ย้ายตัวอักษรข้ามท่อน (PaiyanSpacing, AmPmSpace, TrailingSpace, และระดับ Unfixed)",
            "ฝังคู่มือสองภาษา (guide / guide_th) และเปิด doc_cfg บน docs.rs ให้แสดงเอกสารครบเหมือนในรีโป",
            "เติม #[must_use] บนฟังก์ชันสาธารณะหลัก, ข้ามการจองหน่วยความจำในเส้นทางเร็วสำหรับ ImpossibleMarks, เสริมความปลอดภัยสะพาน WebAssembly, ขยายเทสสุ่มกับตัวเช็กฝั่ง npm และเพิ่ม justfile",
          ],
        },
        {
          kind: "web",
          version: "Web v0.1.5",
          date: "2026-12-09",
          items: [
            "เพิ่มสวิตช์ของสองตัวเลือกใหม่จาก crate v0.3.0 (ลบวรรคท้ายบรรทัด และวรรคไปยาลน้อยแบบราชบัณฑิต)",
            "เพิ่มชื่อใบเตือนใหม่สามชนิด (TrailingSpace, ImpossibleMarks, PaiyanSpacing) ทั้งภาษาไทยและอังกฤษ",
            "ปรับแถบปุ่มเครื่องมือให้อยู่แถวเดียวทุกขนาดหน้าจอ",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.3.1",
          date: "2026-12-09",
          items: [
            "กลุ่มเครื่องหมายที่อยู่ด้วยกันไม่ได้ (กิู ก่็ กำุ) ปล่อยไว้ตามที่พิมพ์และเตือนเฉพาะ FixKind::ImpossibleMarks (Level::Unfixed) ไม่สลับลำดับแล้ว",
            "จุดไข่ปลา (... หรือ …) หน้าเวลานับเป็นขอบคำไม่ใช่จุดทศนิยม (…10:30PM และ ...10:30PM ให้ผลนิ่งทุกรอบ โดยยังเว้น 1.5pm ไว้เหมือนเดิม)",
            "อัปเดตหน้าลองเล่นรุ่น 0.1.5 ให้ตามทันความสามารถของ crate 0.3.0",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.3.0",
          date: "2026-12-09",
          items: [
            "เพิ่ม trim_trailing_spaces: ลบวรรค แท็บ และช่องว่างแปลกท้ายบรรทัดและท้ายข้อความ (เปิดเป็นค่าเริ่มต้นใน Options::subtitle(), รายงานเป็น FixKind::TrailingSpace)",
            "เพิ่ม FixKind::ImpossibleMarks (Level::Unfixed): เตือนสระหรือวรรณยุกต์ที่อยู่ด้วยกันไม่ได้ในพยางค์เดียว (กิู กิำ ก็่) โดยไม่แก้ข้อความ",
            "เพิ่ม paiyan_spacing: จัดวรรค ฯลฯ และ ฯ แบบราชบัณฑิต โดยไม่แตะ ฯพณฯ (ปิดเป็นค่าเริ่มต้น, รายงานเป็น FixKind::PaiyanSpacing)",
            "เพิ่ม normalize_pieces_changes และ Change::apply_to_pieces สำหรับทำปุ่มแก้ทีละจุดบนข้อความที่มีแท็ก",
            "เพิ่มแพ็กเกจ npm แบบ WebAssembly ใน bindings/npm/ สำหรับเรียกใช้จาก JavaScript และ TypeScript",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.2.0",
          date: "2026-12-09",
          items: [
            "ปล่อยรุ่นแรกขึ้น crates.io อย่างเป็นทางการ พร้อมชุดตรวจอัตโนมัติ (CI/Release workflow)",
            "normalize_pieces: กรณี เเ คร่อมแท็กส่งใบเตือน TagMoved แล้ว",
            "กฎเวลากับ AM/PM ตรวจรูปแบบเวลาจริง (ไม่แตะ 1000pm, 2026am, 1.5pm) และรองรับวรรคหลายตัวก่อน AM/PM",
            "ไม้ยมก (ๆ) ไม่เติมวรรคเกินข้างคำพูดที่ไม่มีคู่ในบรรทัด และรู้จักวงเล็บนิยาย (「」 『』 【】 《》 〈〉)",
            "แก้บั๊กอีโมจิลูกศร Unicode 15.1, ช่วงรายงาน QuoteSpacing, สระหน้าซ้ำสามตัวขึ้นไป (โโโ) และรหัส PDF วรรณยุกต์หน้าพยัญชนะ",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.7+hotfix.1",
          date: "2026-12-09",
          items: [
            "แก้ให้เครตคอมไพล์ผ่านเมื่อเปิดใช้เฉพาะ feature serde (เดิมคอมไพล์ไม่ผ่านมาตั้งแต่ 0.1.1 เพราะใช้ serde โดยไม่ได้เปิดส่วน alloc)",
            "พฤติกรรมการตรวจและแก้ข้อความส่วนอื่นเหมือนเดิมทั้งหมด",
          ],
        },
        {
          kind: "web",
          version: "Web v0.1.4",
          date: "2026-12-09",
          items: [
            "เพิ่มสวิตช์ตัวเลือกวรรคก่อน AM/PM ให้ตรงกับ crate v0.1.7",
            "ปรับปรุงหน้าลองเล่นให้รองรับการทำงานกับชุดตัวเลือกและผลตรวจแบบใหม่",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.7",
          date: "2026-12-09",
          items: [
            "เพิ่ม space_before_am_pm (เปิดเป็นค่าเริ่มต้น ปิดได้): เติมวรรคระหว่างเวลากับ AM/PM (10:30PM → 10:30 PM)",
            "เวลาที่ตามด้วย AM/PM คงรูปเลขอารบิกไว้เสมอ (10:30 PM ไม่ถูกแปลงเป็น ๑๐:๓๐ PM)",
            "เครื่องหมายคำพูดที่ในบรรทัดไม่มีตัวมาปิดได้จะคงไว้ตามที่พิมพ์ บทพูดที่ขึ้นบรรทัดใหม่กลางประโยคไม่โดนกลับหัวเป็นตัวเปิด",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.6",
          date: "2026-12-09",
          items: [
            "เพิ่ม search_key_with และ find_all_with รับ SearchOptions เพื่อปรับแต่งเกณฑ์การค้นหา และค้นด้วย ... เจอ . . . ด้วย",
            "จุดไข่ปลาที่คร่อมแท็กส่งใบเตือน TagMoved ให้ตรวจสอบตำแหน่งแท็ก",
            "รหัส PDF เก่าไม่กลายเป็นวรรณยุกต์ลอยหลังวรรคแล้ว และปรับระบบ CI ให้ปลอดภัยขึ้น",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.5",
          date: "2026-12-09",
          items: [
            "รองรับรหัส PDF เก่าจากฟอนต์ Mac (U+F884 ถึง U+F89E) ครบ 54 ตัวร่วมกับรหัส Windows ผ่านตัวเลือก fix_pdf_codes",
            "เพิ่มชุดทดสอบข้อมูลจริง (corpus tests): นำกลอนสาธารณสมบัติและประโยคปัจจุบันมาทำให้ผิดหลายหมื่นจุดแล้วซ่อมกลับได้ตรงทุกตัว",
            "เพิ่ม GitHub Actions CI รันเทส, clippy, MSRV (Rust รุ่นต่ำสุดที่รองรับ), no_std build และสร้างหน้าลองเล่นอัตโนมัติ",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.4",
          date: "2026-12-09",
          items: [
            "เพิ่มตัวเลือก spaced_dots (ปิดเป็นค่าเริ่มต้น): อ่านจุดเว้นวรรค (. . .) เป็นจุดไข่ปลา",
            "เพิ่มคู่มือแนวทางการใช้งานร่วมกับไฟล์ Word ที่แบ่งข้อความเป็นท่อน (runs)",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.3",
          date: "2026-12-09",
          items: [
            "เพิ่มชุดค่าสำเร็จรูปสำหรับซับไตเติล Options::subtitle() ที่ตั้งค่าเหมาะกับการตรวจทีละบรรทัด",
            "แก้บั๊กการค้นหา 2 จุด และเพิ่มลิงก์หน้าเว็บลองเล่นใน README",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.2",
          date: "2026-12-09",
          items: [
            "เพิ่ม search_key และ find_all ทำให้ค้นหาคำที่เก็บผิดลำดับรหัส Unicode (เช่น เเม่ กับ แม่) เจอได้ครบถ้วน",
            "เพิ่มช่องค้นหาที่ใช้ search_key จริงบนหน้าเว็บลองเล่น",
          ],
        },
        {
          kind: "web",
          version: "Web v0.1.1",
          date: "2026-12-09",
          items: [
            "เปิดตัวหน้าเว็บลองเล่นรุ่นแรก (demo/index.html) ที่คอมไพล์ crate เป็น WebAssembly ฝังในไฟล์ HTML เดียว",
            "รองรับการวางข้อความ ตรวจจุดผิด และกดแก้ทีละจุดหรือแก้ทั้งหมดได้ทันทีในเบราว์เซอร์",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.1",
          date: "2026-12-09",
          items: [
            "เพิ่ม normalize_changes ให้คืนข้อความที่เสนอแก้สำหรับทุกจุดที่ตรวจพบ พร้อมระดับความมั่นใจ",
            "เพิ่มตัวเลือก drop_orphan_marks (ปิดเป็นค่าเริ่มต้น) สำหรับลบสระหรือวรรณยุกต์ที่ไม่มีพยัญชนะนำ",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.0",
          date: "2026-12-09",
          items: [
            "รุ่นแรกของ crate thai-tidy: ซ่อมข้อความภาษาไทยที่เก็บลำดับรหัส Unicode ผิดพลาด (เช่น เ+เ → แ, วรรณยุกต์สลับที่กับสระบน-ล่าง, สระอำแยกส่วน, อักขระล่องหน, และรหัส PDF เก่า)",
            "รองรับการจัดรูปแบบงานเขียน (ไม้ยมก, จุดไข่ปลา, เครื่องหมายคำพูด, ตัวเลขไทย-อารบิก) และโหมดท่อน (normalize_pieces) สำหรับข้อความที่มีแท็ก",
            "รองรับ no_std + alloc และเขียนชุดทดสอบครอบคลุมทั้ง unit tests, exhaustive tests และ property tests",
          ],
        },
      ],
    },
  },
  en: {
    tagline: "Fix broken Thai Unicode order and tidy writing style — 100% in-browser",
    tabs: { playground: "Playground", usage: "How to use", changelog: "Changelog" },
    inputTitle: "Text to check",
    run: "Check",
    fixAll: "Fix all",
    undo: "Undo",
    sample: "Sample",
    stressSample: "355 KB",
    stressSampleTitle: "Load ~355 KB multi-genre Public Domain Thai stress test (25% compound faults) and scan live",
    stressLoaded: "Loaded ~355 KB stress test and scanned",
    open: "Open",
    copy: "Copy",
    save: "Save",
    paste: "Paste",
    clear: "Clear",
    pasted: "Pasted and checked",
    pasteBlocked: "The browser blocked clipboard access. Press Ctrl+V in the text box instead.",
    pasteEmpty: "The clipboard holds no text",
    privateNote: "Runs 100% locally in your browser. Your text never leaves this device.",
    count: (c, l) => `${c.toLocaleString()} chars · ${l.toLocaleString()} lines`,
    settings: "Check settings",
    preset: "Preset",
    presetInfoTitle: "About presets",
    presetModified: (n) => `${n} edited`,
    presetReset: "Reset",
    presets: {
      novel: "Novel novel()",
      subtitle: "Subtitles subtitle()",
      new: "Default new()",
      encoding: "Encoding only encoding_only()",
    },
    presetDesc: {
      novel: "For Thai fiction manuscripts: encoding fixes, invisible chars, space cleanup, spaced ๆ, ellipsis (…), curly quotes (“ ”) with tight inner spacing, and space before AM/PM (digits untouched).",
      subtitle: "For subtitles (line by line): encoding fixes, invisible chars, space cleanup, trim trailing spaces, spaced ๆ, and space before AM/PM (ellipses, quotes, and digits untouched).",
      new: "Crate default: encoding + old PDF fixes, Royal Institute spacing for ๆ, and space before AM/PM only.",
      encoding: "Repairs Thai character order and old PDF codes only, leaving every writing-style choice untouched.",
    },
    findClear: "Clear search",
    findPh: "Search (search_key: แม่ also finds เเม่)",
    findNone: "none",
    findTitle: "Searches with search_key: แม่ also finds เเม่ typed wrong · Enter next · Shift+Enter previous · Esc clear",
    findIgnoreTones: "Ignore tones",
    findIgnoreTonesTip: "Ignore Thai tone marks (่ ้ ๊ ๋), e.g. แมนำ finds แม่น้ำ",
    zoomTitle: ["Small text", "Medium text", "Large text"],
    took: (ms) =>
      ms < 1000
        ? `checked in ${ms.toFixed(ms < 10 ? 1 : 0)} ms`
        : `checked in ${(ms / 1000).toFixed(2)} s`,
    resultTitle: "Results",
    showCp: "Unicode codes",
    next: "Next",
    emptyStart: "Paste text on the left, or click Sample, then press Check",
    clean: "Nothing to fix. This text is already clean.",
    all: "All",
    lv: ["Fixed, certain", "Fixed, check", "Not fixed"],
    was: "before",
    now: "after",
    where: (l, c) => `line ${l} · char ${c}`,
    fixOne: "Fix this",
    look: "Show",
    remove: "remove",
    lookSelf: "look yourself",
    more: (n) => `Show ${n} more`,
    fixedAll: (n) => `Fixed ${n} points`,
    fixedOne: "Fixed, checked again",
    copied: "Copied",
    undone: "Undone",
    loadFailed: "Could not load the WebAssembly checker",
    footer:
      "This page knows no file tags: in ASS or SRT subtitles it also checks tags and timings. A real program hides its tags before calling normalize_pieces.",
    opt: {
      fix_pdf_codes: "Old PDF codes back to Thai",
      remove_invisible: "Remove invisible characters",
      drop_orphan_marks: "Remove marks with no consonant",
      unify_spaces: "Odd spaces made plain",
      collapse_spaces: "Repeated spaces made one",
      trim_trailing_spaces: "Trim spaces at line ends",
      paiyan_spacing: "Royal Institute spacing for ฯ and ฯลฯ",
      tight_quotes: "No spaces just inside quotes",
      quote_scope: "Quotes pair across lines",
      spaced_dots: "Read . . . as an ellipsis",
      space_before_am_pm: "Space before AM or PM",
      allow_placeholder_base: "Allow placeholder bases (-่ / –ั / &nbsp;ั)",
      collapse_repeated_leading_vowels: "Collapse repeated leading vowels (แแ / โโ / ไไ / ใใ)",
      yamok: "Mai yamok (ๆ)",
      ellipsis: "Ellipsis (…)",
      quotes: "Quotation marks (“ ”)",
      digits: "Digits (0–9 / ๐–๙)",
    },
    optTip: {
      trim_trailing_spaces: "Remove spaces, tabs and odd spaces at line ends, e.g. ก ข  ⏎ → ก ข⏎",
      paiyan_spacing: "Royal Institute spacing for ฯลฯ and ฯ; ฯพณฯ is left alone",
      allow_placeholder_base: "Treat -, –, ◌, and &nbsp; before a Thai mark as a valid grammatical placeholder instead of OrphanMark",
      collapse_repeated_leading_vowels: "Collapse repeated identical leading vowels (แแ→แ, โโ→โ, ไไ→ไ, ใใ→ใ) to one; mixed vowels like เแ are untouched",
    },
    choice: {
      yamok: ["Leave alone", "Royal Institute spacing"],
      ellipsis: ["Leave alone", "… one character", "... three dots"],
      quotes: ["Leave alone", "Curly “ ”", "Straight \" \""],
      digits: ["Leave alone", "Arabic", "Thai"],
    },
    why: {
      DoubleSaraE: "Two sara e (เเ) typed for sara ae (แ). It looks the same, but search and word breaking fail",
      Reordered: "Marks on one consonant in the wrong order. It looks the same, but search fails and some fonts draw them on top of each other",
      DuplicateMark: "The same mark typed twice on one consonant (or a nikhahit on top of sara am)",
      ConflictingMarks: "Two tone marks, or two upper vowels, compete for one place. The one typed last is kept. This is a guess, check it",
      TagMoved: "A syllable cut by a tag moved into one piece. Check the tag here",
      OrphanMark: "A vowel or tone mark with no consonant in front. Screens often hide it, but it shows up in print or in other programs. It cannot be fixed safely; turn on “Remove marks with no consonant” to remove it",
      OrphanMarkRemoved: "Removed a vowel or tone mark with no consonant in front. It may have belonged to a lost letter, check it",
      RepeatedLeadingVowel: "A leading vowel typed twice (โโ ใใ ไไ แแ). Probably a typo, but some words mean it, look yourself",
      RepeatedLeadingVowelCollapsed: "Collapsed repeated identical leading vowels (แแ โโ ไไ ใใ) down to one; check the word",
      MixedLeadingVowels: "Two different leading vowels sit next to each other (such as เแ, ไแ, โแ, แเ), which cannot occur in Thai and cannot be guessed safely; left as typed",
      ImpossibleMarks: "Marks that cannot sit together on one consonant, left as typed",
      SaraAmComposed: "Nikhahit plus sara aa (ํ + า) joined into one sara am (ำ)",
      SaraAaForLakkhangyao: "Sara aa (า) typed after ฤ or ฦ instead of lakkhangyao (ๅ), e.g. ฤาษี → ฤๅษี",
      InvisibleRemoved: "Removed an invisible character picked up when copying from the web or a PDF",
      Space: "An odd space (a no-break space, for instance) made plain, or repeated spaces made one",
      TrailingSpace: "Removed spaces at a line end",
      YamokSpacing: "Mai yamok (ๆ) spaced the Royal Institute way, with a space on both sides",
      PaiyanSpacing: "Changed spacing around ฯ or ฯลฯ",
      Ellipsis: "Ellipsis written the chosen way",
      Quote: "Quotation mark changed to the chosen style, or turned to face the right way",
      QuoteSpacing: "Removed a space just inside quotation marks",
      Digit: "Digit changed to the chosen kind",
      AmPmSpace: "A space put between a time and AM or PM",
      PdfCode: "An old PDF font code (Windows U+F700 to U+F71A, or Mac U+F884 to U+F89E) turned back into the Thai letter it stands for",
    },
    usage: {
      title: "Use thai-tidy in your project",
      subtitle: "The Rust and JavaScript snippets below update live from your current Playground settings.",
      liveNote: "Matches your active preset and option toggles",
      rustInstall: "Install with Cargo (crates.io)",
      rustCode: "Rust snippet (generated from current settings)",
      npmTitle: "JavaScript / TypeScript (WebAssembly)",
      npmBadge: "Available in bindings/npm/",
      npmNote: "Compiled from the exact same Rust crate; runs in Node.js and browsers (not yet published to npm).",
      copyCode: "Copy snippet",
    },
    changelog: {
      title: "Changelog",
      subtitle: "Detailed release notes across every thai-tidy crate and web playground version",
      filterAll: "All",
      filterWeb: "Web",
      filterCrate: "Crate (Rust)",
      entries: [
        {
          kind: "web",
          version: "web 2.0.1",
          date: "2026-12-18",
          badge: "Latest",
          items: [
            "Added an “Ignore tones” (ignore_tonemarks) toggle button in the search bar powered by the new WASM find_with export",
            "Supports crate 0.3.4 labels MixedLeadingVowels and SaraAaForLakkhangyao (ฤา→ฤๅ / ฦา→ฦๅ), plus default-on paiyan and AM/PM space-insensitive search",
          ],
        },
        {
          kind: "crate",
          version: "crate 0.3.4",
          date: "2026-12-18",
          items: [
            "Lower vowels (ุ, ู) paired with phinthu (ฺ) on one consonant are now reported as ImpossibleMarks without reordering",
            "Added FixKind::MixedLeadingVowels (Unfixed) to flag adjacent different leading vowels (เแ, ไแ, โแ, แเ) without guessing",
            "Expanded SearchOptions in Rust and bindings/npm: ignore_paiyan_spaces and ignore_am_pm_spaces (on by default), plus ignore_tonemarks (off by default, toggleable in the web search bar)",
            "Repairs ฤา → ฤๅ and ฦา → ฦๅ (FixKind::SaraAaForLakkhangyao, Level::Sure, always on including search)",
          ],
        },
        {
          kind: "crate",
          version: "crate 0.3.3",
          date: "2026-12-17",
          items: [
            "Upgraded find_all_with to linear-time KMP O(N + M) search",
            "Added allow_placeholder_base option to accept -, –, ◌, and &nbsp; before Thai marks in grammar notes and web tables (off by default)",
            "Added collapse_repeated_leading_vowels option (Level::Check) to collapse repeated identical leading vowels (แแ/โโ/ไไ/ใใ, including เเแ/แเเ/เเเเ -> แ) down to one (on in new/novel/subtitle)",
            "Brought bindings/npm to full Rust parity (searchKeyWith, findAllWith, applyChange, applyChangeToPieces, build.mjs --check) and added a live 355 KB stress-test button in demo/web",
          ],
        },
        {
          kind: "web",
          version: "Web v2.0.0",
          date: "2026-12-16",
          badge: "New UI",
          items: [
            "Rebuilt the playground with React 19 + Vite 6 + TypeScript + Tailwind CSS v4 and Lucide icons in a teal-and-ocean palette with full mobile support",
            "Added top navigation tabs: Playground, How to use (live Rust/JS snippets matching your selected options), and bilingual Changelog with Web/Crate filter",
            "Enhanced playground ergonomics: grouped toolbar (Sample · Paste/Copy · Open/Save), tactile Check button with fast scan sweep, A-/A/A+ font scaling on both editor and results, and sticky headers",
            "Enhanced settings panel: full-height option grid without inner scrolling, clickable ⓘ info popovers, modified-preset warning indicator, and one-click preset reset",
            "Still bundles the real crate WebAssembly into a single offline-ready demo/index.html with zero network calls",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.3.2",
          date: "2026-12-16",
          badge: "Latest",
          items: [
            "Fixed idempotence when a clock time with dotted AM/PM meets an ellipsis (10:30a.m... → 10:30 a.m… on the first pass)",
            "Fixed idempotence and digit preservation when a spaced-dot ellipsis precedes a clock time (. . .10:30PM → ...10:30 PM, Arabic digits preserved even with Digits::Thai)",
            "Fixed normalize_pieces_changes and Change::apply_to_pieces so non-moving edits (PaiyanSpacing, AmPmSpace, TrailingSpace, Level::Unfixed) keep every piece intact without false TagMoved warnings",
            "Embedded English and Thai guides on docs.rs (guide / guide_th) and enabled doc_cfg for feature badges",
            "Added #[must_use] on public pure functions, skipped allocation for ImpossibleMarks on the fast path, hardened WebAssembly FFI boundaries, expanded property tests and npm parity checks, and added a justfile",
          ],
        },
        {
          kind: "web",
          version: "Web v0.1.5",
          date: "2026-12-09",
          items: [
            "Added switches for the two new crate v0.3.0 options (trim trailing spaces and Royal Institute paiyannoi spacing)",
            "Added bilingual labels for the three new report kinds (TrailingSpace, ImpossibleMarks, PaiyanSpacing)",
            "Kept the toolbar on a single row across all screen sizes",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.3.1",
          date: "2026-12-09",
          items: [
            "Impossible mark combinations (กิู ก่็ กำุ) are left verbatim with only FixKind::ImpossibleMarks (Level::Unfixed), no longer reordered",
            "An ellipsis (... or …) before a clock time is treated as a word boundary rather than a decimal point (…10:30PM and ...10:30PM stay stable while 1.5pm remains untouched)",
            "Shipped try-it page 0.1.5 catching up with 0.3.0 features",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.3.0",
          date: "2026-12-09",
          items: [
            "Added trim_trailing_spaces: removes trailing spaces, tabs, and odd spaces at line ends and text end (on in Options::subtitle(), FixKind::TrailingSpace)",
            "Added FixKind::ImpossibleMarks (Level::Unfixed): reports incompatible Thai mark combinations (กิู กิำ ก็่) without modifying text",
            "Added paiyan_spacing: Royal Institute spacing for ฯลฯ and ฯ while leaving ฯพณฯ untouched (off by default, FixKind::PaiyanSpacing)",
            "Added normalize_pieces_changes and Change::apply_to_pieces for per-point fixes on tagged lines",
            "Added the npm WebAssembly package in bindings/npm/ for JavaScript and TypeScript",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.2.0",
          date: "2026-12-09",
          items: [
            "First official crates.io release with automated CI and release workflow",
            "normalize_pieces: เเ split across a tag now emits TagMoved",
            "Time + AM/PM rules now validate real clock times (leaving 1000pm, 2026am, 1.5pm alone) and handle multiple spaces before AM/PM",
            "Mai yamok (ๆ) no longer adds extra spaces next to unpaired quotes on a line, and recognizes novel brackets (「」 『』 【】 《》 〈〉)",
            "Fixes for Unicode 15.1 arrow-ZWJ emoji, QuoteSpacing report spans with odd spaces, repeated leading vowel runs (โโโ), and PUA tone marks before consonants",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.7+hotfix.1",
          date: "2026-12-09",
          items: [
            "Fixed crate compilation when only the serde feature is enabled (it previously failed since 0.1.1 because serde lacked its alloc feature)",
            "No other behavioural changes",
          ],
        },
        {
          kind: "web",
          version: "Web v0.1.4",
          date: "2026-12-09",
          items: [
            "Added the space-before-AM/PM option switch matching crate v0.1.7",
            "Updated the try-it page to stay in sync with the latest options and report kinds",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.7",
          date: "2026-12-09",
          items: [
            "Added space_before_am_pm (on by default, configurable): inserts a space between a clock time and AM/PM (10:30PM → 10:30 PM)",
            "Times followed by AM/PM preserve Arabic digits (10:30 PM no longer converts to ๑๐:๓๐ PM)",
            "Unpaired quotes on a line are left as typed so multi-line dialogue no longer flips closing quotes into opening quotes",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.6",
          date: "2026-12-09",
          items: [
            "Added configurable search via search_key_with and find_all_with (SearchOptions), and ... now matches . . .",
            "An ellipsis split across a tag now emits a TagMoved warning",
            "Legacy PDF codes no longer leave loose tone marks after spaces; hardened CI checks",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.5",
          date: "2026-12-09",
          items: [
            "Added legacy PDF PUA codes from Mac fonts (U+F884 to U+F89E), completing all 54 Windows/Mac PDF codes under fix_pdf_codes",
            "Added corpus tests breaking tens of thousands of points in public-domain Thai poetry and everyday sentences and verifying exact recovery",
            "Added GitHub Actions CI running tests, clippy, MSRV, no_std builds, and demo bundle checks",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.4",
          date: "2026-12-09",
          items: [
            "Added spaced_dots option (off by default) to recognize spaced dots (. . .) as an ellipsis",
            "Added a practical guide for using thai-tidy with Word document runs",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.3",
          date: "2026-12-09",
          items: [
            "Added the subtitle preset Options::subtitle() tailored for line-by-line subtitle files",
            "Fixed two search edge cases and added a direct link to the try-it page in README",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.2",
          date: "2026-12-09",
          items: [
            "Added search_key and find_all so text typed with broken Unicode order (e.g. เเม่ vs แม่) is still matched accurately",
            "Added a live search box powered by search_key to the try-it page",
          ],
        },
        {
          kind: "web",
          version: "Web v0.1.1",
          date: "2026-12-09",
          items: [
            "Launched the first try-it web page (demo/index.html) bundling the real crate compiled to WebAssembly in a single HTML file",
            "Supported pasting text, inspecting each repair, and applying fixes one-by-one or all at once in the browser",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.1",
          date: "2026-12-09",
          items: [
            "Added normalize_changes returning proposed replacement text and confidence level for every detected issue",
            "Added drop_orphan_marks (off by default) for optional removal of stray marks without a base consonant",
          ],
        },
        {
          kind: "crate",
          version: "crate v0.1.0",
          date: "2026-12-09",
          items: [
            "Initial release of thai-tidy: repairs Thai text stored with wrong Unicode order (เ+เ → แ, swapped tone/vowel marks, decomposed sara am, invisible characters, and legacy PDF codes)",
            "Included style normalization (mai yamok, ellipses, quotation marks, Thai/Arabic digits) and tagged-piece normalization (normalize_pieces)",
            "Supported no_std + alloc with comprehensive unit, exhaustive, and property tests",
          ],
        },
      ],
    },
  },
};

export function guessLang(): Lang {
  const saved = localStorage.getItem("thai-tidy-lang");
  if (saved === "th" || saved === "en") return saved;
  const langs = navigator.languages?.length ? navigator.languages : [navigator.language || ""];
  if (langs.some((l) => /^th\b/i.test(l))) return "th";
  try {
    if (Intl.DateTimeFormat().resolvedOptions().timeZone === "Asia/Bangkok") return "th";
  } catch {
    // ignore
  }
  return "en";
}
