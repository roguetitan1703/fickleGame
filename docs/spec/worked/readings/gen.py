import sys, statistics as st
# usage: gen.py RUNDIR T0 T1
# Law L10 keeps the parent's piece as the front daughter with its step of making unchanged; only the back
# daughter is given a new one. So "age at division" in the records is the age of the piece, not the time since
# its last division. This reads both, for divisions at steps in (T0, T1]:
#  - the time since the piece last divided or was made (the time between divisions);
#  - the age of the piece (the records' "age at division"; the "age of the parent of a newborn" when the front
#    daughter is counted as the parent living on).
d, t0, t1 = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
last = {}   # piece number -> step it was made or last divided
born = {}   # piece number -> step it was made
gaps = []; ages = []; first = []; later = []
rem = 0
for l in open(d + '/rec/events.tsv'):
    f = l.split('\t')
    if f[0] == 'divide':
        s, p, b = int(f[1]), int(f[2]), int(f[3])
        if p in last and t0 < s <= t1:
            g = s - last[p]; gaps.append(g); ages.append(s - born[p])
            (first if last[p] == born[p] else later).append(g)
        last[p] = s; last[b] = s; born[b] = s
        born.setdefault(p, 0); 
    elif f[0] == 'remove':
        n = int(f[2]) if len(f) > 2 else None
        if n is not None: last.pop(n, None); born.pop(n, None)
        if t0 < int(f[1]) <= t1: rem += 1
def q(v, x): v = sorted(v); return v[int(len(v) * x)]
print('%s steps %d to %d: divisions %d (%.4f a step)' % (d, t0, t1, len(gaps), len(gaps) / (t1 - t0)))
print(' time between divisions: mean %.0f median %.0f quartiles %d %d tenth %d nine-tenths %d' % (st.mean(gaps), st.median(gaps), q(gaps, .25), q(gaps, .75), q(gaps, .1), q(gaps, .9)))
print('   first division of a back daughter: n %d median %.0f | later divisions of a piece: n %d median %.0f' % (len(first), st.median(first), len(later), st.median(later)))
print(' age of the piece at division: mean %.0f median %.0f nine-tenths %d greatest %d' % (st.mean(ages), st.median(ages), q(ages, .9), max(ages)))
