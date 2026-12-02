# The lead's own working of law L6: light. Written 3 Dec 2026 after research note 80 was read. Laws L1, L4 and L5 are included unchanged (imported from L5.py).
# Integers only. Division rounds toward zero (every number divided here is 0 or more).
#
# Light is a whole-number amount of energy carried along lines of cells, in two wavebands.
#   direct light enters every cell of the top row and goes down a line whose slope is set by
#     the hour: -1, -1/2, 0, 1/2 or 1 cell sideways for each row down (within 45 degrees of
#     straight down; under real water direct light is within 48 degrees);
#   in every cell it crosses, a line loses a share to the water (heat) and a share to the
#     pieces whose disc covers the centre of that cell; of what the pieces intercept, part is
#     captured (usable energy at one half, the rest heat), part absorbed as heat, part scattered;
#   scattered light is sent once, an eighth along each of eight directions, and followed until
#     it is absorbed or leaves; what is intercepted a second time is not scattered again.
import sys
import L5
from L5 import CELL, ONE, BIG, R0, AO, AR, BO, BR, CO, CR, OX, HEAT
from L4 import Q

# path through one cell, in 1,024ths of a cell, by sideways cells per row down (in halves)
PL = {0: 1024, 1: 1145, 2: 1448}
# the eight directions of scattered light as (dx, dy), y downward
DIRS = [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, 1), (1, -1), (-1, -1)]
LIMIT = 1 << 46


