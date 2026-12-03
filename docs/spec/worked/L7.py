# The lead's own working of law L7: self-digestion. Written 3 Dec 2026, after research notes 79
# and 81 and Om's word that the dead go back to dissolved forms.
# Laws L1, L4, L5 and L6 are included unchanged (imported from L6.py).
#
# Law L5, part (b), breaks built matter down at a rate kd that was given by hand. This law says
# where kd comes from. Built matter is broken down by the catalytic matter of the same piece
# (its built B), held back in proportion to the usable energy the piece holds against its store:
#   cat  = the share of B in the piece's built matter, in 1,024ths, at least CMIN
#   top  = the store of usable energy the piece can hold (L5: 4 for each unit of built matter)
#   lack = top less the usable energy held (0 when the store is full)
#   kd   = (((KD * cat) >> 10) * lack) / top          (full rate when there is no store at all)
# And usable energy held does not keep: one part in 4,096 of it becomes heat each step (at least
# 1 unit), so a piece that takes in nothing loses its protection.
# So a piece with no usable energy is digested at the full rate of what it is made of, a piece
# with a full store not at all, and a piece of pure wall slowly but in the end completely.
import sys
import L5, L6
from L6 import *

KD = 768        # the full rate for matter that is all catalytic, as a share of 2^20 a step (trial)
KL = 12         # a piece's usable energy loses one part in 2^KL a step as heat (trial)
KLN = 1         # ... times this (added 4 Dec for experiment E020; 1 changes no figure)
CMIN = 32       # the least catalytic share any built matter is taken to have, in 1,024ths (trial)


class World(L6.World):
    digest = True

    def rate(self, a):
        b = a['built']; tot = sum(b)
        if tot == 0: return 0
        cat = max((b[1] * 1024) // tot, CMIN)
        base = (KD * cat) >> 10
        top = L5.STORE * tot
        lack = top - min(a['E'], top)
        return (base * lack) // top

    def advance(self):
        en = self.energy() - self.light
        leaks = []
        if self.digest:
            for a in self.p:
                if 'built' not in a: continue
                a['kd'] = self.rate(a)              # from the energy held at the start of the step
                # holding the store costs: a share of it becomes heat each step, at least 1
                leak = max((a['E'] * KLN) >> KL, 1) if a['E'] > 0 else 0
                a['E'] -= leak
                cx = (a['x'] // CELL) % self.w
                cy = min(max(a['y'] // CELL, 0), self.h - 1)
                leaks.append((cy * self.w + cx, leak))
        super().advance()
        for c, v in leaks: self.c[HEAT][c] += v
        assert self.energy() - self.light == en, 'energy not accounted for'


def lone(built=(10 ** 11,) * 3, energy=0, income_light=0, opt=CAP, **kw):
    wd = World(24, 24)
    wd.L0 = [income_light, income_light]; wd.kw = [8, 4]
    wd.add_lit(12 * CELL, 12 * CELL, opt=opt, pf=512, pb=512, ax=0, ay=-Q, built=built, energy=energy, **kw)
    return wd


def living(light, water=BIG):
    wd = World(24, 24)
    L5.even(wd, {AO: water, BO: water, CO: water})
    wd.L0 = [light, light]; wd.kw = [8, 4]
    wd.add_lit(12 * CELL, 12 * CELL, opt=CAP, kt=2, pf=ONE, pb=ONE, ax=0, ay=-Q,
               red=(128,) * 3, syn=(128,) * 3, **L5.UNIT)
    return wd


CASES = {
    'dead': lone,                                             # no energy: digested at the full rate
    'dead_wall': lambda: lone(built=(3 * 10 ** 11, 0, 0)),    # no catalytic matter at all
    'dead_rich': lambda: lone(built=(10 ** 11, 2 * 10 ** 11, 0)),
    'dead_small': lambda: lone(built=(100, 100, 100)),
    'full': lambda: lone(energy=12 * 10 ** 11),               # a full store and nothing spent: no digestion
    'half': lambda: lone(energy=6 * 10 ** 11),
    'lit': lambda: living(4 * BIG), 'dim': lambda: living(BIG // 4), 'dark': lambda: living(0),
}


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(8):
        print('water', s, w.total(s), w.check(s))
    for a in w.p:
        print('pool', a['n'], *a['m'])
        print('built', a['n'], *a['built'], a['E'], a['kd'])
        print('lit', a['n'], a['U'], a['lf'], a['lb'])
    print('held', w.clamp_cell, w.clamp_pool, w.scaled)
    print('light', w.entered, w.left)


def report():
    for name in CASES:
        wd = CASES[name](); a = wd.p[0]
        for n in (1, 1000, 3000, 10000) if name.startswith(('dead', 'full', 'half')) else (200, 1000, 2000):
            wd.run(n - wd.step)
            print(f'{name:10} step {n:6}: built {a["built"]} energy {a["E"]:,} rate {a["kd"]}'
                  f' reduced in water {[wd.total(r) for r in (AR, BR, CR)]}', flush=True)


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    report()
