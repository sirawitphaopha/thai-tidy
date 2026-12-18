import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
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
} from "../index.mjs";

test("README main examples match the Rust crate", () => {
  assert.equal(normalize("เเม่"), "แม่");
  assert.equal(normalize("Hello น้ำ"), "Hello น้ำ");
  assert.equal(normalize("เด็กๆชอบ"), "เด็ก ๆ ชอบ");
  assert.equal(
    normalize('" ไปๆ มาๆ... "  เขาว่า', { preset: "novel" }),
    "“ไป ๆ มา ๆ…” เขาว่า",
  );
  assert.equal(normalize("น\u{0E33}\u{0E49}"), "น\u{0E49}\u{0E33}");
  assert.equal(normalize("ข\u{0E49}\u{0E35}"), "ข\u{0E35}\u{0E49}");
  assert.equal(normalize("น\u{0E49}\u{0E4D}\u{0E32}"), "น\u{0E49}\u{0E33}");
});

test("all four presets work", () => {
  assert.equal(normalize("เด็กๆ  \"ไป\"...", { preset: "encodingOnly" }), "เด็กๆ  \"ไป\"...");
  assert.equal(normalize("เด็กๆ  \"ไป\"...", { preset: "new" }), "เด็ก ๆ  \"ไป\"...");
  assert.equal(normalize("เด็กๆ  \"ไป\"...", { preset: "novel" }), "เด็ก ๆ “ไป”…");
  assert.equal(normalize("เด็กๆ  \"ไป\"...  \n", { preset: "subtitle" }), "เด็ก ๆ \"ไป\"...\n");
});

test("every option can be toggled on and off", () => {
  assert.equal(normalize("ก\u{F70A}", { fixPdfCodes: true }), "ก\u{0E48}");
  assert.equal(normalize("ก\u{F70A}", { fixPdfCodes: false }), "ก\u{F70A}");

  assert.equal(normalize("แม่\u{200B}น้ำ", { removeInvisible: true }), "แม่น้ำ");
  assert.equal(normalize("แม่\u{200B}น้ำ", { removeInvisible: false }), "แม่\u{200B}น้ำ");

  assert.equal(normalize("\u{0E34}กา", { dropOrphanMarks: true }), "กา");
  assert.equal(normalize("\u{0E34}กา", { dropOrphanMarks: false }), "\u{0E34}กา");

  assert.equal(normalize("แม่\u{00A0}น้ำ", { unifySpaces: true }), "แม่ น้ำ");
  assert.equal(normalize("แม่\u{00A0}น้ำ", { unifySpaces: false }), "แม่\u{00A0}น้ำ");

  assert.equal(normalize("ไป   กัน", { collapseSpaces: true }), "ไป กัน");
  assert.equal(normalize("ไป   กัน", { collapseSpaces: false }), "ไป   กัน");

  assert.equal(normalize("เด็กๆชอบ", { yamok: "spaced" }), "เด็ก ๆ ชอบ");
  assert.equal(normalize("เด็กๆชอบ", { yamok: "keep" }), "เด็กๆชอบ");

  assert.equal(normalize("รอ...", { ellipsis: "char" }), "รอ…");
  assert.equal(normalize("รอ…", { ellipsis: "dots" }), "รอ...");
  assert.equal(normalize("รอ...", { ellipsis: "keep" }), "รอ...");

  assert.equal(normalize("รอ. . .", { spacedDots: true }), "รอ...");
  assert.equal(normalize("รอ. . .", { spacedDots: false }), "รอ. . .");

  assert.equal(normalize('"ไป"', { quotes: "curly" }), "“ไป”");
  assert.equal(normalize("“ไป”", { quotes: "straight" }), '"ไป"');
  assert.equal(normalize('"ไป"', { quotes: "keep" }), '"ไป"');

  assert.equal(normalize('" ไป "', { tightQuotes: true }), '"ไป"');
  assert.equal(normalize('" ไป "', { tightQuotes: false }), '" ไป "');

  assert.equal(
    normalize('"ไป\nมา"', { quotes: "curly", quoteScope: "text" }),
    "“ไป\nมา”",
  );
  assert.equal(
    normalize('"ไป\nมา"', { quotes: "curly", quoteScope: "line" }),
    '"ไป\nมา"',
  );

  assert.equal(normalize("ตอนที่ ๑๒", { digits: "arabic" }), "ตอนที่ 12");
  assert.equal(normalize("ตอนที่ 12", { digits: "thai" }), "ตอนที่ ๑๒");
  assert.equal(normalize("ตอนที่ 12", { digits: "keep" }), "ตอนที่ 12");

  assert.equal(normalize("10:30PM", { spaceBeforeAmPm: true }), "10:30 PM");
  assert.equal(normalize("10:30PM", { spaceBeforeAmPm: false }), "10:30PM");

  assert.equal(normalize("ไป  \n", { trimTrailingSpaces: true }), "ไป\n");
  assert.equal(normalize("ไป  \n", { trimTrailingSpaces: false }), "ไป  \n");

  assert.equal(normalize("ขนมฯลฯมากมาย", { paiyanSpacing: true }), "ขนม ฯลฯ มากมาย");
  assert.equal(normalize("ขนมฯลฯมากมาย", { paiyanSpacing: false }), "ขนมฯลฯมากมาย");
});

