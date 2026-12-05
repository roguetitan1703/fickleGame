# The lead's own working of law L12: the genome and its network (from genes to what a unit does).
# Written 5 Dec 2026, after choices 4, 5 and 8, research notes 86, 87, 89 and 90 with the lead's
# additions, and plan check 11. A draft: the law's page is written from it.
# Laws L1 and L4 to L11 with part (c) are included unchanged (imported from L11turn.py).
# Integers only. Copying a genome with errors is law L13's; here a daughter's genome is the parent's.
#
# A pattern is 16 bits. The strength between two patterns is 1,024 shifted down two places for
#   each bit in which they differ: 1024, 256, 64, 16, 4, 1, and nothing from six bits on.
# What a unit reads (choice 4's list, as far as the laws so far give it), each with a pattern
#   placed from the world's seed and a level from 0 to 1,024:
#     the built matter of each element and the volume, as whole-number logarithms (64 to a
#       doubling, from 2^24 to 2^40);
#     each internal pool (the oxidised and reduced form of each element, and the oxidant) as the
#       logarithm of its ratio to the built matter (64 to a doubling, 1,024 at equal amounts);
#     the usable energy as a share of the store's limit; the warmth of its place (law L8's factor,
#       halved).
# What the network can change at step 2, each with a pattern placed from the seed: for each
#   element the drives to reduce, to build and to break down (law L5); the drive to divide and
#   how uneven the division is (law L10).
# A gene holds: a basal level th (its expression with no regulator; below zero it is a threshold);
#   up to 4 sites, each a pattern and a weight from -1,024 to 1,024 (64 is a gain of one); and a
#   product: a pattern, a rate of making mk (of 65,536) and a rate of decay dk (of 1,024 a tick).
# Every TICK steps, for each unit, from what it holds at that moment:
#   c[g]  = P[g] // (T >> 10)                      the concentration of each product (T: built matter)
#   u[s]  = (sum of strength(site, reading) * level + sum of strength(site, product) * c) >> 10
#   x[g]  = th + (sum over its sites of weight * u >> 6), held between 0 and 1,024
#   made  = ((T >> 10) * x * mk) >> 16, and no more than fills the product to 4 times full scale
#   cost  = COST_EXP * (sum of made) of usable energy, which becomes heat in the unit's cell; if the
#           unit holds less, every made is scaled down in proportion. COST_EXP is law L5's cost of
#           building a unit of matter (2), none of it stored: a product held at full scale by a unit
#           that doubles costs 2 T for every 18 T spent on building, about a tenth, which is what
#           one operon expressed in full and for nothing costs E. coli (Stoebel, Dean and Dykhuizen
#           2008, read by the lead: 10.28% a generation, and the cost follows the amount made, not
#           the amount kept)
#   P[g]  = P[g] - ((P[g] * dk) >> 10) + made
#   drive of an act = (sum over products of strength(product, act) * c) >> 10, at most 1,024
#   The drive to divide is on when its drive is DIV_ON (8 of 1,024) or more: a signal is remade
#   every tick and must be cheap. (At 512 and at 64 a dim unit spent all it had on the signal and
#   never divided: versions 0a and 0b of this program.) The front daughter's share is
#   512 + (the drive of "uneven" >> 1).
# The drives hold until the next tick. At a division each product is shared like every other
#   amount (law L10), and the drive to divide of both daughters is off until the next tick.
import sys
import L5, L11turn
from L11turn import *
from L4 import rnd

TICK = 32
COST_EXP = L5.COST_SYN      # usable energy for one unit of product made (2; see above)
DIV_ON = 8                  # the drive to divide is on from 8 of 1,024
CMAX = 4096                 # a product is held at most at 4 times full scale
LOG0 = 24 * 64              # the logarithm of 2^24: where the readings of amounts begin
PLACE = 0x50415454          # the fourth number of the draws that place the patterns: PATT
SPARE = 0x53504152          # ... and of the patterns of the genes that are not expressed: SPAR
READS = ['built A', 'built B', 'built C', 'volume', 'pool ox A', 'pool red A', 'pool ox B',
         'pool red B', 'pool ox C', 'pool red C', 'pool oxidant', 'energy', 'warmth']
