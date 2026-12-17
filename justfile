# Task runner for thai-tidy (install: https://github.com/casey/just)
# Limits parallelism by default (-j 1, single test thread) so low-RAM machines stay responsive.

set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

jobs := env("CARGO_BUILD_JOBS", "1")

# List available recipes.
default:
    @just --list

# Run the full local verification suite (fmt, clippy, crate tests, demo, and npm).
check: fmt-check clippy test demo-test demo-check npm-check npm-test

# Check Rust formatting across crate, demo, and npm without modifying files.
fmt-check:
    cargo fmt --check
    cargo fmt --manifest-path demo/Cargo.toml --check
    cargo fmt --manifest-path bindings/npm/Cargo.toml --check

# Lint the crate, demo bridge, and npm bridge with warnings denied.
clippy:
    cargo clippy --all-targets --all-features -j {{jobs}} -- -D warnings
    cargo clippy --manifest-path demo/Cargo.toml --all-targets -j {{jobs}} -- -D warnings
    cargo clippy --manifest-path bindings/npm/Cargo.toml --all-targets -j {{jobs}} -- -D warnings

# Run all crate integration tests, property tests, and guide doctests.
test:
    cargo test --all-features -j {{jobs}} -- --test-threads=1

# Run demo WebAssembly bridge unit tests.
demo-test:
    cargo test --manifest-path demo/Cargo.toml -j {{jobs}}

# Rebuild demo/index.html from demo/page.html and the Rust crate.
demo-build:
    node demo/build.mjs

# Verify demo/index.html is up to date and matches all crate options and FixKinds.
demo-check:
    node demo/build.mjs --check

# Rebuild the npm WebAssembly bundle.
npm-build:
    node bindings/npm/build.mjs

# Verify bindings/npm/dist/wasm.mjs is up to date and matches all crate options and FixKinds.
npm-check:
    node bindings/npm/build.mjs --check

# Run npm package tests (including crate Option/FixKind parity check).
npm-test:
    node --test bindings/npm/test/index.test.mjs

# Rebuild both WebAssembly bundles (demo and npm).
build-wasm: demo-build npm-build

# Run heavy property tests (20,000 cases per property in release mode).
[env('PROPTEST_CASES', '20000')]
random-heavy:
    cargo test --release --all-features --test random -j {{jobs}} -- --test-threads=1

# Run the 3 MB speed benchmark.
speed:
    cargo test --release --test speed -j {{jobs}} -- --ignored --nocapture
