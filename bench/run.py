"""End-to-end wall time and peak RSS: Rust CLI vs Python baseline (median of N runs).

usage: python bench/run.py <rows> [runs]   (run from the repo root, after `cargo build --release`)
"""
import os, statistics, subprocess, sys, tempfile, time
import psutil

rows = int(sys.argv[1]); runs = int(sys.argv[2]) if len(sys.argv) > 2 else 5
here = os.path.dirname(os.path.abspath(__file__))
exe = os.path.join(here, "..", "target", "release", "decimal-ledger-diff" + (".exe" if os.name == "nt" else ""))
tmp = tempfile.mkdtemp()
subprocess.run([sys.executable, os.path.join(here, "gen_csv.py"), str(rows), tmp], check=True)
l, r = os.path.join(tmp, f"left_{rows}.csv"), os.path.join(tmp, f"right_{rows}.csv")


def measure(cmd):
    t = time.perf_counter()
    p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    ps, peak = psutil.Process(p.pid), 0
    while p.poll() is None:
        try:
            peak = max(peak, ps.memory_info().rss)
        except psutil.Error:
            break
        time.sleep(0.002)
    return time.perf_counter() - t, peak / 1e6


for name, cmd in [("rust  ", [exe, l, r]), ("python", [sys.executable, os.path.join(here, "ledger_diff.py"), l, r])]:
    res = [measure(cmd) for _ in range(runs)]
    print(f"{name} rows={rows:>9,}  wall median {statistics.median(x[0] for x in res)*1000:9.1f} ms   peak RSS median {statistics.median(x[1] for x in res):8.1f} MB")
