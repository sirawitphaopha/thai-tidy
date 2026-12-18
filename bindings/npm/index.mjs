import { WASM_BASE64 } from "./dist/wasm.mjs";

function decodeBase64(b64) {
  if (typeof Buffer !== "undefined") {
    return Uint8Array.from(Buffer.from(b64, "base64"));
  }
  const raw = atob(b64);
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) {
    bytes[i] = raw.charCodeAt(i);
  }
  return bytes;
}

const { instance } = await WebAssembly.instantiate(decodeBase64(WASM_BASE64));
const wasm = instance.exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

const PRESETS = {
  new: 0,
  novel: 1,
  subtitle: 2,
  encodingOnly: 3,
};

function setBit(flags, bit, value) {
  if (value === undefined) return flags;
  return value ? (flags | (1 << bit)) >>> 0 : (flags & ~(1 << bit)) >>> 0;
}

function setTwoBits(flags, shift, value) {
  if (value === undefined) return flags;
  return ((flags & ~(3 << shift)) | ((value & 3) << shift)) >>> 0;
}

function packOptions(opts) {
  const presetId =
    opts && opts.preset !== undefined ? (PRESETS[opts.preset] ?? 0) : 0;
  let flags = wasm.preset_flags(presetId) >>> 0;
  if (!opts) return flags;

  flags = setBit(flags, 0, opts.fixPdfCodes);
  flags = setBit(flags, 1, opts.removeInvisible);
  flags = setBit(flags, 2, opts.dropOrphanMarks);
  flags = setBit(flags, 3, opts.unifySpaces);
  flags = setBit(flags, 4, opts.collapseSpaces);
  flags = setBit(flags, 5, opts.tightQuotes);
  if (opts.quoteScope !== undefined) {
    flags = setBit(flags, 6, opts.quoteScope === "text");
  }
  flags = setBit(flags, 7, opts.spacedDots);
  if (opts.yamok !== undefined) {
    flags = setTwoBits(flags, 8, opts.yamok === "spaced" ? 1 : 0);
  }
  if (opts.ellipsis !== undefined) {
    const v =
      opts.ellipsis === "char" ? 1 : opts.ellipsis === "dots" ? 2 : 0;
    flags = setTwoBits(flags, 10, v);
  }
  if (opts.quotes !== undefined) {
    const v =
      opts.quotes === "curly" ? 1 : opts.quotes === "straight" ? 2 : 0;
    flags = setTwoBits(flags, 12, v);
  }
  if (opts.digits !== undefined) {
    const v =
      opts.digits === "arabic" ? 1 : opts.digits === "thai" ? 2 : 0;
    flags = setTwoBits(flags, 14, v);
  }
  flags = setBit(flags, 16, opts.spaceBeforeAmPm);
  flags = setBit(flags, 17, opts.trimTrailingSpaces);
  flags = setBit(flags, 18, opts.paiyanSpacing);
  flags = setBit(flags, 19, opts.allowPlaceholderBase);
  flags = setBit(flags, 20, opts.collapseRepeatedLeadingVowels);
  return flags >>> 0;
}

function packSearchOptions(sopts) {
  let repairsFlags = wasm.default_search_repairs_flags() >>> 0;
  let sFlags = wasm.default_search_flags() >>> 0;
  if (!sopts) return { repairsFlags, sFlags };

  if (sopts.repairs !== undefined) {
    repairsFlags = packOptions(sopts.repairs);
  }
  sFlags = setBit(sFlags, 0, sopts.sameQuotes);
  sFlags = setBit(sFlags, 1, sopts.sameDigits);
  sFlags = setBit(sFlags, 2, sopts.ignoreCase);
  sFlags = setBit(sFlags, 3, sopts.ignoreYamokSpaces);
  sFlags = setBit(sFlags, 4, sopts.ignorePaiyanSpaces);
  sFlags = setBit(sFlags, 5, sopts.ignoreAmPmSpaces);
  sFlags = setBit(sFlags, 6, sopts.ignoreTonemarks);
  return { repairsFlags: repairsFlags >>> 0, sFlags: sFlags >>> 0 };
}

