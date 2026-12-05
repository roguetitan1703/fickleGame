# The lead's own working of law L12: the genome and its network (from genes to what a unit does).
# Written 5 Dec 2026, after choices 4, 5 and 8, research notes 86, 87, 89 and 90 with the lead's
# additions, Stoebel, Dean and Dykhuizen 2008 read in full, and plan check 11.
# Version 2 of the same day: a product is a share of the unit's machinery (its built B), not an
# amount beside it. Version 1 (products as amounts paid for in usable energy) is in the history
# of this file; why it was left is in the lead's notes.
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
#   product: a pattern, a strength of making mk (0 to 65,535) and a rate of decay dk (of 1,024 a tick).
# A unit holds for each gene the part P of its built B that is that gene's product. The parts add
#   up to its built B or a little less.
# Every TICK steps, for each unit, from what it holds at that moment (B: its built B):
#   c[g]  = P[g] as a share of B, in 1,024ths, rounded
#   u[s]  = (sum of strength(site, reading) * level + sum of strength(site, product) * c) >> 10
#   x[g]  = th + (sum over its sites of weight * u >> 6), held between 0 and 1,024
#   lost  = (P * dk) >> 10 of each product is taken apart
#   What is then not held by any product (what was taken apart, what the unit has built since the
#   last tick, and any remainder) is divided among the genes in proportion to x * mk: the unit's
#   machinery is always in use, and a gene's share of what is made is its share of expression.
#   (If the unit's built B has shrunk below what the products hold, each is first cut in proportion.)
#   cost  = COST_EXP for each unit of product made again in place of what was taken apart (never for
#           what growth adds: law L5 was paid for that), from the usable energy, as heat in the
#           unit's cell. COST_EXP is law L5's cost of building (2). If the unit holds less, less is
#           taken apart, in proportion.
#   drive of an act = (sum over products of strength(product, act) * c) >> 10, at most 1,024
#   The drive to divide is on when its drive is DIV_ON (8 of 1,024) or more. The front daughter's
#   share is 512 + (the drive of "uneven" >> 1).
# The drives hold until the next tick. At a division each P is shared like every other amount (law
#   L10), and the drive to divide of both daughters is off until the next tick.
import sys
import L5, L11turn
from L11turn import *
from L4 import rnd

TICK = 32
COST_EXP = L5.COST_SYN      # usable energy for one unit of product made again (2)
DIV_ON = 8                  # the drive to divide is on from 8 of 1,024
MK_DIV = 16384              # the strength of making of the starting genome's dividing gene
DK0 = 4                     # the decay of the starting genome's lasting products, of 1,024 a tick
LOG0 = 24 * 64              # the logarithm of 2^24: where the readings of amounts begin
PLACE = 0x50415454          # the fourth number of the draws that place the patterns: PATT
SPARE = 0x53504152          # ... and of the patterns of the genes that drive nothing: SPAR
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


