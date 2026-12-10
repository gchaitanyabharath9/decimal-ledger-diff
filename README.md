# decimal-ledger-diff

[![ci](https://github.com/gchaitanyabharath9/decimal-ledger-diff/actions/workflows/ci.yml/badge.svg)](https://github.com/gchaitanyabharath9/decimal-ledger-diff/actions/workflows/ci.yml) [![crates.io](https://img.shields.io/crates/v/decimal-ledger-diff.svg)](https://crates.io/crates/decimal-ledger-diff) [![license](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Compare two ledgers (CSV) keyed by id, using base-10 [`rust_decimal`](https://crates.io/crates/rust_decimal) amounts instead of binary floating point.

The report is sorted by id, so neither it nor its SHA-256 fingerprint depends on row order. Duplicate ids are reported, never silently summed. Unparseable amounts are an error, never a silent zero.

## Use

```bash
cargo build --release
./target/release/decimal-ledger-diff samples/left.csv samples/right.csv --tolerance 0.00
```

```json
{"report":{"duplicate_ids_left":[],"duplicate_ids_right":[],"matched":2,
 "mismatched":[{"delta":"0.01","id":"inv-003","left":"-45.00","right":"-45.01"}],
 "only_left":["inv-004"],"only_right":["inv-005"]},"sha256":"005b0265…"}
```

Options: `--id-col`, `--amount-col`, `--tolerance` (absolute, inclusive). Exit codes: `0` clean, `1` differences, `64` error. Amounts accept `$`/`€`/`£`, thousands separators, a leading sign, and accounting-style `(45.00)` negatives. Scale is ignored for equality (`1.0 == 1.000`).

## Why Decimal

```text
f64:     0.1 + 0.2 == 0.3  -> false
f64:     ten additions of 0.1 -> 0.9999999999999999
Decimal: both exact
```

`cargo run --release --example bench`, on one machine (Intel i9-13950HX, Windows 11), rustc 1.97.1: adding one cent 1,000,000 times gives `10000.0000001719` in `f64` (error +1.7e-7) and exactly `10000.00` in `Decimal`. Diff throughput with 1% mismatches and shuffled input, median of 5 runs (min to max in brackets): 10k rows about 6.6 ms (5.2 to 11.5), 100k rows about 84 ms (65 to 179), 1M rows about 960 ms (669 to 1,348). This includes building the id index. Re-measured 2026-12-10 while other programs were using the CPU, so the spread is large; raw output in [`upgrade-evidence/bench.txt`](upgrade-evidence/bench.txt).

### Compared with a Python baseline

`bench/ledger_diff.py` is an idiomatic baseline (`csv.DictReader`, a dict index, `decimal.Decimal`, SHA-256 of the report). `bench/run.py` generates the CSVs (right side reversed, 1% of rows differ by one cent) and measures end-to-end wall time and peak RSS, CSV in to report out, median of 5 runs, Python 3.14.11, on one machine (Intel i9-13950HX, Windows 11), re-measured 2026-12-10 under the same shared-CPU conditions:

| rows | Rust time | Python time | ratio | Rust peak RSS | Python peak RSS |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100,000 | 180 ms | 597 ms | 3.3x | 33 MB | 72 MB |
| 1,000,000 | 1,685 ms | 6,393 ms | 3.8x | 285 MB | 518 MB |

Reproduce: `cargo build --release && python bench/run.py 1000000 5` (needs `pip install psutil`).

The chart below is from an earlier, quieter run (3.4x and 5.2x) and was not regenerated.

![End-to-end Rust vs Python](docs/img/post2-fig3-bench.png)

## Tests

`cargo test`: 10 tests covering f64 drift vs Decimal, money parsing, garbage rejection, scale-insensitive equality, all difference kinds, tolerance bounds, duplicate handling (flagged; the last row is used for the comparison), order independence of report and fingerprint, and the bundled sample files.

## Limits

Decimal removes *binary representation* error only. You still have to agree on currency, scale, rounding mode, date normalisation and id canonicalisation upstream. This tool compares amounts per id; it does not do many-to-one or fuzzy matching, FX conversion, or any compliance reporting. Integer minor units (cents in an `i64`) are an equally exact alternative when a single currency scale is guaranteed. The crate has `#![forbid(unsafe_code)]` and 29 transitive dependencies.

## Author

Chaitanya Bharath Gopu ([ORCID 0009-0004-2511-3850](https://orcid.org/0009-0004-2511-3850)). To cite this tool, use [CITATION.cff](CITATION.cff).

## License

Apache-2.0. © Chaitanya Bharath Gopu.
