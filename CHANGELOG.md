# Changelog

## Unreleased

### Security scan, 2026-12-29 (not released)

- fix(security): address the 2026-12-28 scan findings (#21)
- chore(deps): bump the github_actions group with 4 updates (#22)


## 0.3.0 - 2026-12-27
- `--version` (`-V`) prints `decimal-ledger-diff <version>` and exits 0 without reading any files.
- CI: CodeQL analysis of the Rust code on pull requests, pushes to main and weekly.

## 0.2.1 - 2026-12-24
No change to how ledgers are compared or reported. The source changes are formatting and one documentation correction.
- Formatting (`cargo fmt`) and a lint-clean build (`clippy -D warnings`); CI now checks fmt, clippy, an MSRV build and `cargo audit`.
- Declared `rust-version = "1.85"`; `homepage` and `documentation` links added to the package metadata.
- Documentation fix: for a duplicated id the comparison uses the last row seen, so the result for that id depends on row order. Duplicates are still always reported and never summed. Added a test documenting this (10 tests). The 0.2.0 docs said the first row wins; the code has always used the last.
- README: install section and status badges; benchmark figures re-measured with min to max ranges and stated as one machine.
- The `v0.2.0` tag predates the commits that added `#![forbid(unsafe_code)]` and the benchmark docs; the crate was published after them, so 0.2.0 on crates.io and the tag differ by two lines of source (`forbid(unsafe_code)`). `v0.2.1` is tagged on the commit that matches what is published.

## 0.2.0 - 2026-12-06
- Real implementation: order-independent report sorted by id, SHA-256 fingerprint, tolerance, duplicate and parse-error reporting, exit codes 0/1/64, `#![forbid(unsafe_code)]`, benchmarks against a Python Decimal baseline.

## 0.1.0 - 2026-12-06
- Initial Apache-2.0 release.
