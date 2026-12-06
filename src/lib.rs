pub fn exact_cents_diff(a: i64, b: i64) -> i64 { a - b }
#[cfg(test)] mod tests { use super::*; #[test] fn t() { assert_eq!(exact_cents_diff(10001, 10000), 1); } }