ACTS = ['reduce A', 'reduce B', 'reduce C', 'build A', 'build B', 'build C',
        'break A', 'break B', 'break C', 'divide', 'uneven']
POOLS = [AO, AR, BO, BR, CO, CR, OX]


def bits(p, q):
    return bin(p ^ q).count('1')


def strength(p, q):
    d = bits(p, q)
    return 1024 >> (2 * d) if d <= 5 else 0


def ilog(v):
    # 64 times the logarithm to base 2, piecewise linear: the place of the top bit and the next six
    if v <= 0: return 0
    p = v.bit_length() - 1
    return 64 * p + (((v << 6) >> p) & 63)


def place(seed):
    # the patterns of the 13 readings and the 11 acts: drawn in order, and drawn again while one
    # is within 3 bits of an earlier one (so no two have a strength of 16 or more between them)
    pats = []; again = 0
    for i in range(len(READS) + len(ACTS)):
        t = 0
        while True:
            p = rnd(seed, PLACE, i, t) & 0xFFFF
            if all(bits(p, q) >= 4 for q in pats): break
            t += 1; again += 1
        pats.append(p)
    return pats[:len(READS)], pats[len(READS):], again


def gene(th, sites, prod, mk, dk):
    return dict(th=th, sites=list(sites), prod=prod, mk=mk, dk=dk)


def clamp(v, lo, hi):
    return lo if v < lo else hi if v > hi else v


