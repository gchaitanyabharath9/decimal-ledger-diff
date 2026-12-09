use decimal_ledger_diff::*;
use rust_decimal::Decimal;
use std::str::FromStr;

fn d(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}
fn e(id: &str, a: &str) -> Entry {
    Entry {
        id: id.into(),
        amount: d(a),
    }
}

#[test]
fn f64_drifts_and_decimal_does_not() {
    let f: f64 = (0..10).map(|_| 0.1_f64).sum();
    assert_ne!(f, 1.0, "f64 sum of ten 0.1s is {f:.17}");
    let dec: Decimal = (0..10).map(|_| d("0.1")).sum();
    assert_eq!(dec, d("1.0"));
    assert_ne!(0.1_f64 + 0.2_f64, 0.3_f64);
    assert_eq!(d("0.1") + d("0.2"), d("0.3"));
}
#[test]
fn parses_money_formats() {
    assert_eq!(parse_amount("$1,200.10").unwrap(), d("1200.10"));
    assert_eq!(parse_amount("(45.00)").unwrap(), d("-45.00"));
    assert_eq!(parse_amount(" -3.5 ").unwrap(), d("-3.5"));
}
#[test]
fn rejects_garbage_instead_of_zero() {
    for bad in ["", "abc", "1.2.3", "12x", "--5"] {
        assert!(parse_amount(bad).is_err(), "{bad}");
    }
}
#[test]
fn scale_is_ignored_for_equality() {
    let r = diff(&[e("a", "1.0")], &[e("a", "1.000")], Decimal::ZERO);
    assert!(r.is_clean() && r.matched == 1);
}
#[test]
fn reports_all_difference_kinds() {
    let l = [e("a", "10.00"), e("b", "5.00"), e("c", "1.00")];
    let r = [e("a", "10.01"), e("b", "5.00"), e("d", "2.00")];
    let rep = diff(&l, &r, Decimal::ZERO);
    assert_eq!(rep.matched, 1);
    assert_eq!(rep.mismatched.len(), 1);
    assert_eq!(rep.mismatched[0].delta, "-0.01");
    assert_eq!(rep.only_left, vec!["c"]);
    assert_eq!(rep.only_right, vec!["d"]);
}
#[test]
fn tolerance_is_absolute_and_inclusive() {
    let (l, r) = ([e("a", "10.00")], [e("a", "10.01")]);
    assert!(diff(&l, &r, d("0.01")).is_clean());
    assert!(!diff(&l, &r, d("0.009")).is_clean());
}
#[test]
fn duplicates_are_reported_not_summed() {
    let rep = diff(&[e("a", "1"), e("a", "1")], &[e("a", "1")], Decimal::ZERO);
    assert_eq!(rep.duplicate_ids_left, vec!["a"]);
    assert!(!rep.is_clean());
}
#[test]
fn report_and_fingerprint_are_independent_of_row_order() {
    let l = [e("a", "1"), e("b", "2"), e("c", "3")];
    let mut l2 = l.to_vec();
    l2.reverse();
    let r = [e("a", "1"), e("b", "9")];
    let (x, y) = (diff(&l, &r, Decimal::ZERO), diff(&l2, &r, Decimal::ZERO));
    assert_eq!(x, y);
    assert_eq!(x.fingerprint(), y.fingerprint());
}
#[test]
fn sample_files_round_trip() {
    let l = read_csv("samples/left.csv", "id", "amount").unwrap();
    let r = read_csv("samples/right.csv", "id", "amount").unwrap();
    let rep = diff(&l, &r, Decimal::ZERO);
    assert_eq!(rep.matched, 2);
    assert_eq!(rep.mismatched.len(), 1);
    assert_eq!(rep.only_left, vec!["inv-004"]);
    assert_eq!(rep.only_right, vec!["inv-005"]);
}

#[test]
fn duplicate_uses_last_row_and_is_flagged() {
    // Documented behaviour: a duplicated id is reported, and the comparison uses the last row seen.
    let l = vec![e("a", "1"), e("a", "2")];
    let r = vec![e("a", "2")];
    let rep = diff(&l, &r, d("0"));
    assert_eq!(rep.duplicate_ids_left, vec!["a"]);
    assert!(
        rep.mismatched.is_empty(),
        "last left row (2) equals right (2)"
    );
}
