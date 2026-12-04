# The lead's own working of law L5: the chemistry of three elements, an oxidant, built matter,
# and the account of energy. Laws L1 and L4 are included unchanged (imported from L4.py).
# Integers only. Division rounds toward zero. Pieces do not move here.
#
# The secondary compounds and the law of degradation are not in this law.
#
# Worked 3 Dec 2026 before research note 79 was read; after it, oxidation by itself was given
# a rate for each element (it was one rate for all). No other arithmetic changed.
import sys
import L4
from L4 import CELL, ONE, BIG, EIGHTH, R0, tdiv, rnd

# the species of the water, by number
AO, AR, BO, BR, CO, CR, OX, HEAT = range(8)
ELEMENTS = [(AO, AR), (BO, BR), (CO, CR)]      # for each element: its oxidised and reduced form
NAMES = 'ABC'

# energy, in whole units, for one unit of matter
E_RED = 8       # held by reduced matter above oxidised
E_BOND = 1      # held by built matter above reduced
# one efficiency of one half: an act that stores energy costs twice what is stored;
# an act that frees energy yields half of it as usable energy.
COST_RED = 2 * E_RED        # 16, of which 8 is stored and 8 becomes heat
GAIN_OXI = E_RED // 2       # 4 usable, and 4 becomes heat
COST_SYN = 2 * E_BOND       # 2, of which 1 is stored and 1 becomes heat
STORE = 4                   # usable energy a piece can hold, for one unit of its built matter (trial)
K_SELF = (1, 1, 1)          # oxidation by itself in the water, for each element (trial).
                            # In reality this runs from minutes (ferrous iron) to never (note 79).


