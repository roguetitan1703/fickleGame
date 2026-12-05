# The lead's own working of law L13: copying a genome, with errors. A first draft, 5 Dec 2026,
# after choices 5 and 6, research note 87 with the lead's addition (Lee and others 2012 read at the
# source) and Meselson and Stahl 1958 read in full.
# This file works the copying itself and what single changes do to the starting genome of law L12.
# It does not yet run a world. Integers only.
#
# At a division each daughter receives a copy of the parent's genome, made separately (each daughter's
#   DNA holds one old strand and one new: Meselson and Stahl). For each gene of the parent, in order,
#   and for each daughter (side 0: the front daughter, 1: the back):
#     an error happens when  rnd(seed, step, n, tag(side, i, 0)) & 0xFFFF  <  ERR0
#   with n the number of the piece that divides and i the gene's place.
#   ERR0 = 1,024 of 65,536: one gene in 64. For the ten genes of the starting genome 0.146 of the
#     daughters carry at least one error (choice 6: between one in ten and one in three; E. coli
#     without mismatch repair: 0.15 a genome a generation, Lee and others 2012).
#   Every unit copies at this one rate. Buying a more exact copy (choice 6) is not in this law yet.
# The kind of the error, from  k = rnd(.., tag(side, i, 1)) & 15:
#   0 to 9   one number or one pattern of the gene changes. Which: the next draw, over the gene's
#            fields (basal level, strength of making, decay, the product's pattern, and each site's
#            pattern and weight). A pattern has one bit turned (which: a draw & 15). A number moves by
#            a power of two (which: a draw mod its count; up or down: a draw & 1) and is held to its
#            range: basal level 1 to 16,384 within -32,768 to 32,767; weight 1 to 1,024 within -1,024
#            to 1,024; strength of making 1 to 32,768 within 0 to 65,535; decay 1 to 1,024 within 0 to
#            1,024.
#   10, 11   a site is gained (a drawn pattern, a weight of a power of two up to 1,024, up or down),
#            if the gene has fewer than 4.
#   12, 13   a site is lost (which: a draw), if it has any.
#   14       the gene is copied twice: the second copy follows the first, if the genome has fewer
#            than 64 genes.
#   15       the gene is not copied, if the genome would keep at least one gene.
#   An error that cannot happen (no site to lose, a number already at the end of its range) changes
#   nothing.
# The daughter's parts of the machinery: each gene that is copied keeps its share of the parent's
#   part (law L12); a second copy starts with nothing; the part of a gene that is not copied is held
#   by no product and is divided again at the next tick.
import sys
from L4 import rnd
import L12
from L12 import bits, strength, ilog, clamp, gene, shares, remake, place, READS, ACTS, LOG0, DIV_ON, MK_DIV, DK0

ERR0 = 1024                  # the chance of an error in one gene, of 65,536
COPY = 0x43000000            # the fourth number of the draws of copying: 'C', then side, gene, draw


def tag(side, i, j):
    return COPY | (side << 20) | (i << 8) | j


def power(old, k, down, lo, hi):
    v = old - (1 << k) if down else old + (1 << k)
    return clamp(v, lo, hi)


def fields(g):
    return ['th', 'mk', 'dk', 'prod'] + [(s, w) for s in range(len(g['sites'])) for w in ('pat', 'w')]


def point(g, d2, d3, d4):
    # one number or one pattern of the gene changes; returns the new gene and what changed
    fs = fields(g); f = fs[d2 % len(fs)]
    g = dict(g, sites=list(g['sites']))
    if f == 'th': g['th'] = power(g['th'], d3 % 15, d4 & 1, -32768, 32767)
    elif f == 'mk': g['mk'] = power(g['mk'], d3 % 16, d4 & 1, 0, 65535)
    elif f == 'dk': g['dk'] = power(g['dk'], d3 % 11, d4 & 1, 0, 1024)
    elif f == 'prod': g['prod'] ^= 1 << (d3 & 15)
    else:
        s, what = f; pat, w = g['sites'][s]
        if what == 'pat': pat ^= 1 << (d3 & 15)
        else: w = power(w, d3 % 11, d4 & 1, -1024, 1024)
        g['sites'][s] = (pat, w)
    return g, (f if isinstance(f, str) else 'site ' + f[1])


