// Build the try-it page: compile the bridge to WebAssembly and put it,
// base64-encoded, inside page.html, giving one file (index.html) that opens
// straight from the disk or from GitHub Pages.
//
//   node demo/build.mjs            compile, then write demo/index.html
//   node demo/build.mjs <file.wasm>  use an already compiled file
//
// Uses CARGO_TARGET_DIR when it is set.

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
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
const page = readFileSync(join(here, "page.html"), "utf8");
const marker = "/*WASM_BASE64*/";
if (page.split(marker).length !== 2) {
  throw new Error(`page.html must hold ${marker} exactly once`);
}
// The page shows its own version and the crate version it runs, both read from Cargo.toml.
const versionOf = (file) => {
  const m = readFileSync(file, "utf8").match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
  if (!m) throw new Error(`no version in ${file}`);
  return m[1];
};
const webVersion = versionOf(join(here, "Cargo.toml"));
const crateVersion = versionOf(join(here, "..", "Cargo.toml"));
const html = page
  .replace(marker, wasm.toString("base64"))
  .replaceAll("/*WEB_VERSION*/", webVersion)
  .replaceAll("/*CRATE_VERSION*/", crateVersion);
writeFileSync(join(here, "index.html"), html);
console.log(`demo/index.html: ${html.length} bytes (WebAssembly ${wasm.length} bytes) · web ${webVersion} · crate ${crateVersion}`);
