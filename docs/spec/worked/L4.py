# The lead's own working of law L4: pieces of matter and the water.
#   (a) a piece is in the way of what spreads, by the passage it leaves (pt), which is not
#       the permeability of its surface;
#   (b) a piece exchanges dissolved matter with the water at eight places round its surface.
# Pieces do not move here: the law reads only where they are. Law L1 is included unchanged.
# Integers only. Division rounds toward zero.
import sys

CELL = 65536
ONE = 1024
Q = 1 << 30                    # scale of the axis, a unit vector
B = 1 << 15                    # scale of a place's direction
OUT = 49152                    # a place lies this far outside the surface: three quarters of a cell
C8, S8 = 30274, 12540          # cosine and sine of 22.5 degrees at scale 2^15
# the eight places, as (part along the axis, part across it); the first of each pair is positive
# for the four places of the front half
PLACES = [(C8, S8), (S8, C8), (-S8, C8), (-C8, S8), (-C8, -S8), (-S8, -C8), (S8, -C8), (C8, -S8)]
MASK = (1 << 64) - 1
R0 = 131072                    # the typical piece: two cells
BIG = 1_000_000_000
EIGHTH = (1, 8)


def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a >= 0) == (b > 0) else -q


def mix(z):
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
    return z ^ (z >> 31)


def rnd(seed, a, b, c):
    return mix(mix(mix(mix(seed) ^ a) ^ b) ^ c)


