# The lead's own working of law L11: the circulation of the water.
# Written 4 Dec 2026, after research note 84 (part B) was read.
# Laws L1 and L4 to L10 are included unchanged (imported from L10.py). Integers only.
#
# What decides the form (note 84, part B, and the lead's reading at its end):
#   below about a millimetre water does not swirl: a cell and its neighbourhood are carried
#     together, and the flow changes smoothly from place to place;
#   mixing moves everything at once: the water, what is dissolved in it and the bodies in it;
#   a separate random walk for bodies laid over a spreading for water piles bodies up;
#   ordered overturning exists (rolls under wind, with water going down in lines), strong in
#     the upper layer and stopped by the layer below.
#
# The law:
#   the world is given a flow that does not change: one whole number psi at every corner of
#     the grid of cells, zero along the surface and along the floor. The flow across the side
#     between two cells is the difference of psi at the two ends of that side, so what flows
#     into any cell equals what flows out of it, exactly, whatever psi is;
#   (a) every N steps (N = 2^nc), before anything else in the step, each side with flow F
#       carries (old[donor] * |F|) >> cq of each dissolved species from the cell the flow
#       leaves to the cell it enters. Pieces are not in the way of this, because (b) carries
#       them with it;
#   (b) every step, the water round a piece moves at the flow of the cell of the piece's
#       centre, and that enters law L2's movement as the speed of the uncovered share of the
#       piece's surroundings (the place law L2 left for it): for a piece alone, its move is
#       the water's move plus its own sinking.
#   Limits on psi, checked when the world is made: no side carries more than a 128th of a
#     cell in one step (so the water alone never moves a piece further than law L2 allows the
#     smallest piece); no cell gives up more than half of what it holds in one act.
#   Heat is not carried: law L8 spreads it 64 times faster than anything dissolved.
#
# The trial flow: rolls. The top cd rows are divided into rolls cw cells wide, an even number
# of them round the world, turning alternately one way and the other, so that neighbouring
# rolls share a line where water goes down and a line where it comes up. In a roll, at the
# corner i across and j down, psi = +-((i * (cw - i) * j * (cd - j) * (cd - j)) >> cs): the
# water moves fastest along the surface and is still along the bottom of the roll, so that
# nothing is sheared against the still water below. (The first form tried, j * (cd - j), had
# the water at full speed along the bottom of the roll, one cell from water that does not move.)
import sys
import L5, L10
from L10 import *
from L2 import M as M2

SPEED_LIMIT = 7        # no side carries more than 2^-7 of a cell in a step


def rolls(w, h, cw, cd, cs):
    # psi at each corner; row j of corners is the top of row j of cells; column w is column 0
    assert w % (2 * cw) == 0 and cd <= h
    psi = [0] * (w * (h + 1))
    for j in range(1, cd):
        for i in range(w):
            k, il = divmod(i, cw)
            v = (il * (cw - il) * j * (cd - j) * (cd - j)) >> cs
            psi[j * w + i] = -v if k & 1 else v
    return psi


