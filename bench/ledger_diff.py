"""Python baseline for decimal-ledger-diff: same inputs, same exact-decimal semantics.

Reads two CSVs (id, amount), diffs them order-independently with decimal.Decimal,
prints a JSON report and a SHA-256 fingerprint. Written to be a fair, idiomatic
baseline (csv module + dict index + Decimal), not a strawman.
"""
import csv, hashlib, json, sys
from decimal import Decimal


def load(path):
    index, dups = {}, []
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            k = row["id"]
            if k in index:
                dups.append(k)
            index[k] = Decimal(row["amount"])
    return index, sorted(set(dups))


def main(left, right):
    l, dl = load(left)
    r, dr = load(right)
    matched, mism = 0, []
    for k in sorted(l.keys() & r.keys()):
        if l[k] == r[k]:
            matched += 1
        else:
            mism.append({"id": k, "left": str(l[k]), "right": str(r[k]), "delta": str(abs(l[k] - r[k]))})
    report = {
        "matched": matched,
        "mismatched": mism,
        "only_left": sorted(l.keys() - r.keys()),
        "only_right": sorted(r.keys() - l.keys()),
        "duplicate_ids_left": dl,
        "duplicate_ids_right": dr,
    }
    body = json.dumps(report, separators=(",", ":"), sort_keys=True)
    print(json.dumps({"report": report, "sha256": hashlib.sha256(body.encode()).hexdigest()}))
    return 0 if not (mism or report["only_left"] or report["only_right"]) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