def copy(seed, step, n, side, genome, err=ERR0):
    # the daughter's genome, where each of its genes came from (a place in the parent, or None for a
    # second copy), and what happened
    out = []; src = []; events = []
    lost = 0
    for i, g in enumerate(genome):
        d = lambda j: rnd(seed, step, n, tag(side, i, j))
        if (d(0) & 0xFFFF) >= err:
            out.append(g); src.append(i); continue
        k = d(1) & 15
        if k <= 9:
            h, what = point(g, d(2), d(3), d(4))
            events.append((i, 'point: ' + what if h != g else 'nothing (' + what + ' at its end)'))
            out.append(h); src.append(i)
        elif k <= 11:
            if len(g['sites']) < 4:
                h = dict(g, sites=g['sites'] + [(d(2) & 0xFFFF, power(0, d(3) % 11, d(4) & 1, -1024, 1024))])
                events.append((i, 'site gained')); out.append(h)
            else:
                events.append((i, 'nothing (four sites)')); out.append(g)
            src.append(i)
        elif k <= 13:
            if g['sites']:
                ss = list(g['sites']); del ss[d(2) % len(ss)]
                events.append((i, 'site lost')); out.append(dict(g, sites=ss))
            else:
                events.append((i, 'nothing (no site)')); out.append(g)
            src.append(i)
        elif k == 14:
            out.append(g); src.append(i)
            if len(genome) - lost + sum(1 for s in src if s is None) < 64:
                out.append(dict(g, sites=list(g['sites']))); src.append(None); events.append((i, 'gene twice'))
            else:
                events.append((i, 'nothing (64 genes)'))
        else:
            if out or i < len(genome) - 1:
                events.append((i, 'gene not copied')); lost += 1
            else:
                events.append((i, 'nothing (the last gene)')); out.append(g); src.append(i)
    return out, src, events


# ---- the law in a world: law L12's world, with each daughter's genome copied separately ----

class World(L12.World):
    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.err = ERR0                  # the chance of an error in a gene, of 65,536; 0: copying is exact
        self.copies = 0; self.differ = 0; self.log = []

    def lifecycle(self):
        step = self.step
        for a in self.will_divide():
            if 'genome' in a: a['par'] = a['n']          # carried into the back daughter by law L10's copy
        super().lifecycle()              # law L12: the parts are shared; both daughters hold the parent's genome
        for a in sorted((q for q in self.p if 'par' in q), key=lambda q: (q['par'], q['n'] != q['par'])):
            n = a.pop('par'); side = 0 if a['n'] == n else 1
            if not self.err: continue
            gs, src, ev = copy(self.seed, step, n, side, a['genome'], self.err)
            self.copies += 1
            if ev: self.log.append((step, n, side, a['n'], ev, len(gs)))
            if any(not what.startswith('nothing') for i, what in ev):
                self.differ += 1
                a['P'] = [a['P'][i] if i is not None else 0 for i in src]
                a['genome'] = gs


