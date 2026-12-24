# Changelog

## Unreleased
- Formatting (`cargo fmt`) and a lint-clean build (`clippy -D warnings`); CI now checks fmt, clippy, an MSRV build and `cargo audit`.
- Declared `rust-version = "1.85"`.
- Documentation fix: for a duplicated id the comparison uses the last row seen, so the result for that id depends on row order. Duplicates are still always reported and never summed. Added a test documenting this (10 tests).
- CI: CodeQL analysis of the Rust code on pull requests, pushes to main and weekly.

## 0.2.0 - 2026-12-06
- Real implementation: order-independent report sorted by id, SHA-256 fingerprint, tolerance, duplicate and parse-error reporting, exit codes 0/1/64, `#![forbid(unsafe_code)]`, benchmarks against a Python Decimal baseline.

## 0.1.0 - 2026-12-06
- Initial Apache-2.0 release.
