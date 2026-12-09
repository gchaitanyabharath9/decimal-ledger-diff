//! cargo run --release --example bench
use decimal_ledger_diff::{diff, Entry};
use rust_decimal::Decimal;
use std::time::Instant;

fn main() {
    // 1) Drift: add one cent a million times.
    let n = 1_000_000;
    let f: f64 = (0..n).map(|_| 0.01_f64).sum();
    let d: Decimal = (0..n).map(|_| Decimal::new(1, 2)).sum();
    println!(
        "sum of {n} x 0.01: f64 = {f:.10} (error {:+.3e}), Decimal = {d}",
        f - 10_000.0
    );

    // 2) Throughput of diff() on N rows with 1% mismatches.
    for n in [10_000usize, 100_000, 1_000_000] {
        let l: Vec<Entry> = (0..n)
            .map(|i| Entry {
                id: format!("id-{i:08}"),
                amount: Decimal::new(i as i64 * 7 + 1, 2),
            })
            .collect();
        let r: Vec<Entry> = (0..n)
            .rev()
            .map(|i| Entry {
                id: format!("id-{i:08}"),
                amount: Decimal::new(i as i64 * 7 + 1 + (i % 100 == 0) as i64, 2),
            })
            .collect();
        let t = Instant::now();
        let rep = diff(&l, &r, Decimal::ZERO);
        let el = t.elapsed();
        println!(
            "diff {n:>9} rows: {:>8.1} ms ({} mismatches)",
            el.as_secs_f64() * 1000.0,
            rep.mismatched.len()
        );
    }
}
