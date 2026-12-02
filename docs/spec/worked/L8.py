# The lead's own working of law L8: heat. Written 4 Dec 2026, after research note 82 was read.
# Laws L1 and L4 to L7 are included unchanged (imported from L7.py).
# Integers only. Division rounds toward zero.
#
# What the note says that decides the form:
#   heat spreads through water 68 to 90 times faster than a small dissolved molecule;
#   a cell cannot be warmer than its water (a hundred-thousandth of a degree), and the stuff of
#     cells conducts heat only 2 to 4 times worse than water, so bodies do not hold heat back;
#   temperature is a property of the water column: where light is absorbed, what leaves at the
#     surface, how fast it evens out;
#   rates of living chemistry about double for each 10 degrees.
#
# The law:
#   heat is held in blocks of B by B cells (B = 2^hs; 8 by default), one amount for a block;
#   all heat made in a cell during a step (laws L5, L6, L7) is moved to the cell's block at the
#     end of the step;
#   between neighbouring blocks an eighth of the difference moves each step (law L1's form on
#     the grid of blocks: wraps across, closed at the floor). With blocks of 8 cells that is 64
#     times the fastest rate dissolved matter can have. Pieces are not in the way;
#   each block of the top row loses (h >> 10) * ks through the surface;
#   the temperature of a cell is its block's heat for one cell, t = h >> (2 * hs);
#   a rate is multiplied by warm(t), in 1,024ths: it doubles for every 2^tds above t0, in
#     straight pieces between the doublings, from a sixteenth to sixteen times;
#   it multiplies: oxidation by itself (L5 a), a piece's capacity (L5 c), the rate of
#     self-digestion (L7). Not light, not spreading, not exchange, not the leak of the store.
import sys
import L5, L6, L7
from L7 import *
from L4 import tdiv

HLIMIT = 1 << 60