def world_case(steps=6000, err=16384, light=16):
    # law L10's growing case in bright light, the unit made by its genome, with an error in one gene
    # in four (so that a short run shows every kind of thing): who differs, and what each line does
    wd = World(24, 24); wd.heatlaw = False; wd.err = err
    L12.L5.even(wd, {L12.AO: L12.BIG, L12.BO: L12.BIG, L12.CO: L12.BIG})
    wd.L0 = [light * L12.BIG, light * L12.BIG]; wd.kw = [8, 4]
    a = wd.add_made(12 * L12.CELL, 12 * L12.CELL, (L12.G, L12.G, L12.G))
    L12.give(wd, a, L12.start_genome(wd))
    seen = 0
    while wd.step < steps:
        wd.run(1)
        for a in wd.p:
            # (law L12 itself checks at every tick that the parts do not pass the built B)
            assert 'genome' not in a or (len(a['P']) == len(a['genome']) and min(a['P']) >= 0), 'parts'
        while seen < len(wd.log):
            step, n, side, kid, ev, ln = wd.log[seen]; seen += 1
            print(f'step {step}: piece {n} divides; its {"back" if side else "front"} daughter (piece {kid}) has {ln} genes: '
                  + '; '.join(f'gene {i}: {what}' for i, what in ev))
        if wd.step % 1000 == 0:
            print(f'   step {wd.step}: {len(wd.p)} pieces, built {sum(sum(q["built"]) for q in wd.p) // 10 ** 9}; divisions {wd.divided}, copies {wd.copies}, of them differing {wd.differ}')
            sys.stdout.flush()
    print('at the end, each piece: number, built matter (thousand millions), genes, the six working drives, the drive to divide, shares of its machinery')
    for a in sorted(wd.p, key=lambda q: q['n']):
        print(f'   {a["n"]}: {sum(a["built"]) // 10 ** 9}, {len(a["genome"])} genes, {a["drv"][:6]}, {a["drv"][9]}, {shares(a["P"], a["built"][1])}')
    print(f'energy spent on remaking {wd.spent:,}; ticks cut short {wd.cut}')


# ---- what a genome does: the tick's own arithmetic in a unit of a given size, without a world ----