class World(L4.World):
    def __init__(self, w, h, obstruct=True, exchange=True):
        ease = [ONE] * 7 + [0]                  # a piece holds no heat
        super().__init__(w, h, [EIGHTH] * 8, obstruct=obstruct, exchange=exchange, ease=ease)
        self.kself = list(K_SELF)
        self.light = 0                          # energy that has come in from outside, in all
        self.scaled = 0                         # times a piece's spending was cut to its store

    def add_unit(self, x, y, r=R0, pt=410, pf=64, pb=64, built=(0, 0, 0), energy=0, kd=0, kt=0,
                 red=(0, 0, 0), oxi=(0, 0, 0), syn=(0, 0, 0), brk=(0, 0, 0), income=0):
        self.add(x, y, r, pt, pf, pb)
        a = self.p[-1]
        a.update(built=list(built), E=energy, kd=kd, kt=kt, red=red, oxi=oxi, syn=syn, brk=brk,
                 income=income)
        return a

    # ---- the three things that never change, and the account of energy ----
    def element(self, k):
        o, r = ELEMENTS[k]
        return (sum(self.c[o]) + sum(self.c[r])
                + sum(a['m'][o] + a['m'][r] + a.get('built', [0, 0, 0])[k] for a in self.p))

    def reduced(self):
        t = 0
        for (o, r) in ELEMENTS:
            t += sum(self.c[r]) + sum(a['m'][r] for a in self.p)
        return t + sum(sum(a.get('built', [0, 0, 0])) for a in self.p)

    def oxidant(self):
        return sum(self.c[OX]) + sum(a['m'][OX] for a in self.p)

    def energy(self):
        built = sum(sum(a.get('built', [0, 0, 0])) for a in self.p)
        return (E_RED * self.reduced() + E_BOND * built + sum(a.get('E', 0) for a in self.p)
                + sum(self.c[HEAT]))

    def potential(self):
        # usable energy, and what oxidising all reduced and built matter would still yield
        return sum(a.get('E', 0) for a in self.p) + GAIN_OXI * self.reduced()

    def advance(self):
        w, h = self.w, self.h
        el = [self.element(k) for k in range(3)]
        redox = self.oxidant() - self.reduced()
        en = self.energy() - self.light
        pot = self.potential(); lit = self.light
        old = [row[:] for row in self.c]
        oldm = [a['m'][:] for a in self.p]
        oldpos = [(a['x'], a['y']) for a in self.p]     # heat goes to the cell of the centre at the start
        step = self.step
        super().advance()                       # laws L1 and L4, from old values
        c = self.c
        # (1) oxidation by itself, in every cell of the water
        for i in range(w * h):
            ox = old[OX][i]
            if ox < 65536: continue
            for k, (o, r) in enumerate(ELEMENTS):
                xr = old[r][i]
                q = (((xr >> 16) * (ox >> 16)) >> 8) * self.kself[k]
                q = min(q, xr >> 3, ox >> 4)
                if q: q = min((q * self.warm_cell(i)) >> 10, xr >> 3, ox >> 4)     # law L8; 1,024 without it
                if q:
                    c[r][i] -= q; c[o][i] += q; c[OX][i] -= q; c[HEAT][i] += E_RED * q
        # (2) and (3): each piece
        for a, m, (px, py) in zip(self.p, oldm, oldpos):
            if 'built' not in a: continue
            cx = (px // CELL) % w
            cy = min(max(py // CELL, 0), h - 1)
            cell = cy * w + cx
            b = a['built']
            heat = 0
            # (2) decay of built matter into the pool
            dec = []
            for k in range(3):
                v = b[k] * a['kd']
                q = v >> 20
                if (rnd(self.seed, step, a['n'], k) & ((1 << 20) - 1)) < (v & ((1 << 20) - 1)): q += 1
                dec.append(min(q, max(b[k] >> 3, min(b[k], 1))))     # an eighth; 1 where 1 to 7 are left (5 Dec)
            # (3) what the piece does by its own action, each as a share of its capacity
            cap = (b[1] * a['kt']) >> 10
            cap = (cap * self.warm_cell(cell)) >> 10                               # law L8; 1,024 without it
            dsum = max(ONE, sum(a['red']) + sum(a['oxi']) + sum(a['syn']) + sum(a['brk']))
            red, oxi, syn, brk = [], [], [], []
            for k, (o, r) in enumerate(ELEMENTS):
                red.append(min((cap * a['red'][k]) // dsum, m[o] >> 2))
                oxi.append(min((cap * a['oxi'][k]) // dsum, m[r] >> 3, m[OX] >> 3))
                syn.append(min((cap * a['syn'][k]) // dsum, m[r] >> 3))
                brk.append(min((cap * a['brk'][k]) // dsum, b[k] >> 3))
            cost = COST_RED * sum(red) + COST_SYN * sum(syn)
            if cost > a['E']:
                f = (a['E'] * ONE) // cost
                red = [(q * f) >> 10 for q in red]
                syn = [(q * f) >> 10 for q in syn]
                cost = COST_RED * sum(red) + COST_SYN * sum(syn)
                self.scaled += 1
            for k, (o, r) in enumerate(ELEMENTS):
                a['m'][o] += oxi[k] - red[k]
                a['m'][r] += red[k] - oxi[k] - syn[k] + brk[k] + dec[k]
                a['m'][OX] += red[k] - oxi[k]
                b[k] += syn[k] - brk[k] - dec[k]
            heat += E_RED * sum(red) + (E_RED - GAIN_OXI) * sum(oxi) + E_BOND * sum(syn)
            heat += E_BOND * (sum(brk) + sum(dec))
            e = a['E'] - cost + GAIN_OXI * sum(oxi) + a['income']
            self.light += a['income']
            top = STORE * sum(b)
            if e > top:
                heat += e - top; e = top
            a['E'] = e
            c[HEAT][cell] += heat
        assert min(min(row) for row in c) >= 0, 'negative amount in the water'
        for a in self.p:
            assert min(a['m']) >= 0 and min(a.get('built', [0])) >= 0 and a.get('E', 0) >= 0, 'negative in a piece'
        assert [self.element(k) for k in range(3)] == el, 'an element changed'
        assert self.oxidant() - self.reduced() == redox, 'oxidant less reduced matter changed'
        assert self.energy() - self.light == en, 'energy not accounted for'
        # with no energy from outside, what could still be made usable never rises
        assert self.light != lit or self.potential() <= pot, 'usable energy from nothing'

    seed = 1

    def warm_cell(self, cell):
        # law L8: what the temperature of this cell multiplies a rate by, in 1,024ths
        return ONE


# ---- the cases ----

def even(w, amounts):
    for s, v in amounts.items(): w.c[s] = [v] * (w.w * w.h)


def rust():
    # reduced A and oxidant, evenly mixed, nothing else
    w = World(8, 8)
    even(w, {AR: BIG, OX: BIG})
    return w


def persist():
    # the three reduced forms with oxidant; A oxidises by itself four times as fast as B, C never
    w = World(8, 8)
    even(w, {AR: BIG, BR: BIG, CR: BIG, OX: BIG})
    w.kself = [4, 1, 0]
    return w


def front():
    # reduced A in the left half, oxidant in the right half
    w = World(32, 8)
    for j in range(8):
        for i in range(32):
            w.c[AR if i < 16 else OX][j * 32 + i] = BIG
    return w


UNIT = dict(built=(10 ** 11, 10 ** 11, 10 ** 11))


def decay(kd=64, built=(10 ** 11, 10 ** 11, 10 ** 11)):
    # a piece of built matter with nothing alive in it, in empty water
    w = World(24, 24)
    w.add_unit(12 * CELL, 12 * CELL, built=built, kd=kd, pf=512, pb=512)
    return w


def light_fed(income=2 * 10 ** 9, energy=0):
    # a piece fed energy by hand, in water holding the three oxidised forms: it takes them up,
    # reduces them and builds
    w = World(24, 24)
    even(w, {AO: BIG, BO: BIG, CO: BIG})
    w.add_unit(12 * CELL, 12 * CELL, kt=2, pf=ONE, pb=ONE, income=income, energy=energy,
               red=(128, 128, 128), syn=(128, 128, 128), **UNIT)
    return w


def dark_fed(oxidant=BIG):
    # a piece with no energy coming in, in water holding the three reduced forms and oxidant:
    # it oxidises A for energy and builds from B and C
    w = World(24, 24)
    even(w, {AR: BIG, BR: BIG, CR: BIG, OX: oxidant})
    w.add_unit(12 * CELL, 12 * CELL, kt=2, pf=ONE, pb=ONE, oxi=(256, 0, 0), syn=(0, 128, 128), **UNIT)
    return w


def flooded():
    # far more energy than the piece can hold or use (kept small enough that the heat in one
    # cell stays under the limit of 2 to the power 46)
    w = World(24, 24)
    even(w, {AO: BIG})
    w.add_unit(12 * CELL, 12 * CELL, kt=2, pf=ONE, pb=ONE, income=10 ** 11, red=(64, 0, 0), **UNIT)
    return w


def cycle():
    # no energy from outside: a piece with a store reduces A and oxidises it again. Its usable
    # energy can only fall (reducing a unit costs 16, oxidising it returns 4).
    w = World(24, 24)
    even(w, {AO: BIG})
    w.add_unit(12 * CELL, 12 * CELL, kt=2, pf=ONE, pb=ONE, energy=10 ** 11,
               red=(256, 0, 0), oxi=(256, 0, 0), **UNIT)
    return w


def sinking():
    # a piece of built matter decaying while it sinks 1,024 units a step (weight 2^25 by law L2):
    # its heat goes to the cell its centre is in at the start of each step
    w = World(16, 48)
    w.add_unit(8 * CELL + 1000, 8 * CELL + 500, kd=4096, pf=512, pb=512, **UNIT)
    w.drift = 1024
    return w


CASES = {
    'cycle': cycle, 'sinking': sinking,
    'rust': rust, 'persist': persist, 'front': front,
    'decay': decay, 'decay_small': lambda: decay(kd=64, built=(100, 100, 100)),
    'light_fed': light_fed, 'light_starved': lambda: light_fed(income=0),
    'dark_fed': dark_fed, 'dark_no_oxidant': lambda: dark_fed(oxidant=0),
    'flooded': flooded,
}


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(8):
        print('water', s, w.total(s), w.check(s))
    for a in w.p:
        print('pool', a['n'], *a['m'])
        if 'built' in a: print('built', a['n'], *a['built'], a['E'])
    print('held', w.clamp_cell, w.clamp_pool, w.scaled)


def report():
    print('--- oxidation by itself, evenly mixed: reduced A, oxidised A, oxidant, heat for one cell')
    w = rust()
    for n in (1, 100, 1000, 10000):
        w.run(n - w.step)
        print(f'rust step {n:6}: {w.c[AR][0]:>13,} {w.c[AO][0]:>13,} {w.c[OX][0]:>13,} {w.c[HEAT][0]:>14,}')
    print('--- reduced A on the left, oxidant on the right: totals, and heat by column at the end')
    w = front()
    for n in (200, 2000):
        w.run(n - w.step)
        print(f'front step {n:5}: reduced {w.total(AR):>15,} oxidised {w.total(AO):>15,} oxidant {w.total(OX):>15,}'
              f' heat {w.total(HEAT):>16,}')
    print('--- a piece of built matter decaying in empty water')
    for name in ('decay', 'decay_small'):
        w = CASES[name]()
        for n in (100, 1000, 10000):
            w.run(n - w.step)
            a = w.p[0]
            print(f'{name:11} step {n:6}: built {a["built"]}  pool reduced {[a["m"][r] for (_, r) in ELEMENTS]}'
                  f'  in the water {[w.total(r) for (_, r) in ELEMENTS]}  heat {w.total(HEAT):,}')
    print('--- pieces acting by hand: built matter, pool, usable energy, oxidant in the water, heat')
    for name in ('light_fed', 'light_starved', 'dark_fed', 'dark_no_oxidant', 'flooded'):
        w = CASES[name]()
        for n in (100, 1000, 5000):
            w.run(n - w.step)
            a = w.p[0]
            print(f'{name:15} step {n:5}: built {a["built"]} energy {a["E"]:,} oxidant in water {w.total(OX):,}'
                  f' heat {w.total(HEAT):,} cut {w.scaled}')
        print(f'{"":15} pool {a["m"][:7]} light in {w.light:,}')


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    report()
