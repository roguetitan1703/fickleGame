# The lead's own working of law L10: division, and the end of a piece.
# Written 4 Dec 2026, after research note 84 (part A) was read.
# Laws L1 and L4 to L9 are included unchanged (imported from L9.py). Integers only.
#
# At the start of a step, before law L9 works the properties:
#  (a) a piece that holds no built matter is removed: its pools go to the cell of its centre,
#      its usable energy to that cell as heat, and its number becomes free;
#  (b) a piece whose drive to divide is on, and whose two daughters would each hold at least
#      TMIN of built matter, becomes two pieces. The front daughter takes the share sh (in
#      1,024ths) of every amount the parent holds: (X * sh) >> 10 of each element's built
#      matter, of each pool and of the usable energy; the back daughter takes the rest, to
#      the last unit. Each keeps the parent's axis, water, levels and drives. Their radii
#      follow from law L9. The front daughter lies ahead of the parent's centre along its
#      axis by the parent's radius less its own; the back daughter behind by the parent's
#      radius less its own: each inside the parent's outline, touching it. Law L2 moves them
#      apart; law L3 holds them together if their facing halves adhere.
#      The front daughter keeps the parent's number; the back daughter takes the lowest free
#      number. Pieces are taken in the order of their numbers.
# In a living unit the drive and the share come from its network. Here the drive is on when
# the piece's built matter reaches an amount given by hand.
import sys
import L5, L9
from L9 import *

TMIN = 1 << 28      # the least built matter a daughter may hold (its radius is then above the least)
NMAX = 1 << 16      # the most pieces a world of these cases may hold


class World(L9.World):
    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.free = []; self.refused = 0; self.divided = 0; self.removed = 0

    def cell_of(self, a):
        return min(max(a['y'] // CELL, 0), self.h - 1) * self.w + (a['x'] // CELL) % self.w

    def lifecycle(self):
        out = []
        for a in self.p:                                     # (a) the end of a piece
            if 'sw' in a and sum(a['built']) == 0:
                c = self.cell_of(a)
                for s, v in enumerate(a['m']): self.c[s][c] += v
                self.c[HEAT][c] += a['E']
                self.free.append(a['n']); self.removed += 1; self.geom = None
            else: out.append(a)
        self.p = out
        new = []
        for a in sorted(self.p, key=lambda q: q['n']):       # (b) division
            if 'sw' not in a or not a.get('divide_at') or sum(a['built']) < a['divide_at']: continue
            sh = a['share']
            fb = [(v * sh) >> 10 for v in a['built']]; bb = [v - f for v, f in zip(a['built'], fb)]
            if sum(fb) < TMIN or sum(bb) < TMIN or len(self.p) + len(new) >= NMAX:
                self.refused += 1; continue
            r = a['r']                                       # the parent's radius, from the step before
            b = dict(a)
            fm = [(v * sh) >> 10 for v in a['m']]; b['m'] = [v - f for v, f in zip(a['m'], fm)]; a['m'] = fm
            fe = (a['E'] * sh) >> 10; b['E'] = a['E'] - fe; a['E'] = fe
            a['built'] = fb; b['built'] = bb
            for d in (a, b): d['U'] = 0; d['lf'] = 0; d['lb'] = 0
            rf = L9.derive(fb, a['sw'], a['perm'], a['adh'], a['seal'])['r']
            rb = L9.derive(bb, a['sw'], a['perm'], a['adh'], a['seal'])['r']
            px, py = a['x'], a['y']
            a['x'] = (px + tdiv(a['ax'] * (r - rf), Q)) % self.wp; a['y'] = py + tdiv(a['ay'] * (r - rf), Q)
            b['x'] = (px - tdiv(a['ax'] * (r - rb), Q)) % self.wp; b['y'] = py - tdiv(a['ay'] * (r - rb), Q)
            self.free.sort()
            b['n'] = self.free.pop(0) if self.free else max(q['n'] for q in self.p + new) + 1
            new.append(b); self.divided += 1; self.geom = None
        self.p = sorted(self.p + new, key=lambda q: q['n'])

    def advance(self):
        el = [self.element(k) for k in range(3)]
        redox = self.oxidant() - self.reduced(); en = self.energy()
        self.lifecycle()
        assert [self.element(k) for k in range(3)] == el and self.oxidant() - self.reduced() == redox
        assert self.energy() == en, 'division or removal changed the energy'
        super().advance()


def parent(share=512, divide_at=1, pool=10 ** 9, energy=4 * 10 ** 11, built=(G, G, G), light=0, **kw):
    wd = World(24, 24); wd.heatlaw = False
    wd.L0 = [light, light]; wd.kw = [8, 4]
    a = wd.add_made(12 * CELL, 12 * CELL, built, energy=energy, **kw)
    a['m'] = [pool + k for k in range(8)]; a['m'][HEAT] = 0
    a['divide_at'] = divide_at; a['share'] = share
    return wd


def growing():
    wd = World(24, 24); wd.heatlaw = False
    L5.even(wd, {AO: BIG, BO: BIG, CO: BIG})
    wd.L0 = [4 * BIG, 4 * BIG]; wd.kw = [8, 4]
    a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G), red=(128,) * 3, syn=(128,) * 3)
    a['divide_at'] = 315 * 10 ** 9; a['share'] = 512
    return wd


CASES = {
    'halves': parent, 'quarter': lambda: parent(share=256), 'sideways': lambda: parent(ax=Q, ay=0),
    'tiny': lambda: parent(built=(10 ** 8, 10 ** 8, 10 ** 8), energy=0),     # refused: daughters too small
    'again': lambda: parent(divide_at=10 ** 10),                             # divides while above the amount
    'growing': growing,
    'empty': lambda: parent(built=(0, 0, 0), divide_at=0, energy=0),
}


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(8):
        print('water', s, w.total(s), w.check(s))
    for a in w.p:
        print('piece', a['n'], a['x'], a['y'], a['r'])
        print('pool', a['n'], *a['m'])
        print('built', a['n'], *a['built'], a['E'], a['kd'])
    print('life', w.divided, w.refused, w.removed, len(w.p))


def report():
    for name in ('halves', 'quarter', 'sideways', 'tiny', 'empty'):
        wd = CASES[name](); wd.run(1)
        print(f'{name}: pieces {len(wd.p)} divided {wd.divided} refused {wd.refused} removed {wd.removed}')
        for a in wd.p:
            print(f'   piece {a["n"]}: centre ({a["x"]:,}, {a["y"]:,}) radius {a["r"]:,} built {a["built"]}'
                  f' energy {a["E"]:,} pool of oxidised A {a["m"][0]:,}')
        if name == 'empty': print('   water, oxidised A in all:', wd.total(0))
    wd = CASES['again']()
    for n in (1, 2, 3, 4, 5, 6):
        wd.run(1); print(f'again step {n}: pieces {len(wd.p)}, least built {min(sum(a["built"]) for a in wd.p):,}')
    wd = CASES['growing']()
    for n in (500, 1000, 1500, 2000):
        wd.run(n - wd.step)
        print(f'growing step {n}: pieces {len(wd.p)} divided {wd.divided};'
              f' built {[sum(a["built"]) // 10 ** 6 for a in wd.p]} (millions) radius {[a["r"] for a in wd.p]}', flush=True)


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    report()