class Still:
    # a unit as the network sees it: 13 readings that follow its built matter, and nothing else moving
    def __init__(self, seed=1):
        self.seed = seed
        self.rp, self.ap, _ = place(seed)
    def patterns(self): return self.rp, self.ap

    def readings(self, T):
        # built A, B, C equal; the volume at full water; the pools as law L10's growing unit holds
        # them in the dim case near its division (read once from L12.py: see `reference`); energy a
        # tenth of the store; warmth in the middle
        b = clamp(ilog(T // 3) - LOG0, 0, 1024)
        return [b, b, b, clamp(ilog(T) - LOG0, 0, 1024)] + REF_POOLS + [REF_E, REF_W]


REF_POOLS = [0] * 7; REF_E = 100; REF_W = 512        # replaced by reference() when a world is at hand


def phenotype(st, gs, T, grow=986, ticks=400):
    # the shares and the drives a genome settles at in a unit of built matter T that grows by
    # grow / 65536 a tick (its readings held at T): law L12's tick, without the cost
    rp, ap = st.rp, st.ap
    lv = st.readings(T)
    B = 1 << 36
    es0 = [clamp(g['th'], 0, 1024) * g['mk'] for g in gs]
    P = [(B * e) // max(1, sum(es0)) for e in es0]
    for _ in range(ticks):
        B += (B * grow) >> 16
        c = shares(P, B)
        xs = []
        for g in gs:
            tot = 0
            for pat, w in g['sites']:
                u = (sum(strength(pat, rp[r]) * lv[r] for r in range(13))
                     + sum(strength(pat, h['prod']) * c[j] for j, h in enumerate(gs))) >> 10
                tot += w * u
            xs.append(clamp(g['th'] + (tot >> 6), 0, 1024))
        lost = [(p * g['dk']) >> 10 for p, g in zip(P, gs)]
        P, _ = remake(P, B, xs, gs, lost)
    c = shares(P, B)
    return [min(1024, sum(strength(g['prod'], q) * c[i] for i, g in enumerate(gs)) >> 10) for q in ap]


SIZES = [(-64, 'half'), (-16, '0.84'), (-4, '0.96'), (0, 'full'), (4, '1.04'), (16, '1.19'), (64, 'double')]


def whole(st, gs):
    # the working drives in the middle of a cycle, and the least size (as a volume reading beside 905)
    # at which division is on, over a ladder of sizes
    mid = phenotype(st, gs, (315 * 10 ** 9 * 3) // 4)
    on = None
    for dl, name in SIZES:
        T = (315 * 10 ** 9 * (1 << 20)) // int((1 << 20) * 2 ** (-dl / 64))      # the ladder only: not in a law
        d = phenotype(st, gs, T)
        if d[9] >= DIV_ON:
            on = name; break
    return mid, on


def classify(st, base, gs):
    b_mid, b_on = base
    mid, on = whole(st, gs)
    if on is None: return 'never divides'
    if on == 'half': return 'divides at every tick'
    work = [(m, b) for m, b in zip(mid[:6], b_mid[:6])]
    worst = min((1024 * m) // b for m, b in work)
    best = max((1024 * m) // b for m, b in work)
    other = any(m != b for m, b in zip(mid[6:9] + mid[10:], b_mid[6:9] + b_mid[10:]))
    size = '' if on == b_on else ', divides at ' + on
    if worst == 1024 and best == 1024 and not other: return 'no change' + size
    if worst < 512: return 'a working drive under half' + size
    if worst < 922: return 'a working drive down by over a tenth' + size
    if best > 1126: return 'a working drive up by over a tenth' + size
    return 'a small change' + size


def report():
    st = Still(1)
    class W:                                   # what start_genome needs of a world
        seed = 1
        def patterns(self): return st.rp, st.ap
    g0 = L12.start_genome(W())
    n = 100000; hit = 0; kinds = {}; lens = {}
    for t in range(n):
        gs, src, ev = copy(1, 1000 + t // 100, t % 100, t & 1, g0)
        if ev: hit += 1
        for i, what in ev: kinds[what.split(':')[0].split(' (')[0]] = kinds.get(what.split(':')[0].split(' (')[0], 0) + 1
        lens[len(gs)] = lens.get(len(gs), 0) + 1
    print(f'{n} copies of the starting genome (10 genes) with at least one error {hit} ({hit / n:.4f}; 1 - (63/64)^10 = {1 - (63 / 64) ** 10:.4f})')
    print('   errors by kind:', sorted(kinds.items(), key=lambda kv: -kv[1]))
    print('   genes in the copy:', sorted(lens.items()))
    base = whole(st, g0)
    print('the starting genome: working drives in mid cycle', base[0][:6], 'other drives', base[0][6:], 'division on from', base[1])
    cls = {}; seen = 0; t = 0
    examples = {}
    while seen < 1500:
        gs, src, ev = copy(1, 5000 + t // 100, t % 100, t & 1, g0); t += 1
        if len(ev) != 1 or ev[0][1].startswith('nothing'): continue
        seen += 1
        c = classify(st, base, gs)
        i, what = ev[0]
        where = 'working gene' if i < 6 else 'dividing gene' if i == 6 else 'gene that drives nothing'
        cls[(where, c)] = cls.get((where, c), 0) + 1
        examples.setdefault((where, c), what)
    print(f'{seen} copies with exactly one error that changes the genome, by the gene it fell in and what it does:')
    for where in ('working gene', 'dividing gene', 'gene that drives nothing'):
        tot = sum(v for (w, c), v in cls.items() if w == where)
        print(f'   {where}: {tot}')
        for (w, c), v in sorted(cls.items(), key=lambda kv: -kv[1]):
            if w == where: print(f'      {c}: {v} ({v / tot:.3f}); for example: {examples[(w, c)]}')
    allc = {}
    for (w, c), v in cls.items(): allc[c.split(',')[0]] = allc.get(c.split(',')[0], 0) + v
    print('   all genes together:', ', '.join(f'{c} {v / seen:.3f}' for c, v in sorted(allc.items(), key=lambda kv: -kv[1])))


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == 'world': world_case()
    else: report()