test("normalizeReport and normalizeChanges return structured results", () => {
  const rep = normalizeReport("เเม\u{0E48}\u{0E49}", { preset: "encodingOnly" });
  assert.equal(rep.fixed, "แม\u{0E49}");
  assert.equal(rep.fixes.length, 2);
  assert.equal(rep.fixes[0].kind, "DoubleSaraE");
  assert.equal(rep.fixes[0].level, "sure");
  assert.equal(rep.fixes[1].kind, "ConflictingMarks");
  assert.equal(rep.fixes[1].level, "check");

  const ch = normalizeChanges("เเม่กับลูกๆ", { preset: "new" });
  assert.equal(ch.fixed, "แม่กับลูก ๆ");
  assert.equal(ch.changes.length, 2);
  assert.equal(ch.changes[0].replacement, "แ");
  assert.equal(ch.changes[1].replacement, " ๆ");

  // Impossible mark combinations are left as typed and reported as unfixed.
  const bad = "ก\u{0E34}\u{0E39}"; // กิู
  const imp = normalizeChanges(bad, { preset: "encodingOnly" });
  assert.equal(imp.fixed, bad);
  assert.equal(imp.changes.length, 1);
  assert.equal(imp.changes[0].level, "unfixed");
  assert.equal(imp.changes[0].replacement, bad);
  assert.deepEqual(
    imp.changes[0].fixes.map((f) => f.kind),
    ["ImpossibleMarks"],
  );

  // Sara aa after ฤ/ฦ is repaired to lakkhangyao (always on, level sure).
  const lak = normalizeReport("ฤาษี", { preset: "encodingOnly" });
  assert.equal(lak.fixed, "ฤๅษี");
  assert.equal(lak.fixes.length, 1);
  assert.equal(lak.fixes[0].kind, "SaraAaForLakkhangyao");
  assert.equal(lak.fixes[0].level, "sure");
});

test("searchKey and findAll match wrongly typed Thai", () => {
  assert.equal(searchKey("เเม่"), searchKey("แม่"));
  assert.equal(searchKey("ตอนที่ ๑๒"), searchKey("ตอนที่ 12"));

  const text = "ดูแลเเม่ แล้วพาแม่ไปเที่ยว";
  const hits = findAll(text, "แม่");
  assert.equal(hits.length, 2);
  assert.deepEqual(
    hits.map((h) => text.slice(h.start, h.end)),
    ["เเม่", "แม่"],
  );
});

