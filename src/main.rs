#![forbid(unsafe_code)]
use decimal_ledger_diff::{diff, read_csv};
use rust_decimal::Decimal;
use std::process::ExitCode;
use std::str::FromStr;

const USAGE: &str = "usage: decimal-ledger-diff <left.csv> <right.csv> [--id-col id] [--amount-col amount] [--tolerance 0.00]\n\
-V, --version   print the version and exit.\n\
Prints a JSON report plus its SHA-256 fingerprint. Exit codes: 0 clean, 1 differences, 64 error.";

fn main() -> ExitCode {
    let mut pos = Vec::new();
    let (mut id, mut amt, mut tol) = ("id".to_string(), "amount".to_string(), "0".to_string());
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        match x.as_str() {
            "--id-col" => id = a.next().unwrap_or_default(),
            "--amount-col" => amt = a.next().unwrap_or_default(),
            "--tolerance" => tol = a.next().unwrap_or_default(),
            "-V" | "--version" => {
                println!("decimal-ledger-diff {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            _ => pos.push(x),
        }
    }
    if pos.len() != 2 {
        eprintln!("{USAGE}");
        return ExitCode::from(64);
    }
    let tol = match Decimal::from_str(&tol) {
        Ok(t) if !t.is_sign_negative() => t,
        _ => {
            eprintln!("invalid --tolerance");
            return ExitCode::from(64);
        }
    };
    let load = |p: &str| read_csv(p, &id, &amt);
    let (l, r) = match (load(&pos[0]), load(&pos[1])) {
        (Ok(l), Ok(r)) => (l, r),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            return ExitCode::from(64);
        }
    };
    let rep = diff(&l, &r, tol);
    println!(
        "{}",
        serde_json::json!({ "report": rep, "sha256": rep.fingerprint() })
    );
    if rep.is_clean() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
