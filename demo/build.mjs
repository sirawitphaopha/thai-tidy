// Build the try-it page (React + Vite + TypeScript + Tailwind + WebAssembly):
// compiles the Rust bridge to WebAssembly, generates demo/web/src/wasm-data.ts,
// runs Vite (vite-plugin-singlefile), and writes a single offline-ready file
// demo/index.html for both local disk use and GitHub Pages.
//
//   node demo/build.mjs              compile WASM + build React app -> demo/index.html
//   node demo/build.mjs <file.wasm>  use an already compiled .wasm file
//   node demo/build.mjs --check      write nothing; fail when demo/index.html
//                                    is out of date or missing any Option/FixKind
//
// Uses CARGO_TARGET_DIR when it is set.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const webDir = join(here, "web");
const read = (file) => readFileSync(file, "utf8").replaceAll("\r\n", "\n");

const versionOf = (file) => {
  const m = read(file).match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
  if (!m) throw new Error(`no version in ${file}`);
  return m[1];
};

const collectFiles = (dir, exts) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    if (e.name === "node_modules" || e.name === "dist" || e.name === "wasm-data.ts") return [];
    const full = join(dir, e.name);
    if (e.isDirectory()) return collectFiles(full, exts);
    return exts.some((ext) => e.name.endsWith(ext)) ? [full] : [];
  });

const sourceHash = () => {
  const files = [
    join(root, "Cargo.toml"),
    join(here, "Cargo.toml"),
    join(webDir, "package.json"),
    join(webDir, "index.html"),
    join(webDir, "vite.config.ts"),
    ...collectFiles(join(root, "src"), [".rs"]),
    ...collectFiles(join(here, "src"), [".rs"]),
    ...collectFiles(join(webDir, "src"), [".ts", ".tsx", ".css"]),
    ...collectFiles(join(root, "tests", "data"), [".txt", ".srt"]),
  ]
    .map((f) => relative(root, f).replaceAll("\\", "/"))
    .sort();
  const h = createHash("sha256");
  for (const f of files) h.update(`${f}\n${read(join(root, f))}\n`);
  return h.digest("hex").slice(0, 16);
};

// Parity check: every FixKind in src/report.rs must have both Thai and English
// descriptions in demo/web/src/i18n.ts, and every bool option in src/options.rs
// must appear in BITS (demo/web/src/wasm.ts) and both opt tables in i18n.ts.
function checkPageParity() {
  const reportSrc = read(join(root, "src", "report.rs"));
  const fixKindBlock = reportSrc.match(/pub enum FixKind \{([\s\S]*?)\n\}/);
  const fixKinds = fixKindBlock
    ? [...fixKindBlock[1].matchAll(/^\s+([A-Z][A-Za-z0-9]+),/gm)].map((m) => m[1])
    : [];

  const optionsSrc = read(join(root, "src", "options.rs"));
  const optionsBlock = optionsSrc.match(/pub struct Options \{([\s\S]*?)\n\}/);
  const boolOptions = optionsBlock
    ? [...optionsBlock[1].matchAll(/^\s+pub\s+([a-z_]+)\s*:\s*bool,/gm)].map((m) => m[1])
    : [];

  const wasmSrc = read(join(webDir, "src", "wasm.ts"));
  const bitsMatch = wasmSrc.match(/export const BITS[\s\S]*?=\s*\[([\s\S]*?)\];/);
  const bits = new Set(bitsMatch ? [...bitsMatch[1].matchAll(/"([a-z_]+)"/g)].map((m) => m[1]) : []);

  const i18nSrc = read(join(webDir, "src", "i18n.ts"));
  const extractTableKeys = (langKey, tableName) => {
    const langBlock = i18nSrc.match(new RegExp(`  ${langKey}: \\{([\\s\\S]*?)\\n  \\},`));
    if (!langBlock) return new Set();
    const tbl = langBlock[1].match(new RegExp(`${tableName}: \\{([\\s\\S]*?)\\n    \\},`));
    if (!tbl) return new Set();
    return new Set([...tbl[1].matchAll(/\b([A-Za-z_][A-Za-z0-9_]*)\s*:/g)].map((m) => m[1]));
  };

  const thWhy = extractTableKeys("th", "why");
  const enWhy = extractTableKeys("en", "why");
  const thOpt = extractTableKeys("th", "opt");
  const enOpt = extractTableKeys("en", "opt");

  const missing = [];
  for (const k of fixKinds) {
    if (!thWhy.has(k)) missing.push(`th.why missing FixKind::${k}`);
    if (!enWhy.has(k)) missing.push(`en.why missing FixKind::${k}`);
  }
  for (const o of boolOptions) {
    if (!bits.has(o)) missing.push(`BITS missing Options::${o}`);
    if (!thOpt.has(o)) missing.push(`th.opt missing Options::${o}`);
    if (!enOpt.has(o)) missing.push(`en.opt missing Options::${o}`);
  }
  return missing;
}

const webVersion = versionOf(join(here, "Cargo.toml"));
const crateVersion = versionOf(join(root, "Cargo.toml"));
const hash = sourceHash();

if (process.argv[2] === "--check") {
  const built = read(join(here, "index.html"));
  const old = built.match(/<meta name="source-hash" content="([0-9a-f]+)"/);
  const problems = [...checkPageParity()];
  if (!old || old[1] !== hash) {
    problems.push(`the sources changed since the page was built (hash ${old ? old[1] : "missing"}, now ${hash})`);
  }
  if (problems.length) {
    console.error(`demo/index.html is out of date: ${problems.join("; ")}. Run: node demo/build.mjs`);
    process.exit(1);
  }
  console.log(`demo/index.html is up to date · web ${webVersion} · crate ${crateVersion} · sources ${hash}`);
  process.exit(0);
}

let wasmPath = process.argv[2];
if (!wasmPath) {
  execFileSync("cargo", ["build", "--release", "--target", "wasm32-unknown-unknown", "-j", "1"], {
    cwd: here,
    stdio: "inherit",
  });
  const target = process.env.CARGO_TARGET_DIR || join(here, "target");
  wasmPath = join(target, "wasm32-unknown-unknown", "release", "thai_tidy_demo.wasm");
}

const wasm = readFileSync(wasmPath);
const wasmData = `// Generated by demo/build.mjs. Do not edit by hand.
export const WEB_VERSION = ${JSON.stringify(webVersion)};
export const CRATE_VERSION = ${JSON.stringify(crateVersion)};
export const SOURCE_HASH = ${JSON.stringify(hash)};
export const WASM_BASE64 = ${JSON.stringify(wasm.toString("base64"))};
`;
writeFileSync(join(webDir, "src", "wasm-data.ts"), wasmData);

const npmCmd = process.platform === "win32" ? "npm.cmd" : "npm";
execFileSync(npmCmd, ["run", "build"], { cwd: webDir, stdio: "inherit", shell: process.platform === "win32" });

const builtHtml = read(join(webDir, "dist", "index.html")).replaceAll("/*SOURCE_HASH*/", hash);
writeFileSync(join(here, "index.html"), builtHtml);
console.log(
  `demo/index.html: ${builtHtml.length} bytes (WebAssembly ${wasm.length} bytes) · web ${webVersion} · crate ${crateVersion} · sources ${hash}`,
);
