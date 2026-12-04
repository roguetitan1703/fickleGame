import sys, statistics as st
from collections import Counter
# usage: who.py RUNDIR T0 T1 : which pieces do the dividing in (T0, T1], and how old the living are at T1 by depth
d, t0, t1 = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
born = {}; cnt = Counter()
for l in open(d + '/rec/events.tsv'):
    f = l.split('\t')
    if f[0] == 'divide':
        s, p, b = int(f[1]), int(f[2]), int(f[3])
        born.setdefault(p, 0)
        if t0 < s <= t1: cnt[(p, born[p])] += 1
        born[b] = s
    elif f[0] == 'remove':
        born.pop(int(f[2]), None)
v = sorted(cnt.values(), reverse=True); n = sum(v)
print('%s steps %d to %d: %d divisions by %d pieces' % (d, t0, t1, n, len(v)))
for k in (1, 2, 5, 10, 20):
    print('  pieces that divided %2d times or more: %4d, with %5d of the divisions' % (k, sum(1 for x in v if x >= k), sum(x for x in v if x >= k)))
half = next(i + 1 for i in range(len(v)) if sum(v[:i + 1]) * 2 >= n)
print('  half the divisions are by %d pieces; the most by one piece %d' % (half, v[0]))
old = sum(1 for (p, b), c in cnt.items() if b <= t0)
print('  dividing pieces already made at step %d: %d, with %d of the divisions' % (t0, old, sum(c for (p, b), c in cnt.items() if b <= t0)))
rows = {}
for l in open('%s/units-%010d.txt' % (d, t1)):
    f = l.split('\t')
    if len(f) >= 10 and f[0] != 'n' and int(f[3]) + int(f[4]) + int(f[5]) > 10**9:
        rows.setdefault('rows 0-15' if int(f[1]) < 16 else 'rows 16-47' if int(f[1]) < 48 else 'rows 48+', []).append(t1 - int(f[9]))
for k in sorted(rows):
    a = sorted(rows[k])
    print('  living at %d in %-10s: %4d, age of the piece median %6d, nine-tenths %6d, older than %d: %d' % (t1, k, len(a), st.median(a), a[int(len(a) * .9)], t1 - t0, sum(1 for x in a if x > t1 - t0)))
