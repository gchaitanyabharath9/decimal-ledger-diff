use std::process::Command;

#[test]
fn version_flag_prints_name_and_version() {
    for flag in ["--version", "-V"] {
        let out = Command::new(env!("CARGO_BIN_EXE_decimal-ledger-diff"))
            .args([flag, "no-such-left.csv", "no-such-right.csv"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("decimal-ledger-diff {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert!(out.stderr.is_empty());
    }
}