function buildByteToUtf16(text) {
  const map = new Map();
  let bytePos = 0;
  let utf16Pos = 0;
  for (const ch of text) {
    map.set(bytePos, utf16Pos);
    const cp = ch.codePointAt(0);
    bytePos += cp <= 0x7f ? 1 : cp <= 0x7ff ? 2 : cp <= 0xffff ? 3 : 4;
    utf16Pos += ch.length;
  }
  map.set(bytePos, utf16Pos);
  return map;
}

function mapFix(raw, joinedMap, pieceMaps) {
  const index = joinedMap.get(raw.byteIndex) ?? 0;
  const end = joinedMap.get(raw.byteIndex + raw.byteLen) ?? index;
  const pMap = pieceMaps ? pieceMaps[raw.piece] : joinedMap;
  const pieceIndex = pMap ? (pMap.get(raw.pieceByteIndex) ?? 0) : index;
  return {
    kind: raw.kind,
    level: raw.level,
    index,
    length: end - index,
    byteIndex: raw.byteIndex,
    byteLen: raw.byteLen,
    piece: raw.piece,
    pieceIndex,
    pieceByteIndex: raw.pieceByteIndex,
  };
}

function mapChange(raw, joinedMap, pieceMaps) {
  const index = joinedMap.get(raw.byteIndex) ?? 0;
  const end = joinedMap.get(raw.byteIndex + raw.byteLen) ?? index;
  const pMap = pieceMaps ? pieceMaps[raw.piece] : joinedMap;
  const pieceIndex = pMap ? (pMap.get(raw.pieceByteIndex) ?? 0) : index;
  return {
    index,
    length: end - index,
    byteIndex: raw.byteIndex,
    byteLen: raw.byteLen,
    piece: raw.piece,
    pieceIndex,
    pieceByteIndex: raw.pieceByteIndex,
    level: raw.level,
    replacement: raw.replacement,
    fixes: raw.fixes.map((f) => mapFix(f, joinedMap, pieceMaps)),
  };
}

function writeString(text) {
  const bytes = encoder.encode(text);
  const ptr = wasm.input_buffer(bytes.length);
  new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  return bytes.length;
}

function writePieces(pieces) {
  const encoded = pieces.map((p) => encoder.encode(p));
  let total = 4;
  for (const b of encoded) total += 4 + b.length;
  const ptr = wasm.input_buffer(total);
  const buf = new Uint8Array(wasm.memory.buffer, ptr, total);
  const view = new DataView(wasm.memory.buffer, ptr, total);
  view.setUint32(0, encoded.length, true);
  let off = 4;
  for (const b of encoded) {
    view.setUint32(off, b.length, true);
    off += 4;
    buf.set(b, off);
    off += b.length;
  }
  return total;
}

function readOutput(len) {
  const ptr = wasm.output_ptr();
  return decoder.decode(new Uint8Array(wasm.memory.buffer, ptr, len));
}

export function normalize(text, options) {
  const len = writeString(text);
  const outLen = wasm.normalize_wasm(len, packOptions(options));
  return readOutput(outLen);
}

export function normalizeReport(text, options) {
  const len = writeString(text);
  const outLen = wasm.normalize_report_wasm(len, packOptions(options));
  const raw = JSON.parse(readOutput(outLen));
  const map = buildByteToUtf16(text);
  return {
    fixed: raw.fixed,
    fixes: raw.fixes.map((f) => mapFix(f, map, null)),
  };
}

export function normalizeChanges(text, options) {
  const len = writeString(text);
  const outLen = wasm.normalize_changes_wasm(len, packOptions(options));
  const raw = JSON.parse(readOutput(outLen));
  const map = buildByteToUtf16(text);
  return {
    fixed: raw.fixed,
    changes: raw.changes.map((c) => mapChange(c, map, null)),
  };
}