test("searchKeyWith and findAllWith respect SearchOptions", () => {
  assert.notEqual(
    searchKeyWith("ตอนที่ ๑๒", { sameDigits: false }),
    searchKeyWith("ตอนที่ 12", { sameDigits: false }),
  );
  assert.notEqual(
    searchKeyWith("“ไป”", { sameQuotes: false }),
    searchKeyWith('"ไป"', { sameQuotes: false }),
  );
  assert.notEqual(
    searchKeyWith("เด็ก ๆ", { ignoreYamokSpaces: false }),
    searchKeyWith("เด็กๆ", { ignoreYamokSpaces: false }),
  );

  const text = "Shin GODZILLA, shin godzilla";
  const exact = findAllWith(text, "shin", { ignoreCase: false });
  assert.deepEqual(
    exact.map((h) => text.slice(h.start, h.end)),
    ["shin"],
  );

  // Custom repairs inside SearchOptions
  assert.notEqual(
    searchKeyWith("ไป. . .", { repairs: { preset: "encodingOnly" } }),
    searchKeyWith("ไป...", { repairs: { preset: "encodingOnly" } }),
  );

  // 8.2 & 8.8: paiyan spaces & AM/PM spaces (default on), ignoreTonemarks (default off)
  assert.equal(searchKey("ขนมฯลฯมากมาย"), searchKey("ขนม ฯลฯ มากมาย"));
  assert.notEqual(
    searchKeyWith("ขนมฯลฯมากมาย", { ignorePaiyanSpaces: false }),
    searchKeyWith("ขนม ฯลฯ มากมาย", { ignorePaiyanSpaces: false }),
  );
  assert.equal(searchKey("10:30PM"), searchKey("10:30 PM"));
  assert.notEqual(
    searchKeyWith("10:30PM", { ignoreAmPmSpaces: false }),
    searchKeyWith("10:30 PM", { ignoreAmPmSpaces: false }),
  );
  assert.notEqual(searchKey("ว่ากล่าว"), searchKey("วากล่าว"));
  assert.equal(
    searchKeyWith("ว่ากล่าว", { ignoreTonemarks: true }),
    searchKeyWith("วากล่าว", { ignoreTonemarks: true }),
  );
  const river = "วันนี้แม่น้ำใสมาก";
  const rhits = findAllWith(river, "แมนำ", { ignoreTonemarks: true });
  assert.deepEqual(
    rhits.map((h) => river.slice(h.start, h.end)),
    ["แม่น้ำ"],
  );
});

test("applyChange and applyChangeToPieces match Rust Change helpers", () => {
  const text = "🙂 เเม่กับลูกๆ";
  const { fixed, changes } = normalizeChanges(text, { preset: "new" });
  let rebuilt = text;
  for (let i = changes.length - 1; i >= 0; i--) {
    rebuilt = applyChange(rebuilt, changes[i]);
  }
  assert.equal(rebuilt, fixed);

  // Unfixed changes leave text unchanged
  const bad = "ก\u{0E34}\u{0E39}";
  const imp = normalizeChanges(bad, { preset: "encodingOnly" });
  assert.equal(applyChange(bad, imp.changes[0]), bad);

  // Per-piece apply (including cross-piece DoubleSaraE -> TagMoved and emoji)
  const pieces = ["🙂 เ", "เม่", "เด็กๆ"];
  const pc = normalizePiecesChanges(pieces, { preset: "new" });
  let rebuiltPieces = pieces.slice();
  for (let i = pc.changes.length - 1; i >= 0; i--) {
    rebuiltPieces = applyChangeToPieces(rebuiltPieces, pc.changes[i]);
  }
  assert.deepEqual(rebuiltPieces, pc.pieces);

  // Unfixed piece change returns a copy unchanged
  const badPieces = ["ก\u{0E34}\u{0E39}", "ข"];
  const impPieces = normalizePiecesChanges(badPieces, { preset: "encodingOnly" });
  const afterUnfixed = applyChangeToPieces(badPieces, impPieces.changes[0]);
  assert.deepEqual(afterUnfixed, badPieces);
  assert.notEqual(afterUnfixed, badPieces);
});

test("positions are JavaScript UTF-16 units with non-BMP and ZWJ emoji", () => {
  const withSmiley = "🙂 ดูแลเเม่";
  const hits1 = findAll(withSmiley, "แม่");
  assert.equal(hits1.length, 1);
  assert.equal(withSmiley.slice(hits1[0].start, hits1[0].end), "เเม่");

  const withFamily = "👨‍👩‍👧 ดูแลเเม่";
  const hits2 = findAll(withFamily, "แม่");
  assert.equal(hits2.length, 1);
  assert.equal(withFamily.slice(hits2[0].start, hits2[0].end), "เเม่");

  const rep1 = normalizeReport(withSmiley, { preset: "encodingOnly" });
  assert.equal(rep1.fixes.length, 1);
  assert.equal(
    withSmiley.slice(rep1.fixes[0].index, rep1.fixes[0].index + rep1.fixes[0].length),
    "เเ",
  );

  const rep2 = normalizeReport(withFamily, { preset: "encodingOnly" });
  assert.equal(rep2.fixes.length, 1);
  assert.equal(
    withFamily.slice(rep2.fixes[0].index, rep2.fixes[0].index + rep2.fixes[0].length),
    "เเ",
  );

  const ch = normalizeChanges(withFamily, { preset: "encodingOnly" });
  assert.equal(ch.changes.length, 1);
  assert.equal(
    withFamily.slice(ch.changes[0].index, ch.changes[0].index + ch.changes[0].length),
    "เเ",
  );
  assert.equal(ch.changes[0].replacement, "แ");
});