class World(L11turn.World):
    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.spent = 0                   # usable energy turned to heat by expression, in all
        self.cut = 0                     # ticks at which a unit could not pay and its making was scaled

    def patterns(self):
        if not hasattr(self, 'rp'): self.rp, self.ap, self.redrawn = place(self.seed)
        return self.rp, self.ap

    def readings(self, a):
        b = a['built']; T = sum(b)
        lv = [clamp(ilog(v) - LOG0, 0, 1024) for v in b]
        lv.append(clamp(ilog((T * a['sw']) >> 10) - LOG0, 0, 1024))
        lt = ilog(T)
        lv += [clamp(1024 + ilog(a['m'][s]) - lt, 0, 1024) if a['m'][s] > 0 else 0 for s in POOLS]
        lv.append(min(1024, (a['E'] * 1024) // (L5.STORE * T)) if T else 0)
        lv.append(min(1024, self.warm_cell(self.cell_of(a)) >> 1))
        return lv

    def conc(self, a):
        t = sum(a['built']) >> 10
        return [min(CMAX, p // t) if t else 0 for p in a['P']]

    def drives(self, a):
        rp, ap = self.patterns()
        c = self.conc(a)
        return [min(1024, sum(strength(g['prod'], q) * c[i] for i, g in enumerate(a['genome'])) >> 10) for q in ap]

    def express(self, a):
        # the expression x of every gene, from the readings and the products as they stand
        rp, ap = self.patterns()
        lv = self.readings(a); c = self.conc(a); gs = a['genome']
        xs = []
        for g in gs:
            tot = 0
            for pat, w in g['sites']:
                u = (sum(strength(pat, rp[r]) * lv[r] for r in range(len(rp)))
                     + sum(strength(pat, h['prod']) * c[j] for j, h in enumerate(gs))) >> 10
                tot += w * u
            xs.append(clamp(g['th'] + (tot >> 6), 0, 1024))   # >> rounds down, also below zero
        return xs

    def network(self):
        for a in self.p:
            if 'genome' not in a: continue
            gs = a['genome']; t = sum(a['built']) >> 10
            xs = self.express(a)
            kept = [p - ((p * g['dk']) >> 10) for p, g in zip(a['P'], gs)]
            made = [max(0, min((t * x * g['mk']) >> 16, CMAX * t - k)) for x, g, k in zip(xs, gs, kept)]
            cost = COST_EXP * sum(made)
            if cost > a['E']:
                f = (a['E'] * ONE) // cost
                made = [(q * f) >> 10 for q in made]
                cost = COST_EXP * sum(made)
                self.cut += 1
            a['P'] = [k + q for k, q in zip(kept, made)]
            a['E'] -= cost; self.c[HEAT][self.cell_of(a)] += cost; self.spent += cost
            d = self.drives(a)
            a['red'] = d[0:3]; a['syn'] = d[3:6]; a['brk'] = d[6:9]
            a['divide_at'] = 1 if d[9] >= DIV_ON else 0
            a['share'] = 512 + (d[10] >> 1)
            a['expr'] = xs; a['drv'] = d

    def will_divide(self):
        # the pieces that divide in this step, by law L10's own conditions and order
        left = [a for a in self.p if not ('sw' in a and sum(a['built']) == 0)]
        count = len(left); out = []
        for a in sorted(left, key=lambda q: q['n']):
            if 'sw' not in a or not a.get('divide_at') or sum(a['built']) < a['divide_at']: continue
            fb = sum((v * a['share']) >> 10 for v in a['built'])
            if fb < TMIN or sum(a['built']) - fb < TMIN or count >= NMAX: continue
            out.append(a); count += 1
        return out

    def lifecycle(self):
        for a in self.will_divide():
            if 'genome' not in a: continue
            fp = [(v * a['share']) >> 10 for v in a['P']]
            a['back'] = [v - f for v, f in zip(a['P'], fp)]; a['P'] = fp; a['front'] = a['n']
        super().lifecycle()
        for a in self.p:
            if 'back' in a:
                if a['n'] != a['front']: a['P'] = a['back']
                del a['back'], a['front']
                a['divide_at'] = 0                       # off in both daughters until the next tick

    def advance(self):
        if self.step % TICK == 0:
            en = self.energy()
            self.network()
            assert self.energy() == en, 'expression changed the energy'
        super().advance()


def start_genome(wd, th_div=-14471, th=2172, mk=1000):
    # The starting genome, version 1, written in readings and acts (choice 8) and translated into
    # this world's patterns.
    # Six genes, one for each of reduce and build for each element. Each holds its own product at a
    # level: a basal level th, and one site that matches its own product with the full negative
    # weight (the commonest circuit of a bacterium's genes). Its product lasts (growth alone dilutes
    # it), so the gene makes only what growth dilutes: nothing in a unit that does not grow, and
    # x = th - 16 c settles at c = 128 in a unit doubling in 1,486 steps (th 2,172, mk 1,000) and
    # at 135 in one that does not grow.
    # One gene that answers to the volume and drives division: its product is remade every tick,
    # so the drive follows the volume at once and is gone in the daughters. th_div: its
    # expression is 9 (a drive of 8) at a volume reading of 905 (built matter 315 thousand millions).
    # Three genes that are not expressed.
    rp, ap = wd.patterns()
    gs = [gene(th, [(ap[k], -1024)], ap[k], mk, 0) for k in range(6)]
    gs.append(gene(th_div, [(rp[READS.index('volume')], 1024)], ap[ACTS.index('divide')], 65535, 1024))
    for i in range(3):
        gs.append(gene(0, [(rnd(wd.seed, SPARE, i, 0) & 0xFFFF, 64)], rnd(wd.seed, SPARE, i, 1) & 0xFFFF, mk, 0))
    return gs


def give(wd, a, genome, c0=128):
    # a placed unit begins with its always-expressed products at the level they hold in growth
    t = sum(a['built']) >> 10
    a['genome'] = genome
    _, ap = wd.patterns()
    a['P'] = [c0 * t if g['prod'] in ap[:9] else 0 for g in genome]
    a['red'] = [0, 0, 0]; a['syn'] = [0, 0, 0]; a['brk'] = [0, 0, 0]
    a['divide_at'] = 0; a['share'] = 512


def growing(genome=True, extra=None, **kw):
    # law L10's case "growing": one unit in a lit world of 24 by 24 cells, by hand or by its genome
    wd = World(24, 24); wd.heatlaw = False
    L5.even(wd, {AO: BIG, BO: BIG, CO: BIG})
    wd.L0 = [4 * BIG, 4 * BIG]; wd.kw = [8, 4]
    if genome:
        a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G))
        gs = start_genome(wd, **kw)
        if extra: gs.append(extra(wd))
        give(wd, a, gs)
    else:
        a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G), red=(128,) * 3, syn=(128,) * 3)
        a['divide_at'] = 315 * 10 ** 9; a['share'] = 512
    return wd