class World(L10.World):
    def __init__(self, *a, **kw):
        super().__init__(*a, **kw)
        self.psi = None; self.cq = 0; self.nc = 0

    def set_flow(self, psi, cq, nc):
        w, h = self.w, self.h
        assert all(psi[i] == 0 and psi[h * w + i] == 0 for i in range(w)), 'flow through the surface or floor'
        self.psi, self.cq, self.nc = psi, cq, nc
        # U[a]: flow across the left side of cell a, positive to the right
        # V[a]: flow across the top side of cell a, positive downward (row h: the floor, zero)
        self.U = [psi[(j + 1) * w + i] - psi[j * w + i] for j in range(h) for i in range(w)]
        self.V = [psi[j * w + i] - psi[j * w + (i + 1) % w] for j in range(h + 1) for i in range(w)]
        top = 1 << (cq + nc - SPEED_LIMIT)
        assert max(abs(f) for f in self.U + self.V) <= top, 'the flow is faster than a 128th of a cell a step'
        for j in range(h):
            for i in range(w):
                a = j * w + i
                out = max(-self.U[a], 0) + max(self.U[j * w + (i + 1) % w], 0) \
                    + max(-self.V[a], 0) + max(self.V[a + w], 0)
                assert out <= 1 << (cq - 1), 'a cell would give up more than half'

    def set_rolls(self, cw, cd, cs, cq, nc):
        self.set_flow(rolls(self.w, self.h, cw, cd, cs), cq, nc)

    def circulate(self):                                    # part (a)
        w, h, cq = self.w, self.h, self.cq
        for s in range(len(self.c)):
            old = self.c[s]; new = old[:]
            for j in range(h):
                for i in range(w):
                    a = j * w + i
                    f = self.U[a]
                    if f:
                        b = j * w + (i - 1) % w
                        if f > 0: m = (old[b] * f) >> cq; new[b] -= m; new[a] += m
                        else: m = (old[a] * -f) >> cq; new[a] -= m; new[b] += m
                    f = self.V[a]
                    if f:
                        b = a - w
                        if f > 0: m = (old[b] * f) >> cq; new[b] -= m; new[a] += m
                        else: m = (old[a] * -f) >> cq; new[a] -= m; new[b] += m
            assert min(new) >= 0 and sum(new) == sum(old), 'the circulation lost or made matter'
            self.c[s] = new

    def water_move(self, x, y):                             # part (b): the water's move in one step
        i = (x // CELL) % self.w
        j = min(max(y // CELL, 0), self.h - 1)
        a = j * self.w + i
        den = 1 << (self.cq + self.nc)
        return (tdiv((self.U[a] + self.U[j * self.w + (i + 1) % self.w]) << 15, den),
                tdiv((self.V[a] + self.V[a + self.w]) << 15, den))

    def advance(self):
        if self.psi is not None and self.step % (1 << self.nc) == 0: self.circulate()
        super().advance()

    def centre(self, s=0):
        # the centre of what is dissolved of species s, in 1,024ths of a cell from the first
        # column and the top row (not the short way round: for worlds where it stays in one roll)
        t = sum(self.c[s])
        sx = sum(v * (2 * (k % self.w) + 1) for k, v in enumerate(self.c[s]))
        sy = sum(v * (2 * (k // self.w) + 1) for k, v in enumerate(self.c[s]))
        return (sx * 512) // t, (sy * 512) // t


def alone(wd, x, y, r, wgt, steps, s=ONE, every=0):
    # Law L2 for one piece with no neighbour, with the water's move added as the law says:
    # X = F * M + r * 1024 * (the water's move) + remainder. The surface and the floor push as
    # in law L2. Returns the last position, moves cut short, and positions every so many steps.
    qx = qy = 0; cut = 0; seen = []
    yf = wd.h * CELL; den = ONE * r; cap = r // 8; K = (256 * r) // M2
    for n in range(steps):
        ux, uy = wd.water_move(x, y)
        fy = wgt
        o = y + r - yf
        if o > 0: fy -= (s * K * o) // ONE
        o = r - y
        if o > 0: fy += (s * K * o) // ONE
        X = r * ONE * ux + qx
        Y = fy * M2 + r * ONE * uy + qy
        dx = tdiv(X, den); dy = tdiv(Y, den)
        qx = X - dx * den; qy = Y - dy * den
        if abs(dx) > cap: dx = cap if dx > 0 else -cap; qx = 0; cut += 1
        if abs(dy) > cap: dy = cap if dy > 0 else -cap; qy = 0; cut += 1
        x = (x + dx) % wd.wp; y += dy
        if every and (n + 1) % every == 0: seen.append((x, y))
    return x, y, cut, seen


# ---- the cases ----

SMALL = dict(cw=16, cd=16, cs=4, cq=13, nc=4)      # two rolls in a world of 32 by 16 cells
FULL = dict(cw=250, cd=256, cs=16, cq=17, nc=4)    # the trial flow of a full world


def small(spread=True, **kw):
    wd = World(32, 16); wd.heatlaw = False
    wd.set_rolls(**{**SMALL, **kw})
    if not spread: wd.rates = [(0, 8)] * len(wd.rates)
    return wd


def uniform():
    # the same amount of every species in every cell: the flow must leave it as it is
    wd = small()
    L5.even(wd, {AO: BIG, BO: BIG, CO: BIG, OX: BIG})
    return wd


def blob(spread=True, **kw):
    # dissolved matter in one cell near the top of the first roll, and nothing else
    wd = small(spread, **kw)
    wd.c[AO][2 * 32 + 8] = 64 * BIG
    return wd


def sunk(flow=True):
    # dissolved matter in the lowest two rows only: how much of it reaches the top quarter
    wd = World(32, 16); wd.heatlaw = False
    if flow: wd.set_rolls(**SMALL)
    for j in (14, 15):
        for i in range(32): wd.c[AO][j * 32 + i] = BIG
    return wd


def full():
    # the flow alone, for the movement of single pieces; no water is worked
    # two rolls of the eight, with 64 rows of still water under them; heat is not used
    wd = World(500, 320, hs=2); wd.heatlaw = False
    wd.set_rolls(**FULL)
    return wd


CASES = {
    'uniform': uniform, 'blob': blob, 'blob_still': lambda: blob(False),
    'blob_each': lambda: blob(cq=17, nc=0),          # the same flow, carried every step
    'sunk': sunk, 'sunk_still': lambda: sunk(False),
}


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(8):
        print('water', s, w.total(s), w.check(s))


def dump_alone(name, x, y, r, wgt, steps):
    wd = full() if name == 'full' else small()
    print(*alone(wd, x, y, r, wgt, steps)[:3])


def report(part):
    if part == 'flow':
        for name, wd in (('small', small()), ('full', full())):
            print(f'{name}: greatest flow across a side {max(abs(f) for f in wd.U + wd.V):,} of {1 << wd.cq:,}'
                  f' each {1 << wd.nc} steps; greatest move of the water in a step'
                  f' {max(max(abs(v) for v in wd.water_move(i * CELL, j * CELL)) for j in range(wd.h) for i in range(wd.w)):,} units')
        wd = full()
        for (i, j) in ((125, 0), (125, 42), (125, 85), (125, 170), (125, 255), (125, 256), (0, 85), (60, 128),
                       (249, 85), (250, 85), (0, 200)):
            print(f'full: the water in cell ({i}, {j}) moves {wd.water_move(i * CELL, j * CELL)} units a step')
        for name, wd in (('small', small()), ('full', full())):
            m = 0
            for j in range(wd.h):
                for i in range(wd.w):
                    a = wd.water_move(i * CELL, j * CELL)
                    for b in (wd.water_move(((i + 1) % wd.w) * CELL, j * CELL),
                              wd.water_move(i * CELL, min(j + 1, wd.h - 1) * CELL)):
                        m = max(m, abs(a[0] - b[0]), abs(a[1] - b[1]))
            print(f'{name}: the greatest difference between the moves of the water in two neighbouring cells: {m} units a step')
    if part == 'water':
        wd = uniform()
        for n in (16, 1000, 4000):
            wd.run(n - wd.step)
            print(f'uniform step {n}: least cell {min(wd.c[AO]):,} most {max(wd.c[AO]):,} total {wd.total(AO):,}', flush=True)
        for name in ('blob_still', 'blob', 'blob_each'):
            wd = CASES[name]()
            for n in (16, 160, 800, 1600, 3200):
                wd.run(n - wd.step)
                print(f'{name} step {n}: centre {wd.centre(AO)} (1,024ths of a cell) most in a cell {max(wd.c[AO]):,}'
                      f' cells holding any {sum(1 for v in wd.c[AO] if v)}', flush=True)
        x0, y0 = 8 * CELL + CELL // 2, 2 * CELL + CELL // 2
        _, _, _, seen = alone(small(), x0, y0, R0, 0, 3200, every=160)
        print('a piece of no weight from the same place, every 160 steps, in 1,024ths of a cell:',
              [(x >> 6, y >> 6) for (x, y) in seen])
        for name in ('sunk_still', 'sunk'):
            wd = CASES[name]()
            for n in (200, 1000, 4000):
                wd.run(n - wd.step)
                print(f'{name} step {n}: in the top four rows {wd.rows(0, 3, AO):,} of {wd.total(AO):,}', flush=True)
    if part == 'pieces':
        wd = full()
        W0 = 1048576
        x0, y0 = 60 * CELL, 128 * CELL
        for (name, r, wgt) in (('no weight', R0, 0), ('typical', R0, W0)):
            x, y, cut, seen = alone(wd, x0, y0, r, wgt, 400000, every=1000)
            back = [n for n, (px, py) in enumerate(seen, 1) if n > 20 and abs(px - x0) < 2 * CELL and abs(py - y0) < 2 * CELL]
            print(f'{name}: from cell (60, 128), least depth {min(py for _, py in seen) // CELL} greatest'
                  f' {max(py for _, py in seen) // CELL}; first back within two cells of its start after'
                  f' {back[0] * 1000 if back else None} steps; moves cut short {cut}', flush=True)
    if part == 'held':
        # which pieces a roll keeps: single pieces started on a lattice, run until they pass
        # below the roll or for 600,000 steps (five times round)
        wd = full()
        W0 = 1048576
        for (name, r, wgt) in (('typical, sinks 32', R0, W0), ('sinks 64', 2 * R0, 4 * W0),
                               ('sinks 128', R0, 4 * W0), ('sinks 256', R0, 8 * W0), ('sinks 512', R0, 16 * W0)):
            kept = 0; n = 0; row = []
            for j in (16, 48, 80, 112, 144, 176, 208, 240):
                line = ''
                for i in (15, 46, 77, 108, 139, 170, 201, 232):
                    x, y = i * CELL, j * CELL
                    lost = False
                    for _ in range(60):
                        x, y, _, _ = alone(wd, x, y, r, wgt, 10000)
                        if y >= 256 * CELL: lost = True; break
                    n += 1; kept += not lost; line += '.' if lost else 'K'
                row.append(line)
            print(f'{name}: kept {kept} of {n}', row, flush=True)
    if part == 'deep':
        # Dissolved matter in the lowest 16 rows of a full roll's depth, with no flow: law L1
        # alone. The rows are even across, so one column gives the figures of the whole world.
        col = [0] * 256
        for j in range(240, 256): col[j] = BIG
        for n in range(1, 60001):
            new = col[:]
            for j in range(255):
                f = tdiv(col[j] - col[j + 1], 8)
                new[j] -= f; new[j + 1] += f
            col = new
            if n in (20000, 60000):
                print(f'deep, no flow, step {n}: the top 64 rows hold {sum(col[:64]):,} of {sum(col):,} for each column', flush=True)
    if part == 'float':
        wd = full()
        W0 = 1048576
        for i in (15, 77, 139, 201):
            x, y, cut, _ = alone(wd, i * CELL, 128 * CELL, R0, -W0, 300000)
            print(f'a piece that rises 32, from cell ({i}, 128): after 300,000 steps at cell'
                  f' ({x // CELL}, {y // CELL}), {y:,} units below the surface', flush=True)


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    if len(sys.argv) == 8 and sys.argv[1] == 'alone':
        dump_alone(sys.argv[2], *[int(v) for v in sys.argv[3:]]); sys.exit(0)
    report(sys.argv[1] if len(sys.argv) > 1 else 'flow')
