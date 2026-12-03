# The lead's own working of law L9: from what a piece is made of to its properties.
# Written 4 Dec 2026, after research note 83 was read (and notes 76, 78, 80 before it).
# Laws L1 and L4 to L8 are included unchanged (imported from L8.py). Integers only.
#
# Until this law every property of a piece was a number given by hand. Here each follows from
# the piece's built matter (A, B, C), from how much water it holds, and from the levels a
# unit sets (its permeability and adhesion on each half, and how far it seals).
#
#   T      = A + B + C;  a, b, c = each element's share of T, in 1,024ths
#   sw     = the water the piece holds against its normal amount, in 1,024ths (1,024 normal;
#            set by the law of change of volume, not yet written; given here)
#   pk     = (1,024 * 1,024) / sw: how tightly its matter is packed (1,024 normal)
#
#   volume, in 1,024ths of a cell:  Vk = (T * sw) / (VOL * 1,024)
#   radius:                         r = floor(sqrt((Vk << 28) / 201)), from 4,096 to 1,048,576
#   weight in water:                w = (WA * A + WB * B - WC * C) >> WS     (water weighs nothing)
#   stiffness:                      s = SMIN + ((a * pk) >> 10) * 3, at most 1,024
#   what its surface can do:        smax = (4 * b * pk) >> 10, at most 1,024
#   adhesion of a half:             the level set for it, at most smax
#   permeability of a half:         the level set for it, at most smax, at least PMIN
#   passage it leaves:              pt = (PT0 * (1,024 - seal)) >> 10, seal = its level, at most smax
#   capacity for chemistry:         kt = KT (so capacity is in proportion to built B, law L5)
#   light, for one cell crossed:    captured, first waveband   (b * pk * KC) >> 20
#                                   captured, second waveband  (c * pk * KC) >> 20
#                                   absorbed as heat, each     (pk * KH) >> 10
#                                   scattered, each            (a * pk * KS) >> 20
import sys
import L5, L6, L7, L8
from L8 import *
from math import isqrt

VOL = 23_320_000    # built matter in 1,024th of a cell at normal packing (trial: the typical piece
                    # of 3 * 10^11 has radius 2 cells)
WA, WB, WC, WS = 12, 7, 2, 21   # weight in water of A and B, lift of C, and the scale (trial).
                    # In the ratio of wall or mineral (+0.6), protein (+0.35) and lipid (-0.1) g/mL.
SMIN = 64           # the stiffness of matter with no A (trial)
PMIN = 64           # the least permeability any surface has (trial)
PT0 = 410           # the passage an unsealed piece leaves: 0.4, the middle of what is measured
KT = 2              # capacity for one unit of built B, in 1,024ths (trial; law L5's cases use 2)
KC, KH, KS = 144, 8, 96         # light (trial; they give law L6's test pieces)
RMIN, RMAX = 4096, 1 << 20      # law L2's limits