def run_growing(label, steps=2000, **kw):
    wd = growing(**kw)
    sizes = []; last = wd.divided
    out = []
    while wd.step < steps:
        before = {a['n']: sum(a['built']) for a in wd.p}
        wd.run(1)
        if wd.divided != last:
            now = {a['n']: sum(a['built']) for a in wd.p}
            sizes += [(wd.step - 1, v) for n, v in before.items() if now.get(n, v) < v * 3 // 4]
            last = wd.divided
        if wd.step % 500 == 0:
            out.append(f'{wd.step}: {len(wd.p)} pieces, built {sum(sum(a["built"]) for a in wd.p) // 10 ** 9}')
    print(f'{label}: ' + '; '.join(out))
    print('   divisions at (step, built of the parent in thousand millions): '
          + ', '.join(f'({s}, {v // 10 ** 9})' for s, v in sizes[:12]))
    return wd, sizes


def report(part):
    if part in ('all', 'static'):
        from math import comb
        tot = 1 << 16
        some = sum(comb(16, d) for d in range(6)); strong = sum(comb(16, d) for d in range(4))
        print('strength by bits that differ:', [1024 >> (2 * d) if d <= 5 else 0 for d in range(8)])
        print(f'of two patterns drawn at random: some strength {some} of {tot} ({some / tot:.4f}); 16 or more {strong} ({strong / tot:.4f})')
        for seed in (1, 2, 3):
            rp, ap, again = place(seed)
            al = rp + ap
            least = min(bits(p, q) for i, p in enumerate(al) for q in al[:i])
            pairs = sum(1 for i, p in enumerate(al) for q in al[:i] if bits(p, q) <= 5)
            print(f'seed {seed}: 24 patterns placed, drawn again {again} times; least bits apart {least}; pairs with some strength {pairs} of 276')
        for v in (315 * 10 ** 9, 315 * 10 ** 9 // 2, 10 ** 11, 1 << 28):
            print(f'logarithm of {v:,}: {ilog(v)}; as a reading of an amount {clamp(ilog(v) - LOG0, 0, 1024)}')
        # one product in a unit that does not grow: th 1,024, mk 250, dk 16
        t = (3 * 10 ** 11) >> 10; p = 0; seq = []
        for n in range(1, 513):
            p = p - ((p * 16) >> 10) + ((t * 1024 * 250) >> 16)
            if n in (1, 8, 32, 64, 128, 256, 512): seq.append((n, p // t))
        print('a product made at 250 and decaying at 16, in a unit that does not grow, after ticks:', seq, '(250 in the end by the formula)')
        # the scan of single changes to one self-regulating gene of the starting genome: the level
        # its product settles at, its expression (what it costs) and the drive of its act, in a unit
        # doubling in 1,486 steps and in one that does not grow
        wd = World(24, 24); wd.heatlaw = False
        rp, ap = wd.patterns(); g0 = start_genome(wd)[0]; act = ap[0]

        def settle(g, grow):
            # the tick's own arithmetic for one gene alone, with T = 2^30 growing by grow / 65536 a tick
            t = 1 << 20; p = 128 * t
            for _ in range(4000):
                c = min(CMAX, p // t)
                u = sum(w * ((strength(pat, g['prod']) * c) >> 10) for pat, w in g['sites'])
                x = clamp(g['th'] + (u >> 6), 0, 1024)
                p = p - ((p * g['dk']) >> 10) + max(0, min((t * x * g['mk']) >> 16, CMAX * t - p))
                p = (p << 16) // (65536 + grow)             # growth dilutes: T grows, P does not
            c = min(CMAX, p // t)
            return c, x, min(1024, (strength(g['prod'], act) * c) >> 10)

        GROW = 986                                           # 2^(32/1486) - 1, in 65,536ths
        print('one self-regulating gene of the starting genome: (level, expression, drive) growing, and not growing')
        print('   as written:', settle(g0, GROW), settle(g0, 0))
        cases = {}
        for bit in range(16):
            g = dict(g0, prod=g0['prod'] ^ (1 << bit)); cases.setdefault(('a bit of the product', settle(g, GROW)), []).append(bit)
            g = dict(g0, sites=[(g0['sites'][0][0] ^ (1 << bit), -1024)]); cases.setdefault(('a bit of the site', settle(g, GROW)), []).append(bit)
        for (what, r), bs in sorted(cases.items()):
            print(f'   {what} changed ({len(bs)} of 16): {r}')
        for what, g in (('basal level less 16', dict(g0, th=g0['th'] - 16)), ('basal level plus 16', dict(g0, th=g0['th'] + 16)),
                        ('weight -1,024 to -1,008', dict(g0, sites=[(g0['sites'][0][0], -1008)])),
                        ('making halved', dict(g0, mk=500)), ('making doubled', dict(g0, mk=2000)),
                        ('the site lost', dict(g0, sites=[])), ('decay 16 a tick', dict(g0, dk=16))):
            print(f'   {what}: {settle(g, GROW)}')
        print('one bit changed in the site of the dividing gene (16 cases): its gain falls from 16 to 4, its expression stays 0 at any volume, and the unit never divides')
        print('one bit changed in the product of the dividing gene (16 cases): the drive is a quarter of the level, so expression must reach 33: the unit divides 2 levels (2%) larger')
        print('one bit changed in a gene that is not expressed (96 cases): nothing')
    if part in ('all', 'grow'):
        h, hs = run_growing('by hand', genome=False)
        g, gsz = run_growing('by its genome')
        a = min(g.p, key=lambda q: q['n'])
        print('   the unit of lowest number at the end: expression', a['expr'], 'drives', a['drv'])
        print(f'   usable energy turned to heat by expression: {g.spent:,}; ticks cut short for want of energy: {g.cut}')
        built = sum(sum(q['built']) for q in g.p) - 3 * G
        print(f'   beside the energy of building what was built since the start ((16 + 2) x {built:,}): {g.spent / (18 * built):.4f}')
    if part in ('all', 'burden'):
        rp_fast = lambda wd: gene(1024, [], rnd(wd.seed, SPARE, 9, 1) & 0xFFFF, 65535, 1024)
        rp_slow = lambda wd: gene(1024, [], rnd(wd.seed, SPARE, 9, 1) & 0xFFFF, 1000, 0)
        for label, ex in (('with a useless gene always expressed, its product lasting, made at 1,000', rp_slow),
                          ('with a useless gene held at 1,024 by a product remade every tick', rp_fast)):
            w2, _ = run_growing(label, extra=ex)
            print(f'   energy spent on expression {w2.spent:,}; ticks cut short {w2.cut}')


if __name__ == '__main__':
    report(sys.argv[1] if len(sys.argv) > 1 else 'all')
