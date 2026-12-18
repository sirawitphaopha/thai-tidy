// Build or verify the npm package WebAssembly bundle: compile bindings/npm to
// wasm32-unknown-unknown and emit dist/wasm.mjs containing the base64-encoded
// binary so it loads synchronously in both Node.js and browsers.
//
//   node bindings/npm/build.mjs          # build dist/wasm.mjs
//   node bindings/npm/build.mjs --check  # verify bundle hash + crate parity

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "..", "..");
const outDir = join(here, "dist");
const outFile = join(outDir, "wasm.mjs");
const checkOnly = process.argv.includes("--check");

const read = (p) => readFileSync(p, "utf8").replaceAll("\r\n", "\n");
const toCamel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

function walkRs(dir, list = []) {
  for (const ent of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, ent.name);
    if (ent.isDirectory()) walkRs(full, list);
    else if (ent.name.endsWith(".rs")) list.push(full);
  }
  return list.sort();
}

function sourceHash() {
  const h = createHash("sha256");
  const files = [
    join(repoRoot, "Cargo.toml"),
    join(here, "Cargo.toml"),
    ...walkRs(join(repoRoot, "src")),
    ...walkRs(join(here, "src")),
  ];
  for (const f of files) {
    h.update(f.slice(repoRoot.length).replaceAll("\\", "/"));
    h.update("\0");
    h.update(read(f));
    h.update("\0");
  }
  return h.digest("hex").slice(0, 16);
}

function checkParity() {
  const errors = [];
  const reportSrc = read(join(repoRoot, "src", "report.rs"));
  const fixKindBlock = reportSrc.match(/pub enum FixKind \{([\s\S]*?)\n\}/);
  const crateKinds = fixKindBlock
    ? [...fixKindBlock[1].matchAll(/^\s+([A-Z][A-Za-z0-9]+),/gm)].map((m) => m[1])
    : [];

  const optionsSrc = read(join(repoRoot, "src", "options.rs"));
  const optionsBlock = optionsSrc.match(/pub struct Options \{([\s\S]*?)\n\}/);
  const crateOpts = optionsBlock
    ? [...optionsBlock[1].matchAll(/^\s+pub\s+([a-z_]+)\s*:/gm)].map((m) => m[1])
    : [];

  const searchSrc = read(join(repoRoot, "src", "search", "mod.rs"));
  const searchBlock = searchSrc.match(/pub struct SearchOptions \{([\s\S]*?)\n\}/);
  const crateSearchOpts = searchBlock
    ? [...searchBlock[1].matchAll(/^\s+pub\s+([a-z_]+)\s*:/gm)].map((m) => m[1])
    : [];

  const dts = read(join(here, "index.d.ts"));
  const mjs = read(join(here, "index.mjs"));
  const bridge = read(join(here, "src", "lib.rs"));

  const dtsKindsBlock = dts.match(/export type FixKind =([\s\S]*?);/);
  const dtsKinds = dtsKindsBlock
    ? [...dtsKindsBlock[1].matchAll(/"([A-Z][A-Za-z0-9]+)"/g)].map((m) => m[1])
    : [];
  if (JSON.stringify(dtsKinds) !== JSON.stringify(crateKinds)) {
    errors.push("index.d.ts FixKind union does not match src/report.rs");
  }

  const dtsOptsBlock = dts.match(/export interface Options \{([\s\S]*?)\n\}/);
  const dtsOpts = new Set(
    dtsOptsBlock ? [...dtsOptsBlock[1].matchAll(/^\s+([a-zA-Z0-9]+)\?:/gm)].map((m) => m[1]) : [],
  );
  for (const snake of crateOpts) {
    const camel = toCamel(snake);
    if (!dtsOpts.has(camel)) errors.push(`index.d.ts Options missing ${camel}`);
    if (!mjs.includes(`opts.${camel}`)) errors.push(`index.mjs packOptions missing opts.${camel}`);
    if (!bridge.includes(`o.${snake}`)) errors.push(`bindings/npm/src/lib.rs flags() missing o.${snake}`);
    if (!bridge.includes(`.${snake}(`)) errors.push(`bindings/npm/src/lib.rs options() missing .${snake}(...)`);
  }

  const dtsSearchBlock = dts.match(/export interface SearchOptions \{([\s\S]*?)\n\}/);
  const dtsSearchOpts = new Set(
    dtsSearchBlock
      ? [...dtsSearchBlock[1].matchAll(/^\s+([a-zA-Z0-9]+)\?:/gm)].map((m) => m[1])
      : [],
  );
  for (const snake of crateSearchOpts) {
    const camel = toCamel(snake);
    if (!dtsSearchOpts.has(camel)) errors.push(`index.d.ts SearchOptions missing ${camel}`);
    if (!mjs.includes(`sopts.${camel}`)) {
      errors.push(`index.mjs packSearchOptions missing sopts.${camel}`);
    }
    if (snake !== "repairs" && !bridge.includes(`o.${snake}`)) {
      errors.push(`bindings/npm/src/lib.rs search_flags() missing o.${snake}`);
    }
    if (!bridge.includes(`.${snake}(`)) {
      errors.push(`bindings/npm/src/lib.rs search_options() missing .${snake}(...)`);
    }
  }

  return errors;
}

const hash = sourceHash();

if (checkOnly) {
  const errors = checkParity();
  if (!existsSync(outFile)) {
    errors.push("bindings/npm/dist/wasm.mjs does not exist (run node bindings/npm/build.mjs)");
  } else {
    const head = read(outFile).slice(0, 200);
    const m = head.match(/sources ([0-9a-f]{16})/);
    if (!m || m[1] !== hash) {
      errors.push(
        `bindings/npm/dist/wasm.mjs is stale (found ${m ? m[1] : "none"}, expected ${hash}; run node bindings/npm/build.mjs)`,
      );
    }
  }
  if (errors.length > 0) {
    for (const e of errors) console.error(`ERROR: ${e}`);
    process.exit(1);
  }
  console.log(`bindings/npm/dist/wasm.mjs is up to date · sources ${hash}`);
  process.exit(0);
}

execFileSync(
  "cargo",
  ["build", "--release", "--target", "wasm32-unknown-unknown", "-j", "1"],
  { cwd: here, stdio: "inherit" },
);

const target = process.env.CARGO_TARGET_DIR || join(here, "target");
const wasmPath = join(
  target,
  "wasm32-unknown-unknown",
  "release",
  "thai_tidy_npm.wasm",
);
const wasm = readFileSync(wasmPath);
mkdirSync(outDir, { recursive: true });
writeFileSync(
  outFile,
  `// Generated by build.mjs. Do not edit by hand. sources ${hash}\nexport const WASM_BASE64 = "${wasm.toString("base64")}";\n`,
);
console.log(`bindings/npm/dist/wasm.mjs: WebAssembly ${wasm.length} bytes · sources ${hash}`);
