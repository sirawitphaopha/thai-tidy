import { WASM_BASE64, WEB_VERSION, CRATE_VERSION } from "./wasm-data";
import type { BoolOptionKey, ChangeItem, ChoiceOptionKey, PresetKey, WebOptions } from "./types";

export { WEB_VERSION, CRATE_VERSION };

export const PRESET_NAMES: PresetKey[] = ["novel", "subtitle", "new", "encoding"];

export const BITS: BoolOptionKey[] = [
  "fix_pdf_codes",
  "remove_invisible",
  "drop_orphan_marks",
  "unify_spaces",
  "collapse_spaces",
  "trim_trailing_spaces",
  "paiyan_spacing",
  "tight_quotes",
  "quote_scope",
  "spaced_dots",
  "space_before_am_pm",
  "allow_placeholder_base",
  "collapse_repeated_leading_vowels",
];

// Explicit bit positions matching demo/src/lib.rs (bits 8..15 hold TWO).
export const BIT_POS: Record<BoolOptionKey, number> = {
  fix_pdf_codes: 0,
  remove_invisible: 1,
  drop_orphan_marks: 2,
  unify_spaces: 3,
  collapse_spaces: 4,
  tight_quotes: 5,
  quote_scope: 6,
  spaced_dots: 7,
  space_before_am_pm: 16,
  trim_trailing_spaces: 17,
  paiyan_spacing: 18,
  allow_placeholder_base: 19,
  collapse_repeated_leading_vowels: 20,
};

export const TWO: Record<ChoiceOptionKey, number> = {
  yamok: 8,
  ellipsis: 10,
  quotes: 12,
  digits: 14,
};

interface WasmExports {
  memory: WebAssembly.Memory;
  input_buffer: (len: number) => number;
  output_ptr: () => number;
  check: (len: number, flags: number) => number;
  find: (textLen: number, needleLen: number) => number;
  find_with: (textLen: number, needleLen: number, ignoreTonemarks: number) => number;
  preset_flags: (n: number) => number;
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();

let wasmInstance: WasmExports | null = null;

export async function loadWasm(): Promise<WasmExports> {
  if (wasmInstance) return wasmInstance;
  const raw = atob(WASM_BASE64);
  const bin = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bin[i] = raw.charCodeAt(i);
  const { instance } = await WebAssembly.instantiate(bin);
  wasmInstance = instance.exports as unknown as WasmExports;
  return wasmInstance;
}

export function packFlags(opts: WebOptions): number {
  let f = 0;
  for (const k of BITS) {
    if (opts[k]) f |= 1 << BIT_POS[k];
  }
  for (const k of Object.keys(TWO) as ChoiceOptionKey[]) {
    f |= (opts[k] & 3) << TWO[k];
  }
  return f >>> 0;
}

export function unpackFlags(f: number): WebOptions {
  const o = {} as Record<string, boolean | number>;
  for (const k of BITS) {
    o[k] = (f & (1 << BIT_POS[k])) !== 0;
  }
  for (const k of Object.keys(TWO) as ChoiceOptionKey[]) {
    o[k] = (f >>> TWO[k]) & 3;
  }
  return o as unknown as WebOptions;
}

export function loadPresets(wasm: WasmExports): Record<PresetKey, WebOptions> {
  const out = {} as Record<PresetKey, WebOptions>;
  PRESET_NAMES.forEach((name, idx) => {
    out[name] = unpackFlags(wasm.preset_flags(idx) >>> 0);
  });
  return out;
}

export function runCheck(
  wasm: WasmExports,
  text: string,
  opts: WebOptions,
): { fixed: string; changes: ChangeItem[]; tookMs: number } {
  const bytes = encoder.encode(text);
  const ptr = wasm.input_buffer(bytes.length);
  new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  const t0 = performance.now();
  const outLen = wasm.check(bytes.length, packFlags(opts));
  const tookMs = performance.now() - t0;
  const json = decoder.decode(new Uint8Array(wasm.memory.buffer, wasm.output_ptr(), outLen));
  const parsed = JSON.parse(json) as { fixed: string; changes: ChangeItem[] };
  return { fixed: parsed.fixed, changes: parsed.changes, tookMs };
}

export function runFind(
  wasm: WasmExports,
  text: string,
  needle: string,
  ignoreTonemarks = false,
): [number, number][] {
  if (!needle) return [];
  const tb = encoder.encode(text);
  const nb = encoder.encode(needle);
  const ptr = wasm.input_buffer(tb.length + nb.length);
  const mem = new Uint8Array(wasm.memory.buffer, ptr, tb.length + nb.length);
  mem.set(tb, 0);
  mem.set(nb, tb.length);
  const outLen = wasm.find_with(tb.length, nb.length, ignoreTonemarks ? 1 : 0);
  const json = decoder.decode(new Uint8Array(wasm.memory.buffer, wasm.output_ptr(), outLen));
  const parsed = JSON.parse(json) as { hits: [number, number][] };
  return parsed.hits;
}

export function computePositions(text: string): {
  cps: string[];
  lineOf: number[];
  colOf: number[];
} {
  const cps = Array.from(text);
  const lineOf: number[] = new Array(cps.length + 1);
  const colOf: number[] = new Array(cps.length + 1);
  let line = 1;
  let col = 1;
  for (let i = 0; i < cps.length; i++) {
    lineOf[i] = line;
    colOf[i] = col;
    if (cps[i] === "\n") {
      line++;
      col = 1;
    } else {
      col++;
    }
  }
  lineOf[cps.length] = line;
  colOf[cps.length] = col;
  return { cps, lineOf, colOf };
}

export function formatCodePoints(s: string): string {
  return Array.from(
    s,
    (c) => "U+" + (c.codePointAt(0) ?? 0).toString(16).toUpperCase().padStart(4, "0"),
  ).join(" ");
}