test("normalizePieces and normalizePiecesChanges match the crate", () => {
  const res = normalizePieces(["เด็กๆ", "เเม่", "ข\u{0E49}\u{0E35}"], { preset: "new" });
  assert.deepEqual(res.pieces, ["เด็ก ๆ ", "แม่", "ข\u{0E35}\u{0E49}"]);
  assert.deepEqual(
    res.fixes.map((f) => f.piece),
    [0, 1, 2],
  );
  assert.equal(res.fixes[1].pieceIndex, 0);

  // DoubleSaraE split across a tag emits TagMoved
  const split = normalizePieces(["เ", "เม่"], { preset: "new" });
  assert.deepEqual(split.pieces, ["แ", "ม่"]);
  assert.ok(split.fixes.some((f) => f.kind === "TagMoved" && f.level === "check"));

  // Per-point changes on pieces with emoji before the fix
  const tagged = ["🙂 เด็กๆ", "👨‍👩‍👧 เเม่"];
  const pc = normalizePiecesChanges(tagged, { preset: "new" });
  assert.deepEqual(pc.pieces, ["🙂 เด็ก ๆ ", "👨‍👩‍👧 แม่"]);
  assert.equal(pc.changes.length, 2);
  assert.equal(pc.changes[1].piece, 1);
  assert.equal(
    tagged[1].slice(pc.changes[1].pieceIndex, pc.changes[1].pieceIndex + pc.changes[1].length),
    "เเ",
  );
  assert.equal(pc.changes[1].replacement, "แ");
});

test("npm wrapper, TypeScript types, and WASM bridge cover every crate Option and FixKind", () => {
  const here = dirname(fileURLToPath(import.meta.url));
  const pkgRoot = join(here, "..");
  const repoRoot = join(pkgRoot, "..", "..");
  const read = (p) => readFileSync(p, "utf8").replaceAll("\r\n", "\n");
  const toCamel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

  const reportSrc = read(join(repoRoot, "src", "report.rs"));
  const fixKindBlock = reportSrc.match(/pub enum FixKind \{([\s\S]*?)\n\}/);
  assert.ok(fixKindBlock, "FixKind enum not found in src/report.rs");
  const crateKinds = [...fixKindBlock[1].matchAll(/^\s+([A-Z][A-Za-z0-9]+),/gm)].map((m) => m[1]);

  const optionsSrc = read(join(repoRoot, "src", "options.rs"));
  const optionsBlock = optionsSrc.match(/pub struct Options \{([\s\S]*?)\n\}/);
  assert.ok(optionsBlock, "Options struct not found in src/options.rs");
  const crateOpts = [...optionsBlock[1].matchAll(/^\s+pub\s+([a-z_]+)\s*:/gm)].map((m) => m[1]);

  const dts = read(join(pkgRoot, "index.d.ts"));
  const dtsKindsBlock = dts.match(/export type FixKind =([\s\S]*?);/);
  assert.ok(dtsKindsBlock, "FixKind union not found in index.d.ts");
  const dtsKinds = [...dtsKindsBlock[1].matchAll(/"([A-Z][A-Za-z0-9]+)"/g)].map((m) => m[1]);
  assert.deepEqual(dtsKinds, crateKinds, "index.d.ts FixKind out of sync with src/report.rs");

  const dtsOptsBlock = dts.match(/export interface Options \{([\s\S]*?)\n\}/);
  assert.ok(dtsOptsBlock, "Options interface not found in index.d.ts");
  const dtsOpts = new Set([...dtsOptsBlock[1].matchAll(/^\s+([a-zA-Z0-9]+)\?:/gm)].map((m) => m[1]));

  const mjs = read(join(pkgRoot, "index.mjs"));
  const bridge = read(join(pkgRoot, "src", "lib.rs"));

  for (const snake of crateOpts) {
    const camel = toCamel(snake);
    assert.ok(dtsOpts.has(camel), `index.d.ts Options missing ${camel} (from Options::${snake})`);
    assert.ok(mjs.includes(`opts.${camel}`), `index.mjs packOptions missing opts.${camel}`);
    assert.ok(bridge.includes(`o.${snake}`), `bindings/npm/src/lib.rs flags() missing o.${snake}`);
    assert.ok(bridge.includes(`.${snake}(`), `bindings/npm/src/lib.rs options() missing .${snake}(...)`);
  }
});