class World(L5.World):
    def __init__(self, w, h, obstruct=True, exchange=True):
        super().__init__(w, h, obstruct=obstruct, exchange=exchange)
        self.L0 = [0, 0]              # energy entering each top cell each step, for each waveband
        self.kw = [32, 4]             # share the water takes in one cell, in 1,024ths (trial)
        self.hours = [(1024, 0)]      # for each hour: (amount in 1,024ths, slope in half cells)
        self.per = 1                  # steps in one hour
        self.scatter = True
        self.left = 0                 # energy that has left through the surface, in all
        self.entered = 0              # energy that has entered at the surface, in all

    def add_lit(self, x, y, opt=((0, 0, 0), (0, 0, 0)), **kw):
        # opt: for each waveband, the share of light crossing one cell of this piece that it
        # captures, absorbs as heat, and scatters, in 1,024ths (from what it is made of, by a
        # law not yet written)
        ax = kw.pop('ax', Q); ay = kw.pop('ay', 0)
        a = self.add_unit(x, y, **kw)
        a['ax'] = ax; a['ay'] = ay; self.geom = None
        a['opt'] = opt
        a['U'] = 0; a['lf'] = 0; a['lb'] = 0
        return a

    def cover(self):
        # for every cell, the pieces whose disc covers its centre, with the half it lies in
        w, h = self.w, self.h
        cov = [[] for _ in range(w * h)]
        for a in self.p:
            if 'opt' not in a: continue
            r = a['r']
            j0 = max(0, (a['y'] - r) // CELL); j1 = min(h - 1, (a['y'] + r) // CELL)
            i0 = (a['x'] - r) // CELL; i1 = (a['x'] + r) // CELL
            for j in range(j0, j1 + 1):
                dy = j * CELL + CELL // 2 - a['y']
                for i in range(i0, i1 + 1):
                    dx = i * CELL + CELL // 2 - a['x']
                    if dx * dx + dy * dy <= r * r:
                        front = (dx * a['ax'] + dy * a['ay']) >= 0
                        cov[j * w + (i % w)].append((a, front))
        return cov

    def shine(self):
        # returns the heat made in every cell; sets every piece's income, U, lf and lb
        w, h = self.w, self.h
        cov = self.cover()
        heat = [0] * (w * h)
        amount, k = self.hours[(self.step // self.per) % len(self.hours)]
        for a in self.p:
            if 'opt' in a: a['U'] = 0; a['lf'] = 0; a['lb'] = 0
        entered = 0; left = 0
        for s in range(2):
            kws = self.kw[s]
            tot = [0] * (w * h); ssc = [0] * (w * h)
            for c in range(w * h):
                for (a, _) in cov[c]:
                    oc, od, os_ = a['opt'][s]
                    tot[c] += oc + od + os_; ssc[c] += os_
            scat = [0] * (w * h)

            def cross(I, c, pl, first):
                assert 0 <= I < LIMIT
                aw = (((I * pl) >> 10) * kws) >> 10
                heat[c] += aw
                I -= aw
                t = tot[c]
                assert t < 65536, 'too much matter covers one cell'
                if t == 0 or I == 0: return I
                J = (I * pl) >> 10
                D = 1024 + ((t * pl) >> 10)
                loss = (J * t) // D
                sc = (loss * ssc[c]) // t if (first and self.scatter) else 0
                taken = 0
                for (a, front) in cov[c]:
                    u = (J * a['opt'][s][0]) // D
                    a['U'] += u; taken += u
                    if front: a['lf'] += u
                    else: a['lb'] += u
                scat[c] += sc
                assert loss - sc - taken >= 0
                heat[c] += loss - sc - taken
                return I - loss

            # direct light
            I0 = (self.L0[s] * amount) >> 10
            pl = PL[abs(k)]
            for x0 in range(w):
                I = I0; entered += I0
                for j in range(h):
                    c = j * w + (x0 + ((j * k) >> 1)) % w
                    I = cross(I, c, pl, True)
                heat[c] += I                      # what reaches the floor
            # scattered light: an eighth of each cell's along each direction
            emit = [v >> 3 for v in scat]
            for c in range(w * h): heat[c] += scat[c] - 8 * emit[c]
            if any(emit):
                for (dx, dy) in DIRS:
                    pl = 1448 if dx and dy else 1024
                    if dy == 0:
                        for j in range(h):
                            I = 0
                            xs = range(w) if dx > 0 else range(w - 1, -1, -1)
                            for lap in (0, 1):
                                for i in xs:
                                    c = j * w + i
                                    I = cross(I, c, pl, False)
                                    if lap == 0: I += emit[c]
                            heat[c] += I          # after two laps round the world
                    else:
                        js = range(h) if dy > 0 else range(h - 1, -1, -1)
                        for x0 in range(w):
                            I = 0
                            for n, j in enumerate(js):
                                c = j * w + (x0 + dx * n) % w
                                I = cross(I, c, pl, False) + emit[c]
                            if dy > 0: heat[c] += I   # the floor
                            else: left += I           # out through the surface
        for a in self.p:
            if 'opt' not in a: continue
            use = a['U'] >> 1
            a['income'] = use
            cx = (a['x'] // CELL) % w
            cy = min(max(a['y'] // CELL, 0), h - 1)
            heat[cy * w + cx] += a['U'] - use
        usable = sum(a['income'] for a in self.p if 'opt' in a)
        assert entered == sum(heat) + usable + left, 'light not accounted for'
        self.entered += entered; self.left += left
        return heat

    def advance(self):
        heat = self.shine()                       # from where the pieces are at the start
        super().advance()                         # L1, L4, L5; L5 takes each piece's income
        row = self.c[HEAT]
        for c, v in enumerate(heat):
            row[c] += v
            assert row[c] < LIMIT, 'heat above the limit in a cell'
        self.light += sum(heat)


# ---- the cases ----

CAP = ((48, 8, 0), (48, 8, 0))        # a piece that captures light: about a fifth through its middle
GRAIN = ((0, 16, 96), (0, 16, 96))    # a pale grain: scatters most of what it intercepts
DARK = ((0, 400, 0), (0, 400, 0))     # an opaque piece


def empty(k=0, w=8, h=64):
    wd = World(w, h)
    wd.L0 = [BIG, BIG]; wd.hours = [(1024, k)]
    return wd


def one(ax=0, ay=-Q, opt=CAP, k=0):
    # one capturing piece in the middle of lit water; its front half points up by default
    wd = World(16, 24)
    wd.L0 = [BIG, BIG]; wd.hours = [(1024, k)]
    wd.add_lit(8 * CELL, 8 * CELL, opt=opt, ax=ax, ay=ay)
    return wd


def stack(opt_top=CAP, dx=0):
    # one capturing piece under another piece
    wd = World(16, 32)
    wd.L0 = [BIG, BIG]
    wd.add_lit(8 * CELL + dx, 6 * CELL, opt=opt_top, ax=0, ay=-Q)
    wd.add_lit(8 * CELL, 14 * CELL, opt=CAP, ax=0, ay=-Q)
    return wd


def bed(grains=True, k=0):
    # a capturing piece above a floor of pale grains, its front half pointing down
    wd = World(16, 24)
    wd.L0 = [BIG, BIG]; wd.hours = [(1024, k)]
    wd.kw = [8, 4]
    wd.add_lit(8 * CELL, 12 * CELL, opt=CAP, ax=0, ay=Q)
    if grains:
        for i in range(4):
            wd.add_lit((2 + 4 * i) * CELL, 22 * CELL, opt=GRAIN)
    return wd


def bed_once():
    # the floor of pale grains with scattered light turned off: what would be scattered is heat
    wd = bed(); wd.scatter = False
    return wd


def beside(grain=True):
    # a capturing piece with its front half toward a pale grain on its right, both under a roof
    # of opaque pieces with a gap above the grain only
    wd = World(24, 24)
    wd.L0 = [BIG, BIG]; wd.kw = [8, 4]
    for i in (0, 1, 2, 5):
        wd.add_lit((2 + 4 * i) * CELL, 3 * CELL, opt=DARK)
    wd.add_lit(8 * CELL, 12 * CELL, opt=CAP, ax=Q, ay=0)
    if grain: wd.add_lit(14 * CELL, 12 * CELL, opt=GRAIN)
    return wd


# twelve points round a circle of radius 8 cells, as (x, y) in units of a cell over 65,536, and
# the same directions as unit vectors at the scale of the axis (written out: no sine is used)
C30 = 454049                         # 8 cells times the cosine of 30 degrees
H8 = 8 * CELL; H4 = 4 * CELL
RING = [(H8, 0), (C30, H4), (H4, C30), (0, H8), (-H4, C30), (-C30, H4),
        (-H8, 0), (-C30, -H4), (-H4, -C30), (0, -H8), (H4, -C30), (C30, -H4)]
QC = 929887697                       # the axis scale times the cosine of 30 degrees
QH = Q // 2
UNITV = [(Q, 0), (QC, QH), (QH, QC), (0, Q), (-QH, QC), (-QC, QH),
         (-Q, 0), (-QC, -QH), (-QH, -QC), (0, -Q), (QH, -QC), (QC, -QH)]


def twelve(shape, opt=CAP):
    # the same twelve capturing pieces as a hollow ring (fronts inward), a flat row (fronts up),
    # and a ring whose pieces point every way (the directions of the ring, in another order)
    wd = World(64, 48)
    wd.L0 = [BIG, BIG]; wd.kw = [8, 4]
    for i in range(12):
        if shape == 'flat':
            wd.add_lit((8 + 4 * i) * CELL, 20 * CELL, opt=opt, ax=0, ay=-Q)
        else:
            x, y = RING[i]
            ux, uy = UNITV[i] if shape == 'ring' else UNITV[(5 * i + 3) % 12]
            wd.add_lit(32 * CELL + x, 20 * CELL + y, opt=opt, ax=-ux, ay=-uy)
    return wd


def day():
    wd = one()
    wd.hours = [(0, 0)] * 3 + [(256, 2), (724, 1), (1024, 0), (1024, 0), (724, -1), (256, -2)] + [(0, 0)] * 3
    wd.per = 4
    return wd


def grow():
    # the piece of L5's case light_fed, fed by light and not by hand
    wd = World(24, 24)
    L5.even(wd, {AO: BIG, BO: BIG, CO: BIG})
    wd.L0 = [4 * BIG, 4 * BIG]; wd.kw = [8, 4]
    wd.add_lit(12 * CELL, 12 * CELL, opt=CAP, kt=2, pf=ONE, pb=ONE, ax=0, ay=-Q,
               red=(128, 128, 128), syn=(128, 128, 128), **L5.UNIT)
    return wd


CASES = {
    'empty': empty, 'empty_slant': lambda: empty(k=2), 'empty_half': lambda: empty(k=-1),
    'one': one, 'one_down': lambda: one(ay=Q), 'one_side': lambda: one(ax=Q, ay=0),
    'one_slant': lambda: one(k=2), 'one_dark': lambda: one(opt=DARK),
    'stack': stack, 'stack_dark': lambda: stack(opt_top=DARK), 'stack_aside': lambda: stack(dx=5 * CELL),
    'bed': bed, 'bed_bare': lambda: bed(grains=False), 'bed_once': bed_once,
    'beside': beside, 'beside_bare': lambda: beside(grain=False),
    'ring': lambda: twelve('ring'), 'flat': lambda: twelve('flat'), 'mixed': lambda: twelve('mixed'),
    'ring_dense': lambda: twelve('ring', opt=((300, 50, 50), (300, 50, 50))),
    'day': day, 'grow': grow,
}


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(8):
        print('water', s, w.total(s), w.check(s))
    for a in w.p:
        print('pool', a['n'], *a['m'])
        if 'built' in a: print('built', a['n'], *a['built'], a['E'])
        if 'opt' in a: print('lit', a['n'], a['U'], a['lf'], a['lb'])
    print('held', w.clamp_cell, w.clamp_pool, w.scaled)
    print('light', w.entered, w.left)


def report():
    for name in ('empty', 'empty_half', 'empty_slant'):
        wd = CASES[name](); heat = wd.shine()
        rows = [sum(heat[j * wd.w:(j + 1) * wd.w]) // wd.w for j in range(wd.h)]
        print(f'{name:12} heat made in one cell of rows 0, 1, 15, 31, 62, 63: '
              f'{rows[0]:,} {rows[1]:,} {rows[15]:,} {rows[31]:,} {rows[62]:,} {rows[63]:,}')
    for name in CASES:
        if name.startswith('empty') or name in ('day', 'grow'): continue
        wd = CASES[name](); heat = wd.shine()
        print(f'{name:12} entered {wd.entered:,} left {wd.left:,} heat {sum(heat):,}')
        if len(wd.p) == 12:
            us = [a['U'] for a in wd.p]; fs = [a['lf'] * 1000 // a['U'] for a in wd.p]
            print(f'             twelve pieces: captured in all {sum(us):,}; least {min(us):,}, most {max(us):,};'
                  f' front share per 1,000 by piece {fs}')
            continue
        for a in wd.p:
            if a['U']:
                print(f'             piece {a["n"]}: captured {a["U"]:,} front {a["lf"]:,} back {a["lb"]:,}'
                      f'  front share {a["lf"] * 1000 // a["U"]} per 1,000')
    wd = day()
    for n in range(48):
        wd.shine()
        if n % 4 == 0: print(f'day hour {n // 4:2}: captured {wd.p[0]["U"]:,} front {wd.p[0]["lf"]:,}')
        wd.step += 1
    wd = grow()
    for n in (100, 1000):
        wd.run(n - wd.step); a = wd.p[0]
        print(f'grow step {n}: built {a["built"]} energy {a["E"]:,} income {a["income"]:,} cut {wd.scaled}'
              f' oxidant in water {wd.total(OX):,} heat {wd.total(HEAT):,}')


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    report()
