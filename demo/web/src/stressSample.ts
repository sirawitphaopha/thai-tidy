/// <reference types="vite/client" />
import niratRaw from "../../../tests/data/nirat-phu-khao-thong.txt?raw";
import modernRaw from "../../../tests/data/modern-sentences.txt?raw";
import lawsRaw from "../../../tests/data/thai-laws-pd.txt?raw";
import litRaw from "../../../tests/data/classical-prose-pd.txt?raw";
import subsRaw from "../../../tests/data/subtitles-dialogue-cc0.srt?raw";

const UPPER_OR_LOWER = /[\u0E31\u0E34-\u0E3A]/;
const TONE = /[\u0E48-\u0E4B]/;

function toneToPua(c: string): string {
  if (c === "\u0E48") return "\uF70A";
  if (c === "\u0E49") return "\uF70B";
  if (c === "\u0E4A") return "\uF70C";
  if (c === "\u0E4B") return "\uF70D";
  return c;
}

function corruptLine(line: string, seed: number): string {
  const chars = Array.from(line);
  let out = "";
  let i = 0;
  let hit = seed;
  while (i < chars.length) {
    const c = chars[i];
    if (c === "แ" && (i === 0 || chars[i - 1] !== "เ")) {
      out += "เเ";
      hit++;
      i++;
      continue;
    }
    if (TONE.test(c) && i + 1 < chars.length && chars[i + 1] === "ำ") {
      out += hit % 2 === 0 ? "ำ" + c : c + "\u0E4Dา";
      hit++;
      i += 2;
      continue;
    }
    if (c === "ำ" && hit % 3 === 0) {
      out += "\u0E4Dา";
      hit++;
      i++;
      continue;
    }
    if (UPPER_OR_LOWER.test(c) && i + 1 < chars.length && TONE.test(chars[i + 1])) {
      const tone = chars[i + 1];
      const m = hit % 4;
      if (m === 0) out += tone + c;
      else if (m === 1) out += toneToPua(tone) + c;
      else if (m === 2) out += tone + tone + c + "\u200B";
      else out += c + tone + tone;
      hit++;
      i += 2;
      continue;
    }
    if (TONE.test(c)) {
      const m = hit % 5;
      if (m === 0) out += c + c;
      else if (m === 1) out += toneToPua(c);
      else if (m === 2) out += c + "\u200B";
      else out += c;
      hit++;
      i++;
      continue;
    }
    out += c;
    i++;
  }
  return out;
}

let cachedStressText: string | null = null;

/** Builds the ~355 KB multi-genre Public Domain / CC0 Thai stress test
 *  with deterministic ~25% compound faults so visitors can scan it live. */
export function getStressSample355kb(): string {
  if (cachedStressText !== null) return cachedStressText;
  const combined = [subsRaw, modernRaw, niratRaw, lawsRaw, litRaw].join("\n");
  const lines = combined.split("\n");
  const out = new Array<string>(lines.length);
  for (let i = 0; i < lines.length; i++) {
    out[i] = (i * 37 + 13) % 100 < 25 ? corruptLine(lines[i], i) : lines[i];
  }
  cachedStressText = out.join("\n");
  return cachedStressText;
}