def shares(P, B):
    return [min(1024, (p * 1024 + B // 2) // B) for p in P] if B > 0 else [0] * len(P)


def hold(P, B):
    # the parts as they are, cut in proportion where they add up to more than the built B
    s = sum(P)
    return [(p * B) // s for p in P] if s > B else list(P)


def tick_parts(P, B, E, xs, gs):
    # the tick's arithmetic on the parts alone: the new parts, the cost taken, and whether it was cut short
    lost = [(p * g['dk']) >> 10 for p, g in zip(P, gs)]
    Q, made = remake(P, B, xs, gs, lost)
    cost = COST_EXP * min(sum(lost), made)
    cut = 0
    if cost > E:
        f = (E * ONE) // cost
        lost = [(q * f) >> 10 for q in lost]
        Q, made = remake(P, B, xs, gs, lost)
        cost = COST_EXP * min(sum(lost), made)
        cut = 1
        if cost > E:
            Q = hold(P, B); cost = 0; cut = 2
    return Q, cost, cut


def remake(P, B, xs, gs, lost):
    # take `lost` apart and divide what no product holds among the genes by x * mk
    kept = [p - l for p, l in zip(P, lost)]
    s = sum(kept)
    if s > B:
        kept = [(k * B) // s for k in kept]; s = sum(kept)
    free = B - s
    es = [x * g['mk'] for x, g in zip(xs, gs)]
    tot = sum(es)
    new = [(free * e) // tot for e in es] if tot else [0] * len(es)
    return [k + n for k, n in zip(kept, new)], sum(new)


class World(L11turn.World):
    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.spent = 0                   # usable energy turned to heat by remaking products, in all
        self.cut = 0                     # ticks at which a unit could not pay for all of it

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

    def drives(self, a):
        rp, ap = self.patterns()
        c = shares(a['P'], a['built'][1])
        return [min(1024, sum(strength(g['prod'], q) * c[i] for i, g in enumerate(a['genome'])) >> 10) for q in ap]

    def express(self, a):
        # the expression x of every gene, from the readings and the products as they stand
        rp, ap = self.patterns()
        lv = self.readings(a); c = shares(a['P'], a['built'][1]); gs = a['genome']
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
            gs = a['genome']; B = a['built'][1]
            xs = self.express(a)
            lost = [(p * g['dk']) >> 10 for p, g in zip(a['P'], gs)]
            P, made = remake(a['P'], B, xs, gs, lost)
            cost = COST_EXP * min(sum(lost), made)
            if cost > a['E']:
                f = (a['E'] * ONE) // cost
                lost = [(q * f) >> 10 for q in lost]
                P, made = remake(a['P'], B, xs, gs, lost)
                cost = COST_EXP * min(sum(lost), made)
                self.cut += 1
                if cost > a['E']:
                    # the correction of 5 Dec 2026: where the built B has fallen below what the products
                    # hold, what is made is a remainder of rounding that the cut does not shrink; a unit
                    # that cannot pay for it takes nothing apart and makes nothing at this tick
                    P = hold(a['P'], B); cost = 0
            a['P'] = P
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
            assert self.energy() == en, 'remaking products changed the energy'
            for a in self.p:
                assert 'genome' not in a or (min(a['P']) >= 0 and sum(a['P']) <= a['built'][1]), 'products beyond the machinery'
        super().advance()


def th_for(dk, on, flow=3, at=905, mk=None):
    # the basal level of the dividing gene for which its product reaches a drive of `on` at a volume
    # reading of `at` (built matter 315 thousand millions), in a unit whose lasting products decay
    # at dk and which adds `flow` 1,024ths to its machinery in a tick (3: law L10's dim case, from
    # the trace). The other genes' x * mk add
    # up to 2^20, so the share it settles at is (dk + flow) * x * mk / 2^20 of 1,024, and it counts
    # from on - 1/2.
    if mk is None: mk = MK_DIV
    need = -(-((2 * on - 1) << 20) // (2 * (dk + flow) * mk))
    return need - 16 * at


def start_genome(wd, th_div=None, dk=None):
    # The starting genome, version 2, written in readings and acts (choice 8) and translated into
    # this world's patterns. It is the hand-made unit and nothing more.
    # Six working genes, one for each of reduce and build for each element: always expressed in
    # full, each with a strength of making of 128, so each holds an eighth of the machinery, which
    # is the hand-made unit's drive of 128.
    # Three genes whose products drive nothing, with strengths of 86, 85 and 85: they hold the
    # quarter of its capacity that the hand-made unit leaves unused. Their patterns are drawn from
    # the seed, and drawn again while one has any strength with any of the 24 placed patterns.
    # Every one of these products is taken apart at dk (DK0 of 1,024 a tick).
    # One gene that answers to the volume and drives division: its product is taken apart in full
    # every tick, so its share follows the volume at once and is gone in the daughters. Its strength
    # of making is MK_DIV, so that a small expression takes a share of what is free in a tick.
    if dk is None: dk = DK0
    if th_div is None: th_div = th_for(dk, DIV_ON)
    rp, ap = wd.patterns()
    gs = [gene(1024, [], ap[k], 128, dk) for k in range(6)]
    gs.append(gene(th_div, [(rp[READS.index('volume')], 1024)], ap[ACTS.index('divide')], MK_DIV, 1024))
    for i, mk in enumerate((86, 85, 85)):
        gs.append(gene(1024, [], spare(wd, i), mk, dk))
    return gs


def spare(wd, i):
    # the pattern of a product that drives nothing and meets nothing
    rp, ap = wd.patterns(); t = 0
    while True:
        p = rnd(wd.seed, SPARE, i, t) & 0xFFFF
        if all(bits(p, q) >= 6 for q in rp + ap): return p
        t += 1


def give(wd, a, genome):
    # a placed unit begins with its machinery divided as its genome divides it when all are expressed
    B = a['built'][1]
    es = [(1024 if g['th'] > 0 else 0) * g['mk'] for g in genome]
    a['genome'] = genome
    a['P'] = [(B * e) // sum(es) for e in es]
    a['red'] = [0, 0, 0]; a['syn'] = [0, 0, 0]; a['brk'] = [0, 0, 0]
    a['divide_at'] = 0; a['share'] = 512


def growing(genome=True, change=None, light=4, **kw):
    # law L10's case "growing": one unit in a lit world of 24 by 24 cells, by hand or by its genome
    wd = World(24, 24); wd.heatlaw = False
    L5.even(wd, {AO: BIG, BO: BIG, CO: BIG})
    wd.L0 = [light * BIG, light * BIG]; wd.kw = [8, 4]
    if genome:
        a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G))
        gs = start_genome(wd, **kw)
        if change: change(wd, gs)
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
    if kw.get('genome', True):
        a = min(wd.p, key=lambda q: q['n'])
        built = sum(sum(q['built']) for q in wd.p) - 3 * G
        print(f'   the unit of lowest number at the end: drives {a["drv"]}; shares of its machinery {shares(a["P"], a["built"][1])}')
        print(f'   energy spent on remaking products {wd.spent:,} ({wd.spent / (18 * built):.3f} of the energy of building what was built);'
              f' ticks at which a unit could not pay for all of it: {wd.cut}')
    sys.stdout.flush()
    return wd, sizes


def settle(gs, grow, ticks=3000):
    # the tick's own arithmetic for a whole genome in a unit whose built B grows by grow / 65536 a
    # tick and whose expression is fixed at its basal levels: the share each product settles at
    B = 1 << 36
    xs = [clamp(g['th'], 0, 1024) for g in gs]
    es = [x * g['mk'] for x, g in zip(xs, gs)]
    P = [(B * e) // max(1, sum(es)) for e in es]
    for _ in range(ticks):
        B += (B * grow) >> 16
        lost = [(p * g['dk']) >> 10 for p, g in zip(P, gs)]
        P, _ = remake(P, B, xs, gs, lost)
    return shares(P, B)


def report(part):
    global DIV_ON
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
        print('basal level of the dividing gene, and its expression at a volume reading of 905:',
              th_for(DK0, DIV_ON), th_for(DK0, DIV_ON) + 16 * 905)
        # the shares the starting genome settles at, and what one change to it does
        wd = World(24, 24); wd.heatlaw = False
        rp, ap = wd.patterns(); g0 = start_genome(wd)
        GROW = 986                                           # 2^(32/1486) - 1, in 65,536ths
        work = lambda gs: [g for i, g in enumerate(gs) if i != 6]      # all but the dividing gene
        print('the starting genome without its dividing gene, shares of the machinery in a unit doubling in 1,486 steps:',
              settle(work(g0), GROW), '; in one that does not grow:', settle(work(g0), 0))

        def changed(what, f):
            gs = [dict(g) for g in work(g0)]; f(gs)
            s = settle(gs, GROW)
            d = [min(1024, sum(strength(g['prod'], q) * s[i] for i, g in enumerate(gs)) >> 10) for q in ap[:6]]
            print(f'   {what}: shares {s}; the six working drives {d}')
        changed('as written', lambda gs: None)
        changed('one bit of the first gene\'s product changed', lambda gs: gs[0].update(prod=gs[0]['prod'] ^ 1))
        changed('the first gene\'s basal level 1,024 to 512', lambda gs: gs[0].update(th=512))
        changed('the first gene\'s strength of making 128 to 129', lambda gs: gs[0].update(mk=129))
        changed('the first gene\'s strength of making doubled', lambda gs: gs[0].update(mk=256))
        changed('the first gene\'s decay doubled', lambda gs: gs[0].update(dk=2 * DK0))
        changed('one gene that drives nothing silenced (basal level 0)', lambda gs: gs[6].update(th=0))
        changed('all three that drive nothing silenced', lambda gs: [g.update(th=0) for g in gs[6:]])
        changed('a tenth gene that drives nothing, expressed in full at a strength of 128', lambda gs: gs.append(gene(1024, [], 0, 128, DK0)))
    if part in ('all', 'leak'):
        # what the six working products of the starting genome drive that they are not written for,
        # over the worlds of seeds 1 to 4,000: the drive that leaks into each other act
        most = {}
        for seed in range(1, 4001):
            rp, ap, _ = place(seed)
            for j, name in enumerate(ACTS):
                d = sum(strength(ap[k], ap[j]) * 128 for k in range(6) if k != j) >> 10
                if d: most.setdefault(name, []).append(d)
        print('seeds 1 to 4,000, the starting genome: worlds in which the working products leak a drive into an act, and the greatest leak:',
              '; '.join(f'{n} {len(v)} worlds, at most {max(v)}' for n, v in most.items()))
    if part == 'trace':
        # the dividing gene's expression and share, tick by tick, round the first division (dim)
        wd = growing()
        while wd.step < 1300:
            wd.run(1)
            if wd.step % TICK == 1 and wd.step > 800:
                a = min(wd.p, key=lambda q: q['n'])
                print(wd.step - 1, len(wd.p), sum(a['built']) // 10 ** 8, 'reading', wd.readings(a)[3],
                      'x', a['expr'][6], 'part of 2^20', (a['P'][6] << 20) // a['built'][1], 'drive', a['drv'][9])
    if part == 'scan':
        # the two numbers the lead chose between: the decay of the lasting products and the drive
        # from which division is on, each with the dividing gene's basal level set for the dim case;
        # in the dim case (light 4) and in a bright one (light 16)
        run_growing('by hand, dim', genome=False)
        run_growing('by hand, bright', genome=False, light=16)
        for dk in (8, 4, 2):
            run_growing(f'decay {dk}, basal level {th_for(dk, DIV_ON)}, dim', dk=dk)
            run_growing(f'decay {dk}, bright', dk=dk, light=16)
    if part in ('all', 'grow'):
        run_growing('by hand', genome=False)
        run_growing('by its genome')
        run_growing('by hand, bright (four times the light)', genome=False, light=16)
        run_growing('by its genome, bright', light=16)
    if part in ('all', 'burden'):
        def useless(wd, gs): gs.append(gene(1024, [], spare(wd, 9), 128, DK0))
        def lean(wd, gs):
            for g in gs[7:]: g['th'] = 0
        run_growing('with a tenth gene that drives nothing, at a strength of 128', change=useless)
        run_growing('with the three genes that drive nothing silenced', change=lean)
        def bit(wd, gs): gs[6]['prod'] ^= 1
        run_growing('one bit of the product of the dividing gene changed, bright', change=bit, light=16)


    if part in ('all', 'short'):
        # the case the first world runs stopped on (E032, run G2, unit 545 at the tick of step 30,496): a
        # remnant whose built B has fallen 2.3% since its last tick, with a store of 9
        P = [11280775] * 6 + [0, 7579263, 7491136, 7491136]
        B = 88160329
        gs = [dict(mk=128, dk=4)] * 6 + [dict(mk=MK_DIV, dk=1024), dict(mk=86, dk=4), dict(mk=85, dk=4), dict(mk=85, dk=4)]
        xs = [1024] * 6 + [0, 1024, 1024, 1024]
        print(f'a unit whose built B fell since its last tick: the parts add up to {sum(P):,}, the built B is {B:,}')
        lost = [(p * g['dk']) >> 10 for p, g in zip(P, gs)]
        Q, made = remake(P, B, xs, gs, lost)
        print(f'   taken apart {sum(lost):,}; made {made} (a remainder of rounding); cost {COST_EXP * min(sum(lost), made)}')
        for E in (100, 12, 11, 9, 1, 0):
            Q, cost, cut = tick_parts(P, B, E, xs, gs)
            print(f'   usable energy {E}: cost taken {cost}, energy after {E - cost}, cut short: {("no", "yes", "yes, and nothing made")[cut]};'
                  f' parts add up to {sum(Q):,} ({B - sum(Q)} of the built B held by no product)')
        worst = 0; n = 0; third = 0
        for B0 in range(90_000_000, 90_002_000, 7):
            for fall in (0, 3, 900_000, 2_085_856):
                P0 = [(B0 * x * g['mk']) // sum(x * g['mk'] for x, g in zip(xs, gs)) for x, g in zip(xs, gs)]
                for E in range(0, 40):
                    Q, cost, cut = tick_parts(P0, B0 - fall, E, xs, gs)
                    n += 1; worst = max(worst, cost - E); third += cut == 2
                    assert cost <= E and all(q >= 0 for q in Q) and sum(Q) <= B0 - fall
        print(f'   over {n:,} cases (built B fallen by 0 to 2.3%, energy 0 to 39): the cost never passes the energy; nothing made in {third:,}')


if __name__ == '__main__':
    report(sys.argv[1] if len(sys.argv) > 1 else 'all')
