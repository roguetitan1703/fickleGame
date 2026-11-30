# Compare two per-world files (judge --worlds-out), world by world: second minus first.
# Usage: python -I compare-worlds.py FIRST SECOND
# For kJ a day lived, alive, and alive at or above birth fat: the mean of each file over the worlds both hold, the mean of
# the per-world differences, their standard deviation (n - 1), standard error (sd / sqrt n), the sum of the differences,
# and the worlds where the second is above, below, equal.
import sys


def load(path):
    rows = {}
    head = ""
    for l in open(path, encoding="utf-8"):
        if l.startswith("# per-world rows"):
            head = l.strip()
        if l.startswith("world\t"):
            f = l.rstrip("\n").split("\t")
            rows[int(f[1])] = dict(kj=float(f[5]), alive=float(f[6]), up=None if f[7] == "-" else float(f[7]), born=int(f[2]))
    return head, rows


h1, a = load(sys.argv[1])
h2, b = load(sys.argv[2])
seeds = sorted(set(a) & set(b))
n = len(seeds)
print("first:  " + h1)
print("second: " + h2)
print("worlds in both: %d (%s..%s); only in first %d, only in second %d" % (n, seeds[0] if seeds else "-", seeds[-1] if seeds else "-", len(set(a) - set(b)), len(set(b) - set(a))))
for key, name, fmt in [("kj", "kJ a day lived", "%.1f"), ("alive", "alive", "%.2f"), ("up", "alive at or above birth fat", "%.2f")]:
    ss = [s for s in seeds if a[s][key] is not None and b[s][key] is not None]
    if len(ss) < 2:
        print("%s: fewer than 2 worlds" % name)
        continue
    d = [b[s][key] - a[s][key] for s in ss]
    m = sum(d) / len(d)
    sd = (sum((x - m) ** 2 for x in d) / (len(d) - 1)) ** 0.5
    se = sd / len(d) ** 0.5
    ma = sum(a[s][key] for s in ss) / len(ss)
    mb = sum(b[s][key] for s in ss) / len(ss)
    sda = (sum((a[s][key] - ma) ** 2 for s in ss) / (len(ss) - 1)) ** 0.5
    sdb = (sum((b[s][key] - mb) ** 2 for s in ss) / (len(ss) - 1)) ** 0.5
    print(("%s (%d worlds): first " + fmt + " (sd over worlds " + fmt + "), second " + fmt + " (sd " + fmt + "); difference mean " + fmt + ", sd " + fmt + ", se " + fmt + ", sum " + fmt + "; second above in %d, below in %d, equal in %d") % (
        name, len(ss), ma, sda, mb, sdb, m, sd, se, sum(d), sum(x > 0 for x in d), sum(x < 0 for x in d), sum(x == 0 for x in d)))