class World(L7.World):
    heatlaw = True

    def __init__(self, w, h, hs=3, **kw):
        super().__init__(w, h, **kw)
        self.hs = hs
        assert w % (1 << hs) == 0 and h % (1 << hs) == 0, 'the world must be whole blocks'
        self.bw = w >> hs; self.bh = h >> hs
        self.hb = [0] * (self.bw * self.bh)     # heat held by each block
        self.ks = 0                             # a top block loses (h >> 10) * ks each step; at most 512
        self.t0 = 0                             # the temperature at which every rate is as written
        self.tds = 0                            # a rate doubles for every 2^tds of temperature; 0: no effect
        self.gone = 0                           # heat that has left through the surface, in all

    def block(self, cell):
        return ((cell // self.w) >> self.hs) * self.bw + ((cell % self.w) >> self.hs)

    def temp(self, cell):
        return self.hb[self.block(cell)] >> (2 * self.hs)

    def warm(self, t):
        if self.tds == 0: return ONE
        d = t - self.t0
        whole = d >> self.tds                   # rounds down, also below zero
        if whole >= 4: return ONE << 4
        if whole < -4: return ONE >> 4
        frac = (d - (whole << self.tds)) >> (self.tds - 10)
        return (ONE + frac) << whole if whole >= 0 else (ONE + frac) >> -whole

    def warm_cell(self, cell):
        return self.warm(self.temp(cell)) if self.heatlaw else ONE

    def rate(self, a):
        kd = super().rate(a)
        if not self.heatlaw: return kd
        cx = (a['x'] // CELL) % self.w
        cy = min(max(a['y'] // CELL, 0), self.h - 1)
        return (kd * self.warm_cell(cy * self.w + cx)) >> 10

    def energy(self):
        return super().energy() + sum(self.hb) + self.gone

    def advance(self):
        if not self.heatlaw: return super().advance()
        en = self.energy() - self.light
        old = self.hb[:]
        super().advance()                       # every other law; they read self.hb, which is still old
        new = old[:]
        row = self.c[HEAT]
        for cell, v in enumerate(row):          # heat made this step goes to its block
            if v: new[self.block(cell)] += v; row[cell] = 0
        bw, bh = self.bw, self.bh
        for j in range(bh):
            for i in range(bw):
                a = j * bw + i
                nb = [j * bw + (i + 1) % bw, j * bw + (i - 1) % bw]
                if j > 0: nb.append(a - bw)
                if j < bh - 1: nb.append(a + bw)
                for b in nb: new[a] -= tdiv(old[a] - old[b], 8)
                if j == 0:
                    q = (old[a] >> 10) * self.ks
                    new[a] -= q; self.gone += q
        assert min(new) >= 0 and max(new) < HLIMIT, 'heat of a block out of range'
        self.hb = new
        assert self.energy() - self.light == en, 'energy not accounted for'


# ---- the cases ----

HOT = 64 * 10 ** 9      # a block holding a thousand million for each of its 64 cells


def still(hs=3, w=32, h=32):
    # heat in one block of closed, dark water: it evens out and none is lost
    wd = World(w, h, hs=hs)
    wd.hb[0] = HOT
    return wd


def column(ks=0):
    # one block wide, eight deep, heat in the top block
    wd = World(8, 64)
    wd.hb[0] = HOT; wd.ks = ks
    return wd


def sun(ks=16, pieces=False):
    # light on a column of water with nothing in it: where the heat settles
    wd = World(8, 64)
    wd.L0 = [BIG, BIG]; wd.ks = ks
    return wd


def walled():
    # the wall of law L4 (eight touching pieces of passage 0 right across), heat above it only,
    # and dissolved matter (species 0) above it only
    wd = World(32, 24)
    for k in range(8): wd.add(2 * CELL + k * 4 * CELL, 12 * CELL, R0, 0)
    for j in range(8):
        for i in range(32): wd.c[0][j * 32 + i] = BIG
    for b in range(4): wd.hb[b] = HOT
    return wd


T0 = 64 * 10 ** 9       # the temperature at which rates are as written, in these cases
TDS = 34                # a rate doubles for every 17,179,869,184 above it
STEP = 1 << TDS


def alive(t0, light=4 * BIG):
    # the growing unit of law L7 ('lit'). The light and the loss at the surface (ks = 16) hold
    # the top blocks near 64 thousand million for a cell; t0 says what that is to the unit
    wd = World(24, 24)
    L5.even(wd, {AO: BIG, BO: BIG, CO: BIG})
    wd.L0 = [light, light]; wd.kw = [8, 4]
    wd.t0 = t0; wd.tds = TDS; wd.ks = 16
    wd.hb = [T0 * 64] * len(wd.hb)
    wd.add_lit(12 * CELL, 12 * CELL, opt=CAP, kt=2, pf=ONE, pb=ONE, ax=0, ay=-Q,
               red=(128,) * 3, syn=(128,) * 3, **L5.UNIT)
    return wd


def dead_at(temp):
    wd = World(24, 24)
    wd.t0 = T0; wd.tds = TDS
    wd.hb = [temp * 64] * len(wd.hb)
    wd.add_lit(12 * CELL, 12 * CELL, opt=CAP, pf=512, pb=512, ax=0, ay=-Q, built=(10 ** 11,) * 3)
    return wd


def rust_at(temp):
    # reduced A and oxidant evenly mixed (law L5's 'rust') at one temperature
    wd = World(8, 8)
    L5.even(wd, {AR: BIG, OX: BIG})
    wd.t0 = T0; wd.tds = TDS
    wd.hb = [temp * 64]
    return wd


CASES = {
    'still': still, 'still_one': lambda: still(hs=0, w=4, h=4), 'still_two': lambda: still(hs=1, w=4, h=8),
    'column': column, 'column_open': lambda: column(ks=16),
    'sun': sun, 'sun_closed': lambda: sun(ks=0),
    'walled': walled,
    'alive': lambda: alive(T0), 'alive_warm': lambda: alive(T0 - STEP), 'alive_cold': lambda: alive(T0 + STEP),
    'alive_plain': lambda: alive(0),            # set below: the same world with no effect of temperature
    'dead_warm': lambda: dead_at(T0 + STEP), 'dead_cold': lambda: dead_at(T0 - STEP),
    'rust_warm': lambda: rust_at(T0 + STEP + STEP // 2), 'rust_cold': lambda: rust_at(T0 - 3 * STEP),
}


def _plain():
    wd = alive(0); wd.tds = 0
    return wd


CASES['alive_plain'] = _plain


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(8):
        print('water', s, w.total(s), w.check(s))
    for a in w.p:
        print('pool', a['n'], *a['m'])
        if 'built' in a: print('built', a['n'], *a['built'], a['E'], a['kd'])
        if 'opt' in a: print('lit', a['n'], a['U'], a['lf'], a['lb'])
    print('held', w.clamp_cell, w.clamp_pool, w.scaled)
    print('light', w.entered, w.left)
    print('heat', sum(w.hb), w.gone)
    for j in range(w.bh):
        print('blocks', j, *w.hb[j * w.bw:(j + 1) * w.bw])


def report(part):
    if part == 'heat':
        wd = World(8, 8); wd.t0 = T0; wd.tds = TDS
        print('warm(t) for t = t0 + n/2 doublings, n = -10..10:',
              [wd.warm(T0 + n * STEP // 2) for n in range(-10, 11)])
        for name in ('still', 'still_one', 'still_two'):
            wd = CASES[name]()
            for n in (1, 10, 100, 1000):
                wd.run(n - wd.step)
                print(f'{name:10} step {n:6}: least {min(wd.hb):,} most {max(wd.hb):,} total {sum(wd.hb):,}')
        for name in ('column', 'column_open'):
            wd = CASES[name]()
            for n in (1, 10, 100, 1000, 3000):
                wd.run(n - wd.step)
                print(f'{name:11} step {n:5}: blocks from the top {[v // 10 ** 6 for v in wd.hb]} (millions)'
                      f' held {sum(wd.hb):,} gone {wd.gone:,}')
        for name in ('sun', 'sun_closed'):
            wd = CASES[name]()
            for n in (1, 100, 1000, 4000):
                g0 = wd.gone; wd.run(n - 1 - wd.step); g1 = wd.gone; wd.run(1)
                print(f'{name:10} step {n:6}: blocks from the top {[v // 10 ** 9 for v in wd.hb]} (thousand millions)'
                      f' entered each step {2 * BIG * 8:,} left as light {wd.left // wd.step:,}'
                      f' gone as heat in this step {wd.gone - g1:,}')
        wd = walled()
        for n in (100, 2000):
            wd.run(n - wd.step)
            print(f'walled step {n}: matter below the wall {wd.rows(16, 23):,} of {wd.total(0):,};'
                  f' heat by row of blocks {[sum(wd.hb[j * 4:(j + 1) * 4]) // 10 ** 9 for j in range(3)]}')
    if part == 'rates':
        for name in ('alive_plain', 'alive', 'alive_warm', 'alive_cold', 'dead_warm', 'dead_cold'):
            wd = CASES[name](); a = wd.p[0]
            for n in (1, 1000, 2000):
                wd.run(n - wd.step)
                print(f'{name:11} step {n:5}: built {a["built"]} energy {a["E"]:,} rate {a["kd"]}'
                      f' temperature {wd.temp(12 * 24 + 12):,}', flush=True)
        for name in ('rust_warm', 'rust_cold'):
            wd = CASES[name]()
            for n in (1, 100):
                wd.run(n - wd.step)
                print(f'{name:10} step {n:4}: reduced A in one cell {wd.c[AR][0]:,} temperature {wd.temp(0):,}')


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    report(sys.argv[1] if len(sys.argv) > 1 else 'heat')