class World:
    def __init__(self, w, h, rates, obstruct=True, exchange=True, ease=None):
        self.w, self.h = w, h
        self.wp = w * CELL
        self.rates = rates                       # for each species (num, den)
        self.ease = ease or [ONE] * len(rates)   # for each species, how easily it passes a surface
        self.c = [[0] * (w * h) for _ in rates]  # the water: amount of each species in each cell
        self.p = []
        self.obstruct, self.exchange = obstruct, exchange
        self.clamp_cell = 0                      # times a place was held to the cell's limit
        self.clamp_pool = 0                      # times a place was held to the pool's limit
        self.step = 0
        self.geom = None
        self.drift = 0

    def add(self, x, y, r, pt=ONE, pf=0, pb=0, ax=Q, ay=0):
        self.p.append(dict(n=len(self.p), x=x, y=y, r=r, pt=pt, pf=pf, pb=pb, ax=ax, ay=ay,
                           m=[0] * len(self.rates)))
        self.geom = None

    def short(self, dx):
        if dx > self.wp // 2: dx -= self.wp
        elif dx < -(self.wp // 2): dx += self.wp
        return dx

    # (a) the factor of every path between two neighbouring cells, 0 to 1,024.
    # gx[a] is the path from the centre of cell a to the centre of the cell on its right;
    # gy[a] the path to the cell below. A path that touches a piece anywhere takes the passage
    # that piece leaves; the least over all pieces it touches.
    def factors(self):
        w, h = self.w, self.h
        gx = [ONE] * (w * h); gy = [ONE] * (w * h)
        if not self.obstruct: return gx, gy
        for a in self.p:
            g = a['pt']
            r = a['r']; rr = r * r
            i0 = (a['x'] - r) // CELL - 1; i1 = (a['x'] + r) // CELL + 1
            j0 = max(0, (a['y'] - r) // CELL - 1); j1 = min(h - 1, (a['y'] + r) // CELL + 1)
            for j in range(j0, j1 + 1):
                yc = j * CELL + CELL // 2
                for ii in range(i0, i1 + 1):
                    i = ii % w
                    x0 = i * CELL + CELL // 2
                    dx = self.short(a['x'] - x0); dy = a['y'] - yc
                    ex = dx - min(max(dx, 0), CELL)           # nearest point of the path to the right
                    if ex * ex + dy * dy <= rr and g < gx[j * w + i]: gx[j * w + i] = g
                    if j < h - 1:
                        ey = dy - min(max(dy, 0), CELL)       # nearest point of the path downward
                        if dx * dx + ey * ey <= rr and g < gy[j * w + i]: gy[j * w + i] = g
        return gx, gy

    # (b) the cell of each of a piece's eight places, and for each cell the shift that limits
    # what its places may take from it in one step
    def places(self):
        w, h = self.w, self.h
        cellof = []
        count = [0] * (w * h)
        for a in self.p:
            row = []
            for (ca, sp) in PLACES:
                dx = tdiv(ca * a['ax'] - sp * a['ay'], Q)
                dy = tdiv(ca * a['ay'] + sp * a['ax'], Q)
                px = a['x'] + tdiv(dx * (a['r'] + OUT), B)
                py = a['y'] + tdiv(dy * (a['r'] + OUT), B)
                j = py // CELL
                if j < 0 or j >= h:
                    row.append(-1); continue
                i = (px // CELL) % w
                row.append(j * w + i); count[j * w + i] += 1
            cellof.append(row)
        sh = [2 + (n - 1).bit_length() if n > 0 else 2 for n in count]
        return cellof, sh, count

    def advance(self):
        if self.geom is None: self.geom = (self.factors(), self.places())
        (gx, gy), (cellof, sh, _) = self.geom
        w, h = self.w, self.h
        for s, (num, den) in enumerate(self.rates):
            old = self.c[s]; new = old[:]
            before = sum(old) + sum(a['m'][s] for a in self.p)
            for j in range(h):
                base = j * w
                for i in range(w):
                    a = base + i
                    b = base + (i + 1) % w
                    f = tdiv(tdiv(num * (old[a] - old[b]), den) * gx[a], ONE)
                    new[a] -= f; new[b] += f
                    if j < h - 1:
                        b = a + w
                        f = tdiv(tdiv(num * (old[a] - old[b]), den) * gy[a], ONE)
                        new[a] -= f; new[b] += f
            if self.exchange:
                for a, row in zip(self.p, cellof):
                    r = a['r']; m = a['m'][s]
                    vk = (r * r * 201) >> 28              # the piece's volume, in 1,024ths of a cell
                    u = (m * ONE) // vk                   # its pool, as an amount for one cell
                    gain = 0
                    for k, cell in enumerate(row):
                        if cell < 0: continue
                        p = a['pf'] if PLACES[k][0] > 0 else a['pb']
                        k16 = (((p * r * 201) >> 24) * self.ease[s]) >> 10
                        f = tdiv(k16 * (old[cell] - u), 65536)   # positive: into the piece
                        if f > 0:
                            lim = old[cell] >> sh[cell]
                            if f > lim: f = lim; self.clamp_cell += 1
                        elif f < 0:
                            lim = m >> 4
                            if -f > lim: f = -lim; self.clamp_pool += 1
                        new[cell] -= f; gain += f
                    a['m'][s] = m + gain
            assert min(new) >= 0 and all(a['m'][s] >= 0 for a in self.p), 'negative amount'
            assert sum(new) + sum(a['m'][s] for a in self.p) == before, 'not conserved'
            self.c[s] = new
        self.step += 1
        if self.drift:
            # pieces moved by hand, as law L2 would move a single piece of that weight
            for a in self.p: a['y'] += self.drift
            self.geom = None

    def run(self, n):
        for _ in range(n): self.advance()

    def total(self, s=0):
        return sum(self.c[s])

    def rows(self, j0, j1, s=0):
        return sum(self.c[s][j * self.w + i] for j in range(j0, j1 + 1) for i in range(self.w))

    def within(self, cx, cy, d, s=0, outside=False):
        t = 0
        for j in range(self.h):
            for i in range(self.w):
                ex = i * CELL + CELL // 2 - cx; ey = j * CELL + CELL // 2 - cy
                if (ex * ex + ey * ey <= d * d) != outside: t += self.c[s][j * self.w + i]
        return t

    def check(self, s=0):
        return sum(v * (k + 1) for k, v in enumerate(self.c[s])) & MASK

    def conc(self, a, s=0):
        # a piece's pool as an amount for one cell
        return (a['m'][s] * ONE) // ((a['r'] * a['r'] * 201) >> 28)


# ---- the cases ----

def wall(pt, obstruct=True):
    # a row of eight touching pieces right across the world; dissolved matter above it only
    w = World(32, 24, [EIGHTH], obstruct=obstruct, exchange=False)
    for k in range(8): w.add(2 * CELL + k * 4 * CELL, 12 * CELL, R0, pt)
    for j in range(8):
        for i in range(32): w.c[0][j * 32 + i] = BIG
    return w


DIRS12 = [(1000, 0), (866, 500), (500, 866), (0, 1000), (-500, 866), (-866, 500),
          (-1000, 0), (-866, -500), (-500, -866), (0, -1000), (500, -866), (866, -500)]
RING = 500000                   # radius of the ring of twelve: neighbours overlap by 3,322
RC = (32 * CELL, 16 * CELL)     # its centre
INSIDE = 5 * CELL
OUTSIDE = RING + R0 + CELL


def ring(pt, skip=None, flat=False):
    # twelve pieces as a closed ring round a patch of dissolved matter, or laid flat under it
    w = World(64, 40, [EIGHTH], exchange=False)
    for k, (a, b) in enumerate(DIRS12):
        if k == skip: continue
        if flat: w.add(10 * CELL + k * 4 * CELL, RC[1] + 6 * CELL, R0, pt)
        else: w.add(RC[0] + RING * a // 1000, RC[1] + RING * b // 1000, R0, pt)
    for j in range(40):
        for i in range(64):
            ex = i * CELL + CELL // 2 - RC[0]; ey = j * CELL + CELL // 2 - RC[1]
            if ex * ex + ey * ey <= (4 * CELL) ** 2: w.c[0][j * 64 + i] = BIG
    return w


def ring_polar():
    # the same ring, each piece's axis pointing at the centre: front half open, back half closed
    w = ring(0)
    w.exchange = True
    for a, (dx, dy) in zip(w.p, DIRS12):
        a['ax'], a['ay'] = -dx * Q // 1000, -dy * Q // 1000
        a['pf'] = ONE
    w.geom = None
    return w


def fill(pt, pf, pb, r=R0, rates=(EIGHTH,), water=BIG, pool=0, ease=None):
    # one piece in even water
    w = World(32, 32, list(rates), ease=ease)
    w.add(16 * CELL, 16 * CELL, r, pt, pf, pb)
    for s in range(len(rates)):
        w.c[s] = [water] * (32 * 32)
        w.p[0]['m'][s] = pool
    return w


def sink(pt, pf, pb):
    # one piece sinking 1,024 units a step (weight 2^25 by law L2) through water rich above row 16
    w = World(32, 64, [EIGHTH])
    w.add(16 * CELL + 1000, 8 * CELL + 500, R0, pt, pf, pb, ax=0, ay=Q)
    for j in range(16):
        for i in range(32): w.c[0][j * 32 + i] = BIG
    w.drift = 1024
    return w


HEX19 = [(q, r) for r in range(-2, 3) for q in range(-2, 3) if abs(q + r) <= 2]


def clump(pt, p, obstruct=True):
    # nineteen touching pieces with empty pools in even water
    w = World(48, 48, [EIGHTH], obstruct=obstruct)
    for (q, r) in HEX19:
        w.add(24 * CELL + 2 * R0 * q + R0 * r, 24 * CELL + 227023 * r, R0, pt, p, p)
    w.c[0] = [BIG] * (48 * 48)
    return w


def shell(q, r):
    return max(abs(q), abs(r), abs(q + r))


def crowd(n=800):
    # very many very small pieces in four cells, in poor water
    w = World(16, 16, [EIGHTH])
    for k in range(n):
        w.add(7 * CELL + rnd(7, k, 0, 0) % (2 * CELL), 7 * CELL + rnd(7, k, 1, 0) % (2 * CELL),
              4096, ONE, ONE, ONE)
    w.c[0] = [100000] * (16 * 16)
    return w


CASES = {
    'wall0': lambda: wall(0), 'wall64': lambda: wall(64), 'wall410': lambda: wall(410),
    'wall512': lambda: wall(512), 'wall1024': lambda: wall(ONE), 'wall_none': lambda: wall(0, obstruct=False),
    'ring0': lambda: ring(0), 'ring_gap': lambda: ring(0, skip=0), 'ring_flat': lambda: ring(0, flat=True),
    'ring64': lambda: ring(64), 'ring410': lambda: ring(410), 'ring_polar': ring_polar,
    'fill': lambda: fill(ONE, ONE, ONE), 'fill_front': lambda: fill(0, ONE, 0), 'fill_tight': lambda: fill(16, 16, 16),
    'fill_two': lambda: fill(ONE, ONE, ONE, rates=(EIGHTH, (1, 16))),
    'fill_ease': lambda: fill(ONE, ONE, ONE, rates=(EIGHTH, EIGHTH), ease=[ONE, 64]),
    'empty': lambda: fill(ONE, ONE, ONE, water=0, pool=12864 * BIG // ONE),
    'empty_small': lambda: fill(ONE, ONE, ONE, r=4096, water=0, pool=1000000),
    'clump': lambda: clump(512, 512), 'clump_open': lambda: clump(512, 512, obstruct=False),
    'clump_loose': lambda: clump(410, 64), 'clump_sealed': lambda: clump(0, 64),
    'crowd': lambda: crowd(),
    'sink': lambda: sink(ONE, ONE, ONE), 'sink_closed': lambda: sink(0, ONE, 0),
}


def dump(name, steps):
    w = CASES[name](); w.run(steps)
    for s in range(len(w.rates)):
        print('water', s, w.total(s), w.check(s))
    for a in w.p:
        print('pool', a['n'], *a['m'])
    print('held', w.clamp_cell, w.clamp_pool)


def report():
    print('--- a wall across the world, 2,000 steps: amount above (rows 0-9), under (10-13), below (14-23)')
    for name in ('wall_none', 'wall1024', 'wall512', 'wall410', 'wall64', 'wall0'):
        w = CASES[name](); w.run(2000)
        print(f'{name:10} above {w.rows(0, 9):>14,} under {w.rows(10, 13):>14,} below {w.rows(14, 23):>14,}')
    print('--- twelve pieces round a patch, or laid flat under it: amount left near the centre, and far outside')
    for name in ('ring0', 'ring64', 'ring410', 'ring_gap', 'ring_flat'):
        w = CASES[name]()
        t0 = w.total()
        for n in (500, 2000):
            w.run(n - w.step)
            print(f'{name:10} step {n:5} of {t0:,}: inside {w.within(RC[0], RC[1], INSIDE):>14,}'
                  f' outside {w.within(RC[0], RC[1], OUTSIDE, outside=True):>14,}')
    w = CASES['ring_polar'](); t0 = w.total()
    for n in (500, 2000):
        w.run(n - w.step)
        pools = [a['m'][0] for a in w.p]
        print(f'ring_polar step {n:5} of {t0:,}: inside {w.within(RC[0], RC[1], INSIDE):>14,}'
              f' outside {w.within(RC[0], RC[1], OUTSIDE, outside=True):>14,}'
              f' pools {sum(pools):>14,} (least {min(pools):,}, most {max(pools):,})')
    print('--- one piece in even water: its pool as a share of the water, in 1,024ths')
    for name in ('fill', 'fill_front', 'fill_tight'):
        w = CASES[name](); out = []
        for n in (16, 64, 128, 256, 640, 4000):
            w.run(n - w.step); out.append(f'{n}: {w.conc(w.p[0]) * ONE // BIG}')
        print(f'{name:10}', '  '.join(out), ' pool', f"{w.p[0]['m'][0]:,}")
    w = CASES['fill_two'](); w.run(64)
    print('fill_two   after 64 steps, species at 1/8 and 1/16:', w.p[0]['m'])
    w = CASES['fill_ease'](); w.run(64)
    print('fill_ease  after 64 steps, species of ease 1,024 and 64:', w.p[0]['m'])
    w = CASES['fill'](); w.run(40000)
    cell = w.geom[1][0][0][0]
    print('fill       at 40,000 steps: pool for one cell', w.conc(w.p[0]), 'the cell at its first place', w.c[0][cell],
          'least and most cell', min(w.c[0]), max(w.c[0]))
    print('--- a full piece in empty water: pool left, in 1,024ths of the start')
    for name in ('empty', 'empty_small'):
        w = CASES[name](); m0 = w.p[0]['m'][0]; out = []
        for n in (1, 2, 8, 64, 640):
            w.run(n - w.step); out.append(f"{n}: {w.p[0]['m'][0] * ONE // m0}")
        print(f'{name:11}', '  '.join(out), ' held at the pool', w.clamp_pool)
    print('--- nineteen touching pieces, empty, in even water: pool as a share of the water, in 1,024ths')
    for name in ('clump', 'clump_open', 'clump_loose', 'clump_sealed'):
        w = CASES[name]()
        for n in (200, 1000, 3000):
            w.run(n - w.step)
            by = {0: [], 1: [], 2: []}
            for a, (q, r) in zip(w.p, HEX19): by[shell(q, r)].append(w.conc(a) * ONE // BIG)
            print(f'{name:10} step {n:5}: centre {by[0][0]:5}  six round it {min(by[1]):5} to {max(by[1]):5}'
                  f'  outer twelve {min(by[2]):5} to {max(by[2]):5}')
    print('--- 800 very small pieces in four cells of poor water')
    w = CASES['crowd']()
    t0 = w.total()
    places = w.places()[2]
    for n in (1, 10, 100, 1000):
        w.run(n - w.step)
        print(f'crowd step {n:5}: water {w.total():>12,} of {t0:,}  pools {sum(a["m"][0] for a in w.p):>10,}'
              f'  least cell {min(w.c[0]):>7,}  held at the cell {w.clamp_cell:,}  at the pool {w.clamp_pool:,}')
    print('crowd: most places in one cell', max(places))


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    report()
