#![forbid(unsafe_code)]
//! `decimal-ledger-diff`: compare two ledgers keyed by id using base-10 `Decimal` amounts.
//!
//! Output is sorted by id, so the report (and its SHA-256 fingerprint) does not depend on
//! input row order. Scale is preserved but ignored for equality: `1.0 == 1.00`.

use rust_decimal::Decimal;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::str::FromStr;

/// Parse a money string: optional currency symbol, thousands separators, leading sign,
/// or accounting parentheses for negatives. Rejects anything else (no silent zero).
pub fn parse_amount(raw: &str) -> Result<Decimal, String> {
    let t = raw.trim();
    let (neg_paren, t) = match t.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
        Some(inner) => (true, inner),
        None => (false, t),
    };
    let cleaned: String = t
        .chars()
        .filter(|c| !matches!(c, ',' | '$' | '€' | '£' | ' '))
        .collect();
    if cleaned.is_empty() {
        return Err(format!("empty amount: {raw:?}"));
    }
    let d = Decimal::from_str(&cleaned).map_err(|e| format!("invalid amount {raw:?}: {e}"))?;
    Ok(if neg_paren { -d } else { d })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub amount: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mismatch {
    pub id: String,
    pub left: String,
    pub right: String,
    pub delta: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub matched: usize,
    pub mismatched: Vec<Mismatch>,
    pub only_left: Vec<String>,
    pub only_right: Vec<String>,
    pub duplicate_ids_left: Vec<String>,
    pub duplicate_ids_right: Vec<String>,
}

impl Report {
    pub fn is_clean(&self) -> bool {
        self.mismatched.is_empty()
            && self.only_left.is_empty()
            && self.only_right.is_empty()
            && self.duplicate_ids_left.is_empty()
            && self.duplicate_ids_right.is_empty()
    }
    /// SHA-256 over the canonical JSON of the report; equal reports give equal fingerprints.
    pub fn fingerprint(&self) -> String {
        let json = serde_json::to_vec(self).expect("report serializes");
        format!("{:x}", Sha256::digest(json))
    }
}

fn index(entries: &[Entry]) -> (BTreeMap<&str, Decimal>, Vec<String>) {
    let mut map = BTreeMap::new();
    let mut dups = Vec::new();
    for e in entries {
        if map.insert(e.id.as_str(), e.amount).is_some() {
            dups.push(e.id.clone());
        }
    }
    dups.sort();
    dups.dedup();
    (map, dups)
}

/// Diff two ledgers. `tolerance` is an absolute amount: |left - right| <= tolerance matches.
/// Duplicate ids are reported in `duplicate_ids_left` / `duplicate_ids_right` and are never
/// summed. For a duplicated id the comparison uses the LAST row seen, so the result for that id
/// depends on row order; the report is only order-independent when there are no duplicates.
/// Treat any reported duplicate as an input problem to resolve first.
pub fn diff(left: &[Entry], right: &[Entry], tolerance: Decimal) -> Report {
    let (l, dl) = index(left);
    let (r, dr) = index(right);
    let mut rep = Report {
        duplicate_ids_left: dl,
        duplicate_ids_right: dr,
        ..Default::default()
    };
    for (id, la) in &l {
        match r.get(id) {
            None => rep.only_left.push((*id).to_string()),
            Some(ra) => {
                let delta = *la - *ra;
                if delta.abs() <= tolerance {
                    rep.matched += 1;
                } else {
                    rep.mismatched.push(Mismatch {
                        id: (*id).to_string(),
                        left: la.to_string(),
                        right: ra.to_string(),
                        delta: delta.to_string(),
                    });
                }
            }
        }
    }
    for id in r.keys() {
        if !l.contains_key(id) {
            rep.only_right.push((*id).to_string());
        }
    }
    rep
}

pub fn read_csv(path: &str, id_col: &str, amount_col: &str) -> Result<Vec<Entry>, String> {
    let mut rdr = csv::Reader::from_path(path).map_err(|e| format!("{path}: {e}"))?;
    let headers = rdr.headers().map_err(|e| format!("{path}: {e}"))?.clone();
    let pos = |name: &str| {
        headers
            .iter()
            .position(|h| h.trim() == name)
            .ok_or_else(|| format!("{path}: missing column '{name}'"))
    };
    let (ci, ca) = (pos(id_col)?, pos(amount_col)?);
    let mut out = Vec::new();
    for (n, rec) in rdr.records().enumerate() {
        let rec = rec.map_err(|e| format!("{path}: {e}"))?;
        let amount = parse_amount(rec.get(ca).unwrap_or(""))
            .map_err(|e| format!("{path} row {}: {e}", n + 2))?;
        out.push(Entry {
            id: rec.get(ci).unwrap_or("").trim().to_string(),
            amount,
        });
    }
    Ok(out)
}
