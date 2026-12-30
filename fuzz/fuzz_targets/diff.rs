#![no_main]

use decimal_ledger_diff::{diff, parse_amount, Entry};
use libfuzzer_sys::fuzz_target;
use rust_decimal::Decimal;

// Each line is `side,id,amount`. Lines that do not parse are skipped, so the
// fuzzer reaches the comparison with any amounts `parse_amount` accepts.
fuzz_target!(|data: &[u8]| {
    let Ok(s) = std::str::from_utf8(data) else {
        return;
    };
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for line in s.lines() {
        let mut parts = line.splitn(3, ',');
        let (Some(side), Some(id), Some(raw)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let Ok(amount) = parse_amount(raw) else {
            continue;
        };
        let entry = Entry {
            id: id.to_string(),
            amount,
        };
        if side == "l" {
            left.push(entry);
        } else {
            right.push(entry);
        }
    }
    let _ = diff(&left, &right, Decimal::ZERO).fingerprint();
});
