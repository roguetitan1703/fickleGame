# The lead's own working of law L3: bonds between pieces, and the turning of a piece.
# Law L2 (weight, the water's resistance, contact) is included unchanged.
# Integers only. Division rounds toward zero.
from math import isqrt

CELL = 65536
ONE = 1024
M = 4096
CONTACT = 256
Q = 1 << 30          # scale of the axis, a unit vector
B = 1 << 15          # scale of a bond's place on a piece, a unit vector in the piece's own frame
SUNIT = 1 << 16      # force a bond of adhesion 1 can carry (trial)
WIDTH = 4            # half-width of a joint: the smaller radius divided by this (trial)
MASK = (1 << 64) - 1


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
    def __init__(self, w_cells, h_cells, seed=1, bonds_on=True):
        self.wp = w_cells * CELL
        self.yf = h_cells * CELL
        self.seed = seed
        self.step = 0
        self.p = []
        self.bonds = {}       # (i, j) with i < j -> (pi, qi, pj, qj)
        self.cut = 0
        self.broken = 0
        self.formed = 0
        self.bonds_on = bonds_on

    def add(self, x, y, r, w, s=1024, af=1024, ab=1024, ax=Q, ay=0):
        self.p.append(dict(n=len(self.p), x=x, y=y, r=r, w=w, s=s, af=af, ab=ab, ax=ax, ay=ay,
                           ux=0, uy=0, qx=0, qy=0, qt=0))

    def delta(self, a, b):
        dx = b['x'] - a['x']
        if dx > self.wp // 2: dx -= self.wp
        elif dx < -(self.wp // 2): dx += self.wp
        return dx, b['y'] - a['y']

    @staticmethod
    def lever(a, p, q):
        # the bond's place on the piece, as a vector from the centre, in the world
        wx = p * a['ax'] - q * a['ay']
        wy = p * a['ay'] + q * a['ax']
        return tdiv(a['r'] * wx, Q * B), tdiv(a['r'] * wy, Q * B)

    @staticmethod
    def inframe(a, lx, ly):
        # a vector from the centre, in the world, written in the piece's own frame (unit = radius)
        p = tdiv((lx * a['ax'] + ly * a['ay']) * B, a['r'] * Q)
        q = tdiv((ly * a['ax'] - lx * a['ay']) * B, a['r'] * Q)
        return p, q

    @staticmethod
    def half(a, p):
        return a['af'] if p >= 0 else a['ab']

    def advance(self):
        n = len(self.p)
        fx = [0] * n; fy = [0] * n; tq = [0] * n; cov = [0] * n; con = [[] for _ in range(n)]
        new_bonds = []
        for i in range(n):
            a = self.p[i]
            for j in range(i + 1, n):
                b = self.p[j]
                dx, dy = self.delta(a, b)
                R = a['r'] + b['r']
                h = min(a['r'], b['r']) // 4
                if abs(dx) > R + h or abs(dy) > R + h: continue
                d = isqrt(dx * dx + dy * dy)
                g = d - R
                if g >= h: continue
                t = h if g <= 0 else h - g
                ci = (ONE * b['r'] * t) // (3 * R * h)
                cj = (ONE * a['r'] * t) // (3 * R * h)
                cov[i] += ci; con[i].append((ci, b['ux'], b['uy']))
                cov[j] += cj; con[j].append((cj, a['ux'], a['uy']))
                if g < 0:
                    o = -g
                    rr = (a['r'] * b['r']) // R
                    K = (CONTACT * rr) // M
                    sij = (2 * a['s'] * b['s']) // (a['s'] + b['s'])
                    N = (sij * K * o) // ONE
                    if d > 0:
                        ffx = tdiv(N * dx, d); ffy = tdiv(N * dy, d)
                    else:
                        bit = rnd(self.seed, self.step, a['n'], b['n']) & 1
                        ffx = N if bit else -N; ffy = 0
                    fx[i] -= ffx; fy[i] -= ffy; fx[j] += ffx; fy[j] += ffy
                # a bond forms where two adhesive surfaces touch
                if self.bonds_on and g <= 0 and d > 0 and (i, j) not in self.bonds:
                    # the joint has a width: two places on each piece, a = WIDTH share of the
                    # smaller radius to either side of the point of contact
                    aw = min(a['r'], b['r']) // WIDTH
                    places = []
                    for sgn in (1, -1):
                        # in the world, from each centre: r n +- a t, with n = (dx, dy)/d, t = (-dy, dx)/d
                        lix = tdiv(a['r'] * dx - sgn * aw * dy, d); liy = tdiv(a['r'] * dy + sgn * aw * dx, d)
                        ljx = tdiv(-b['r'] * dx - sgn * aw * dy, d); ljy = tdiv(-b['r'] * dy + sgn * aw * dx, d)
                        places.append((self.inframe(a, lix, liy), self.inframe(b, ljx, ljy)))
                    pmid_i = places[0][0][0] + places[1][0][0]
                    pmid_j = places[0][1][0] + places[1][1][0]
                    if min(self.half(a, pmid_i), self.half(b, pmid_j)) > 0:
                        new_bonds.append(((i, j), (places, pmid_i, pmid_j)))
        broken = []
        for (i, j), (places, pmid_i, pmid_j) in self.bonds.items():
            a = self.p[i]; b = self.p[j]
            dx, dy = self.delta(a, b)
            d = isqrt(dx * dx + dy * dy)
            R = a['r'] + b['r']
            rr = (a['r'] * b['r']) // R
            sij = (2 * a['s'] * b['s']) // (a['s'] + b['s'])
            kb = (sij * ((CONTACT * rr) // M)) // (4 * ONE)     # each of the two places: a quarter of K
            S = min(self.half(a, pmid_i), self.half(b, pmid_j)) * SUNIT
            acc = []
            snap = False
            for ((pi, qi), (pj, qj)) in places:
                lix, liy = self.lever(a, pi, qi)
                ljx, ljy = self.lever(b, pj, qj)
                ex = dx + ljx - lix            # from i's place to j's place
                ey = dy + ljy - liy
                if d > 0:
                    en = tdiv(ex * dx + ey * dy, d)            # along the line of centres
                    enx = tdiv(en * dx, d); eny = tdiv(en * dy, d)
                else:
                    en = 0; enx = 0; eny = 0
                etx = ex - enx; ety = ey - eny                 # across it
                if en < 0: enx = 0; eny = 0                    # a bond does not push
                Fx = kb * (enx + etx); Fy = kb * (eny + ety)   # on i; the opposite on j
                if 4 * (Fx * Fx + Fy * Fy) > S * S:            # either place carrying over half the strength
                    snap = True
                acc.append((Fx, Fy, lix, liy, ljx, ljy))
            if snap:
                broken.append((i, j)); continue
            for (Fx, Fy, lix, liy, ljx, ljy) in acc:
                fx[i] += Fx; fy[i] += Fy; fx[j] -= Fx; fy[j] -= Fy
                tq[i] += lix * Fy - liy * Fx
                tq[j] += ljx * (-Fy) - ljy * (-Fx)
        moved = 0
        for i, a in enumerate(self.p):
            a['oy0'] = a['y']
            o = a['y'] + a['r'] - self.yf
            if o > 0: fy[i] -= (a['s'] * ((CONTACT * a['r']) // M) * o) // ONE
            o = a['r'] - a['y']
            if o > 0: fy[i] += (a['s'] * ((CONTACT * a['r']) // M) * o) // ONE
            fy[i] += a['w']
            den = ONE * a['r']
            sx = 0; sy = 0
            for (c, ox, oy) in con[i]:
                if cov[i] > ONE: c = (c * ONE) // cov[i]
                sx += c * ox; sy += c * oy
            numx = fx[i] * M + a['r'] * sx + a['qx']
            numy = fy[i] * M + a['r'] * sy + a['qy']
            ddx = tdiv(numx, den); ddy = tdiv(numy, den)
            a['nqx'] = numx - ddx * den; a['nqy'] = numy - ddy * den
            cap = a['r'] // 8
            if abs(ddx) > cap: ddx = cap if ddx > 0 else -cap; a['nqx'] = 0; self.cut += 1
            if abs(ddy) > cap: ddy = cap if ddy > 0 else -cap; a['nqy'] = 0; self.cut += 1
            # turning: the torque moves the surface as a force of torque / r would move the piece
            numt = tdiv(tq[i], a['r']) * M + a['qt']
            st = tdiv(numt, den)
            a['nqt'] = numt - st * den
            if abs(st) > cap: st = cap if st > 0 else -cap; a['nqt'] = 0; self.cut += 1
            wq = tdiv(st * Q, a['r'])                       # angle turned, in units of 1/Q radian
            nax = a['ax'] - tdiv(a['ay'] * wq, Q)
            nay = a['ay'] + tdiv(a['ax'] * wq, Q)
            nn = isqrt(nax * nax + nay * nay)
            a['nax'] = tdiv(nax * Q, nn); a['nay'] = tdiv(nay * Q, nn)
            a['nx'] = (a['x'] + ddx) % self.wp; a['ny'] = a['y'] + ddy
            a['d'] = (ddx, ddy); a['c'] = cov[i]; a['turn'] = st
            if ddx or ddy or st: moved += 1
        for a in self.p:
            a['x'], a['y'] = a['nx'], a['ny']; a['ux'], a['uy'] = a['d']
            a['qx'], a['qy'], a['qt'] = a['nqx'], a['nqy'], a['nqt']
            a['ax'], a['ay'] = a['nax'], a['nay']
        for k in broken:
            del self.bonds[k]; self.broken += 1
        for k, v in new_bonds:
            self.bonds[k] = v; self.formed += 1
        self.step += 1
        return moved


R0 = 131072
W0 = 1048576
S2 = 2 * R0
HEX = [(0, 0), (S2, 0), (-S2, 0), (S2 // 2, S2 * 866 // 1000), (-S2 // 2, S2 * 866 // 1000),
       (S2 // 2, -(S2 * 866 // 1000)), (-S2 // 2, -(S2 * 866 // 1000))]


def seven(bonds_on):
    w = World(64, 400, bonds_on=bonds_on)
    for (x, y) in HEX: w.add(32 * CELL + x, 20 * CELL + y, R0, W0)
    for _ in range(600): w.advance()
    y0 = [a['y'] for a in w.p]
    for _ in range(1024): w.advance()
    sunk = [a['y'] - y0[i] for i, a in enumerate(w.p)]
    spread = max(a['y'] for a in w.p) - min(a['y'] for a in w.p)
    print('seven, bonds', bonds_on, ': bonds', len(w.bonds), 'broken', w.broken, 'sunk in 1024 steps', sunk,
          'per step x100', [s * 100 // 1024 for s in sunk], 'height of clump', spread, 'cut', w.cut)


def pull(times_strength_x100):
    # two bonded pieces, the upper pulled up and the lower down by the same force
    w = World(64, 400)
    T = (1024 * SUNIT) * times_strength_x100 // 100
    w.add(32 * CELL, 100 * CELL, R0, -T)
    w.add(32 * CELL, 100 * CELL + S2, R0, T)
    w.advance()                     # the bond forms
    for a in w.p: a['w'] = 0
    w.advance()
    w.p[0]['w'] = -T; w.p[1]['w'] = T
    for _ in range(4000):
        w.advance()
        if w.broken: break
    gap = (w.p[1]['y'] - w.p[0]['y']) - S2
    print('pull at', times_strength_x100, '% of strength: broken', w.broken, 'at step', w.step, 'gap', gap)


def chain(n=6):
    # a horizontal chain, bent by forces at its ends, then let go
    w = World(128, 400)
    for i in range(n): w.add(20 * CELL + i * S2, 100 * CELL, R0, 0)
    w.advance()
    nb = len(w.bonds)
    w.p[0]['w'] = W0 * 4; w.p[n - 1]['w'] = W0 * 4; w.p[n // 2]['w'] = -W0 * 4; w.p[n // 2 - 1]['w'] = -W0 * 4
    for _ in range(3000): w.advance()
    sag1 = max(a['y'] for a in w.p) - min(a['y'] for a in w.p)
    for a in w.p: a['w'] = 0
    for _ in range(20000): w.advance()
    sag2 = max(a['y'] for a in w.p) - min(a['y'] for a in w.p)
    print('chain of', n, ': bonds', nb, 'broken', w.broken, 'bend under load', sag1, '(r/%d)' % (R0 // max(sag1, 1)),
          'after release', sag2, 'cut', w.cut)


def ring(bonds_on, n=12):
    # a ring of n pieces standing on the floor under its own weight
    w = World(64, 64, bonds_on=bonds_on)
    # radius of the ring so that neighbours touch: chord = 2 r, with a table of 12 directions
    dirs = [(1000, 0), (866, 500), (500, 866), (0, 1000), (-500, 866), (-866, 500),
            (-1000, 0), (-866, -500), (-500, -866), (0, -1000), (500, -866), (866, -500)]
    rad = S2 * 1000 // 518           # chord of 30 degrees = 0.5176 of the radius
    cy = 64 * CELL - R0 - rad
    for (cx_, cy_) in dirs:
        w.add(32 * CELL + rad * cx_ // 1000, cy + rad * cy_ // 1000, R0, W0)
    h0 = max(a['y'] for a in w.p) - min(a['y'] for a in w.p)
    out = []
    for k in range(6):
        for _ in range(5000): w.advance()
        out.append((max(a['y'] for a in w.p) - min(a['y'] for a in w.p)) * 100 // h0)
    print('ring of', n, 'bonds', bonds_on, ': height as % of start every 5000 steps', out, 'bonds', len(w.bonds),
          'broken', w.broken, 'cut', w.cut)


CASES = {
    'seven_bonded': lambda: seven(True), 'seven_loose': lambda: seven(False),
    'pull50': lambda: pull(50), 'pull90': lambda: pull(90), 'pull110': lambda: pull(110), 'pull200': lambda: pull(200),
    'chain': chain, 'ring_bonded': lambda: ring(True), 'ring_loose': lambda: ring(False),
}


def dump(name, steps):
    # the state of a case after a number of steps: one line per piece, then one per bond
    made = {}
    base = World

    class Rec(base):
        def __init__(self, *a, **k):
            super().__init__(*a, **k); made['w'] = self

        def advance(self):
            if self.step >= steps: raise StopIteration
            return super().advance()
    globals()['World'] = Rec
    try:
        CASES[name]()
    except StopIteration:
        pass
    globals()['World'] = base
    w = made['w']
    while w.step < steps:           # a case that ends early is carried on to the step asked for
        base.advance(w)
    for a in w.p:
        print('piece', a['n'], a['x'], a['y'], a['ux'], a['uy'], a['qx'], a['qy'], a['ax'], a['ay'], a['qt'])
    for (i, j) in sorted(w.bonds):
        places, pmi, pmj = w.bonds[(i, j)]
        flat = [v for ((pi, qi), (pj, qj)) in places for v in (pi, qi, pj, qj)]
        print('bond', i, j, *flat, 1 if pmi >= 0 else 0, 1 if pmj >= 0 else 0)
    print('counts formed', w.formed, 'broken', w.broken, 'cut', w.cut, 'step', w.step)


if __name__ == '__main__':
    import sys
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    seven(False); seven(True)
    pull(50); pull(90); pull(110); pull(200)
    chain()
    ring(False); ring(True)