def derive(built, sw=ONE, perm=(ONE, ONE), adh=(ONE, ONE), seal=0):
    A, B, C = built; T = A + B + C
    if T == 0:
        return dict(r=RMIN, w=0, s=SMIN, pt=PT0, pf=PMIN, pb=PMIN, af=0, ab=0, kt=KT,
                    opt=((0, 0, 0), (0, 0, 0)), smax=0)
    a = (A * ONE) // T; b = (B * ONE) // T; c = (C * ONE) // T
    pk = (ONE * ONE) // sw
    vk = (T * sw) // (VOL * ONE)
    r = min(max(isqrt((vk << 28) // 201), RMIN), RMAX)
    w = (WA * A + WB * B - WC * C) >> WS            # >> rounds down, also below zero
    s = min(ONE, SMIN + ((a * pk) >> 10) * 3)
    smax = min(ONE, (4 * b * pk) >> 10)
    heat = (pk * KH) >> 10; sc = (a * pk * KS) >> 20
    return dict(r=r, w=w, s=s, smax=smax,
                pt=(PT0 * (ONE - min(seal, smax))) >> 10,
                pf=max(PMIN, min(perm[0], smax)), pb=max(PMIN, min(perm[1], smax)),
                af=min(adh[0], smax), ab=min(adh[1], smax), kt=KT,
                opt=(((b * pk * KC) >> 20, heat, sc), ((c * pk * KC) >> 20, heat, sc)))


class World(L8.World):
    derived = True

    def add_made(self, x, y, built, sw=ONE, perm=(ONE, ONE), adh=(ONE, ONE), seal=0, **kw):
        d = derive(built, sw, perm, adh, seal)
        ax = kw.pop('ax', 0); ay = kw.pop('ay', -Q)
        a = self.add_lit(x, y, opt=d['opt'], r=d['r'], pt=d['pt'], pf=d['pf'], pb=d['pb'], kt=d['kt'],
                         ax=ax, ay=ay, built=built, **kw)
        a.update(sw=sw, perm=perm, adh=adh, seal=seal, w=d['w'], s=d['s'], af=d['af'], ab=d['ab'])
        return a

    def advance(self):
        if self.derived:
            for a in self.p:                        # from what each piece holds at the start of the step
                if 'sw' not in a: continue
                d = derive(a['built'], a['sw'], a['perm'], a['adh'], a['seal'])
                if d['r'] != a['r'] or d['pt'] != a['pt']: self.geom = None
                for k in ('r', 'w', 's', 'pt', 'pf', 'pb', 'af', 'ab', 'kt', 'opt'): a[k] = d[k]
        super().advance()


# ---- the cases ----

G = 10 ** 11


def made(built, light=4 * BIG, water=BIG, drives=True, **kw):
    wd = World(24, 24)
    wd.heatlaw = False                               # heat as in laws L5 to L7; law L8 is not on
    if water: L5.even(wd, {AO: water, BO: water, CO: water})
    wd.L0 = [light, light]; wd.kw = [8, 4]
    d = dict(red=(128,) * 3, syn=(128,) * 3) if drives else {}
    wd.add_made(12 * CELL, 12 * CELL, built, **d, **kw)
    return wd


CASES = {
    'thirds': lambda: made((G, G, G)),                       # the unit of laws L5 to L7, now derived
    'worker': lambda: made((G // 2, 2 * G, G // 2)),         # mostly machinery
    'walled': lambda: made((2 * G, G // 2, G // 2)),         # mostly wall
    'storer': lambda: made((G // 2, G // 2, 2 * G)),         # mostly stores
    'swollen': lambda: made((G, G, G), sw=2 * ONE),          # twice the water
    'shut': lambda: made((G, G, G), perm=(0, 0)),            # a unit that closes its surface
    'husk': lambda: made((3 * G, 0, 0), light=0, water=0, drives=False),    # dead wall
    'speck': lambda: made((40, 30, 30), light=0, water=0, drives=False),    # almost nothing
}


def show(name, d):
    print(f'{name:9} radius {d["r"]:>9,} weight {d["w"]:>10,} stiffness {d["s"]:>5} surface {d["smax"]:>5}'
          f' passage {d["pt"]:>4} permeability {d["pf"]:>5} adhesion {d["af"]:>5} light {d["opt"]}')


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(8):
        print('water', s, w.total(s), w.check(s))
    for a in w.p:
        print('pool', a['n'], *a['m'])
        print('built', a['n'], *a['built'], a['E'], a['kd'])
        print('lit', a['n'], a['U'], a['lf'], a['lb'])
        print('made', a['n'], a['r'], a['w'], a['s'], a['pt'], a['pf'], a['pb'], a['af'], a['ab'], a['kt'],
              *a['opt'][0], *a['opt'][1])
    print('held', w.clamp_cell, w.clamp_pool, w.scaled)
    print('light', w.entered, w.left)


def report(part):
    if part == 'table':
        for name, b, kw in [('thirds', (G, G, G), {}), ('worker', (G // 2, 2 * G, G // 2), {}),
                            ('walled', (2 * G, G // 2, G // 2), {}), ('storer', (G // 2, G // 2, 2 * G), {}),
                            ('all C', (0, 0, 3 * G), {}), ('floater', (G // 10, G // 2, 3 * G), {}),
                            ('swollen', (G, G, G), dict(sw=2 * ONE)), ('pressed', (G, G, G), dict(sw=ONE // 2)),
                            ('sealed', (G, G, G), dict(seal=ONE)), ('shut', (G, G, G), dict(perm=(0, 0))),
                            ('double', (2 * G, 2 * G, 2 * G), {}), ('half', (G // 2, G // 2, G // 2), {}),
                            ('husk', (3 * G, 0, 0), {}), ('speck', (40, 30, 30), {}), ('nothing', (0, 0, 0), {})]:
            show(name, derive(b, **kw))
    if part == 'grow':
        for name in ('thirds', 'worker', 'walled', 'storer', 'swollen', 'shut'):
            wd = CASES[name](); a = wd.p[0]
            for n in (1, 1000, 2000):
                wd.run(n - wd.step)
                print(f'{name:8} step {n:5}: built {[v // 10 ** 6 for v in a["built"]]} (millions) energy'
                      f' {a["E"] // 10 ** 6:,} rate {a["kd"]} radius {a["r"]:,} weight {a["w"]:,}'
                      f' captured {a["U"] // 10 ** 6:,}', flush=True)


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    report(sys.argv[1] if len(sys.argv) > 1 else 'table')
