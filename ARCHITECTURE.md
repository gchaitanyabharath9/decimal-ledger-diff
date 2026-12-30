# Architecture

```
left.csv  -> read_csv -> Vec<Entry> \
                                     diff(left, right, tolerance) -> Report -> JSON + SHA-256
right.csv -> read_csv -> Vec<Entry> /
```

- `parse_amount` turns text (currency sign, thousands separators, `(45.00)` negatives) into a `rust_decimal::Decimal`; unparseable text is an error.
- `diff` indexes both sides by id and reports matches, mismatches beyond the tolerance, one-sided ids and duplicates.
- The report is sorted by id, so the output and its fingerprint do not depend on row order.
- `src/main.rs` handles options and exit codes: `0` clean, `1` differences, `64` error.

## Trust boundary

CSV files are untrusted input. The SHA-256 value is a fingerprint of the report, not a signature: it does not show who produced it.
