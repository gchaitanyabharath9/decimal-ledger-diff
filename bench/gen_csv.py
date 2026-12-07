"""Generate two ledger CSVs: right side reversed, 1% of rows differ by one cent."""
import sys

n = int(sys.argv[1])
out = sys.argv[2]


def money(c):
    return f"{c // 100}.{c % 100:02d}"


with open(f"{out}/left_{n}.csv", "w", newline="") as f:
    f.write("id,amount\n")
    for i in range(n):
        f.write(f"id-{i:08d},{money(i * 7 + 1)}\n")
with open(f"{out}/right_{n}.csv", "w", newline="") as f:
    f.write("id,amount\n")
    for i in reversed(range(n)):
        f.write(f"id-{i:08d},{money(i * 7 + 1 + (1 if i % 100 == 0 else 0))}\n")