export function normalizePieces(pieces, options) {
  const len = writePieces(pieces);
  const outLen = wasm.normalize_pieces_wasm(len, packOptions(options));
  const raw = JSON.parse(readOutput(outLen));
  const joinedMap = buildByteToUtf16(pieces.join(""));
  const pieceMaps = pieces.map(buildByteToUtf16);
  return {
    pieces: raw.pieces,
    fixes: raw.fixes.map((f) => mapFix(f, joinedMap, pieceMaps)),
  };
}

export function normalizePiecesChanges(pieces, options) {
  const len = writePieces(pieces);
  const outLen = wasm.normalize_pieces_changes_wasm(len, packOptions(options));
  const raw = JSON.parse(readOutput(outLen));
  const joinedMap = buildByteToUtf16(pieces.join(""));
  const pieceMaps = pieces.map(buildByteToUtf16);
  return {
    pieces: raw.pieces,
    changes: raw.changes.map((c) => mapChange(c, joinedMap, pieceMaps)),
  };
}

export function searchKey(text) {
  const len = writeString(text);
  const outLen = wasm.search_key_wasm(len);
  return readOutput(outLen);
}

export function searchKeyWith(text, searchOptions) {
  const len = writeString(text);
  const { repairsFlags, sFlags } = packSearchOptions(searchOptions);
  const outLen = wasm.search_key_with_wasm(len, repairsFlags, sFlags);
  return readOutput(outLen);
}

function writeHaystackNeedle(haystack, needle) {
  const hBytes = encoder.encode(haystack);
  const nBytes = encoder.encode(needle);
  const ptr = wasm.input_buffer(hBytes.length + nBytes.length);
  const mem = new Uint8Array(wasm.memory.buffer, ptr, hBytes.length + nBytes.length);
  mem.set(hBytes, 0);
  mem.set(nBytes, hBytes.length);
  return { hLen: hBytes.length, nLen: nBytes.length };
}

function mapMatches(haystack, outLen) {
  const raw = JSON.parse(readOutput(outLen));
  const map = buildByteToUtf16(haystack);
  return raw.map((r) => ({
    start: map.get(r.byteStart) ?? 0,
    end: map.get(r.byteEnd) ?? 0,
    byteStart: r.byteStart,
    byteEnd: r.byteEnd,
  }));
}

export function findAll(haystack, needle) {
  const { hLen, nLen } = writeHaystackNeedle(haystack, needle);
  const outLen = wasm.find_all_wasm(hLen, nLen);
  return mapMatches(haystack, outLen);
}

export function findAllWith(haystack, needle, searchOptions) {
  const { hLen, nLen } = writeHaystackNeedle(haystack, needle);
  const { repairsFlags, sFlags } = packSearchOptions(searchOptions);
  const outLen = wasm.find_all_with_wasm(hLen, nLen, repairsFlags, sFlags);
  return mapMatches(haystack, outLen);
}

export function applyChange(text, change) {
  if (change.level === "unfixed") return text;
  return (
    text.slice(0, change.index) +
    change.replacement +
    text.slice(change.index + change.length)
  );
}

export function applyChangeToPieces(pieces, change) {
  if (change.level === "unfixed") return pieces.slice();
  const cEnd = change.index + change.length;
  const out = [];
  let pStart = 0;
  for (let p = 0; p < pieces.length; p++) {
    const s = pieces[p];
    if (p === change.piece) {
      const tailStart = Math.min(Math.max(cEnd - pStart, 0), s.length);
      out.push(s.slice(0, change.pieceIndex) + change.replacement + s.slice(tailStart));
    } else if (p > change.piece && pStart < cEnd) {
      const tailStart = Math.min(Math.max(cEnd - pStart, 0), s.length);
      out.push(s.slice(tailStart));
    } else {
      out.push(s);
    }
    pStart += s.length;
  }
  return out;
}
