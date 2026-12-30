# AGENTS.md

`decimal-ledger-diff` compares two CSV ledgers by id using base-10 decimals. Rust library and CLI; minimum Rust 1.85.

## Build, test, lint

```
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
cargo audit
cargo run --release --example bench
python bench/run.py 1000000 5      # after the release build; needs psutil
```

CI (`ci.yml`) also checks the minimum Rust version, coverage and, on pull requests, semver compatibility; `codeql.yml` and `scorecard.yml` run as well.

## Scan

Tools recorded in [SECURITY.md](SECURITY.md): Gitleaks and TruffleHog (secrets, full history), Trivy and OSV-Scanner (dependencies and configuration) and Semgrep `p/default` (static analysis), plus `cargo audit`, `cargo deny` and `cargo clippy` and Bandit (Python).
A scan finds known patterns; it does not show that the code has no flaws.

## Layout

- `src/lib.rs`: amount parsing, CSV reading, diff and report. `src/main.rs`: CLI.
- `tests/`: `ledger.rs`, `version.rs`. `samples/`: example ledgers.
- `examples/bench.rs`, `bench/`: benchmarks and the Python baseline.

## Rules for AI agents

- Work on a branch. Do not push, merge, tag, release or publish without the maintainer's approval.
- Add a test for every behaviour change. Do not remove or weaken tests to get a pass.
- Report a check you did not run as "not run". Do not claim the code is secure or free of alerts.
- Say "mapped to" a standard, never "compliant with".
- No secrets, real personal data, or employer or client names in code, tests or docs; use made-up data.
- Never use binary floating point for amounts.
- Keep the report independent of row order; duplicate ids are reported, never summed.
- The crate has `#![forbid(unsafe_code)]`; keep it.
