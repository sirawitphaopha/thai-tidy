// Build the try-it page: compile the bridge to WebAssembly and put it,
// base64-encoded, inside page.html, giving one file (index.html) that opens
// straight from the disk or from GitHub Pages.
//
//   node demo/build.mjs              compile, then write demo/index.html
//   node demo/build.mjs <file.wasm>  use an already compiled file
//   node demo/build.mjs --check      write nothing; fail when demo/index.html
//                                    is out of date (page.html, a version,
//                                    or any Rust source changed since it
//                                    was built)
//
// Uses CARGO_TARGET_DIR when it is set.
//
// The check does not compile: the same Rust gives different bytes on
// different compilers, so instead the page carries a hash of every source
// file it was built from, and the check compares that hash and every byte of
// the page around the embedded WebAssembly.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const read = (file) => readFileSync(file, "utf8").replaceAll("\r\n", "\n");

// The page shows its own version and the crate version it runs, both read from Cargo.toml.
const versionOf = (file) => {
  const m = read(file).match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
  if (!m) throw new Error(`no version in ${file}`);
  return m[1];
};

// Every file the WebAssembly is built from, line endings made plain so a
// Windows checkout and a Linux one give the same hash.
const rustFiles = (dir) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? rustFiles(join(dir, e.name)) : e.name.endsWith(".rs") ? [join(dir, e.name)] : [],
  );
const sourceHash = () => {
  const files = [join(root, "Cargo.toml"), join(here, "Cargo.toml"), ...rustFiles(join(root, "src")), ...rustFiles(join(here, "src"))]
    .map((f) => relative(root, f).replaceAll("\\", "/"))
    .sort();
  const h = createHash("sha256");
  for (const f of files) h.update(`${f}\n${read(join(root, f))}\n`);
  return h.digest("hex").slice(0, 16);
};

const marker = "/*WASM_BASE64*/";
const page = read(join(here, "page.html"));
if (page.split(marker).length !== 2) {
  throw new Error(`page.html must hold ${marker} exactly once`);
}

// Parity check: every FixKind variant in src/report.rs must have both Thai and
// English descriptions in page.html, and every bool option in src/options.rs
// must appear in BITS and both option-label tables in page.html.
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

  const bitsMatch = page.match(/const BITS = \[([\s\S]*?)\];/);
  const bits = new Set(bitsMatch ? [...bitsMatch[1].matchAll(/"([a-z_]+)"/g)].map((m) => m[1]) : []);

  const extractTableKeys = (langKey, tableName) => {
    const langBlock = page.match(new RegExp(`  ${langKey}: \\{([\\s\\S]*?)\\n  \\},`));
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
const [before, after] = page
  .replaceAll("/*WEB_VERSION*/", webVersion)
  .replaceAll("/*CRATE_VERSION*/", crateVersion)
  .replaceAll("/*SOURCE_HASH*/", hash)
  .split(marker);

if (process.argv[2] === "--check") {
  const old = read(join(here, "index.html")).match(/<meta name="source-hash" content="([0-9a-f]+)">/);
  // Compare the page with the hash it was built with, so a changed hash is
  // reported once, below, and not also as a changed page.
  const built = read(join(here, "index.html")).replace(/(<meta name="source-hash" content=")[0-9a-f]+/, `$1${hash}`);
  const wasm = built.slice(before.length, built.length - after.length);
  const problems = [...checkPageParity()];
  if (!built.startsWith(before) || !built.endsWith(after) || !/^[A-Za-z0-9+/=]+$/.test(wasm)) {
    problems.push("the page differs from page.html or from the versions in Cargo.toml");
  }
  if (!old || old[1] !== hash) {
    problems.push(`the Rust sources changed since the page was built (hash ${old ? old[1] : "missing"}, now ${hash})`);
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
const html = before + wasm.toString("base64") + after;
writeFileSync(join(here, "index.html"), html);
console.log(`demo/index.html: ${html.length} bytes (WebAssembly ${wasm.length} bytes) · web ${webVersion} · crate ${crateVersion} · sources ${hash}`);
