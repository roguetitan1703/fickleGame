# The lead's own working of law L2, second form. Integers only. Division rounds toward zero.
# Movement: d_i = F_i*M/(1024*r_i) + sum_j c_ij * dold_j / max(1024, C_i)
# Contact:  N = s_ij * K * o / 1024, K = KFAC*rr/M, rr = r_i*r_j/(r_i+r_j); floor: rr = r_i, s = s_i
from math import isqrt

CELL = 65536
ONE = 1024
M = 4096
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
    def __init__(self, w_cells, h_cells, seed=1, kfac=256):
        self.wp = w_cells * CELL
        self.yf = h_cells * CELL
        self.seed = seed
        self.step = 0
        self.kfac = kfac
        self.p = []
        self.capped = 0

    def add(self, x, y, r, w, s=1024):
        self.p.append(dict(n=len(self.p), x=x, y=y, r=r, w=w, s=s, ox=0, oy=0, rx=0, ry=0))

    def advance(self):
        n = len(self.p)
        fx = [0] * n; fy = [0] * n; cov = [0] * n; con = [[] for _ in range(n)]
        energy = 0
        wall = 0
        for i in range(n):
            a = self.p[i]
            for j in range(i + 1, n):
                b = self.p[j]
                dx = b['x'] - a['x']
                if dx > self.wp // 2: dx -= self.wp
                elif dx < -(self.wp // 2): dx += self.wp
                dy = b['y'] - a['y']
                R = a['r'] + b['r']
                h = min(a['r'], b['r']) // 4
                if abs(dx) > R + h or abs(dy) > R + h: continue
                d = isqrt(dx * dx + dy * dy)
                g = d - R
                if g >= h: continue
                t = h if g <= 0 else h - g
                ci = (ONE * b['r'] * t) // (3 * R * h)
                cj = (ONE * a['r'] * t) // (3 * R * h)
                cov[i] += ci; con[i].append((ci, b['ox'], b['oy']))
                cov[j] += cj; con[j].append((cj, a['ox'], a['oy']))
                if g < 0:
                    o = -g
                    rr = (a['r'] * b['r']) // R
                    K = (self.kfac * rr) // M
                    sij = (2 * a['s'] * b['s']) // (a['s'] + b['s'])
                    N = (sij * K * o) // ONE
                    energy += N * o
                    if d > 0:
                        ffx = tdiv(N * dx, d); ffy = tdiv(N * dy, d)
                    else:
                        bit = rnd(self.seed, self.step, a['n'], b['n']) & 1
                        ffx = N if bit else -N; ffy = 0
                    fx[i] -= ffx; fy[i] -= ffy; fx[j] += ffx; fy[j] += ffy
        for i in range(n):
            a = self.p[i]
            K = (self.kfac * a['r']) // M
            o = a['y'] + a['r'] - self.yf
            if o > 0:
                N = (a['s'] * K * o) // ONE
                fy[i] -= N; wall -= N; energy += N * o
            o = a['r'] - a['y']
            if o > 0:
                N = (a['s'] * K * o) // ONE
                fy[i] += N; wall += N; energy += N * o
            fy[i] += a['w']
        moved = 0
        for i, a in enumerate(self.p):
            den = ONE * a['r']
            sx = 0; sy = 0
            for (c, ox, oy) in con[i]:
                if cov[i] > ONE: c = (c * ONE) // cov[i]
                sx += c * ox; sy += c * oy
            numx = fx[i] * M + a['r'] * sx + a['rx']
            numy = fy[i] * M + a['r'] * sy + a['ry']
            ddx = tdiv(numx, den); ddy = tdiv(numy, den)
            a['rx'] = numx - ddx * den; a['ry'] = numy - ddy * den
            cap = a['r'] // 8
            if abs(ddx) > cap: ddx = cap if ddx > 0 else -cap; a['rx'] = 0; self.capped += 1
            if abs(ddy) > cap: ddy = cap if ddy > 0 else -cap; a['ry'] = 0; self.capped += 1
            a['nx'] = (a['x'] + ddx) % self.wp; a['ny'] = a['y'] + ddy
            a['d'] = (ddx, ddy); a['c'] = cov[i]
            if ddx or ddy: moved += 1
        for a in self.p:
            a['x'], a['y'] = a['nx'], a['ny']; a['ox'], a['oy'] = a['d']
        self.step += 1
        return moved, energy, sum(fx), sum(fy), wall


R0 = 131072
W0 = 1048576


def case1():
    w = World(64, 64)
    w.add(32 * CELL, 10 * CELL, R0, W0)
    w.add(16 * CELL, 10 * CELL, 2 * R0, 4 * W0)
    w.add(48 * CELL, 30 * CELL, R0, -W0)
    w.add(8 * CELL, 30 * CELL, R0, 0)
    w.advance()
    print('case1 moves', [a['d'] for a in w.p])


def case2(s=1024):
    w = World(64, 64)
    w.add(32 * CELL, 64 * CELL - R0, R0, W0, s)
    hist = []
    for _ in range(5000):
        moved, *_ = w.advance()
        hist.append(w.p[0]['y'] + R0 - w.yf)
        if moved == 0: break
    mono = all(hist[i] <= hist[i + 1] for i in range(len(hist) - 1))
    print('case2 s', s, 'first', hist[:4], 'rest overlap', hist[-1], 'at step', w.step, 'monotone', mono)


def case3():
    w = World(64, 64)
    w.add(20 * CELL, 20 * CELL, R0, 0)
    w.add(20 * CELL + 200000, 20 * CELL, R0, 0)
    seq = []
    for _ in range(4):
        w.advance(); seq.append(w.p[1]['d'][0])
    n = 4
    while True:
        moved, *_ = w.advance(); n += 1
        if moved == 0: break
    print('case3 first moves of right piece', seq, 'cover', w.p[0]['c'], 'rest gap', (w.p[1]['x'] - w.p[0]['x']) - 2 * R0, 'after', n)


def case4(vertical):
    w = World(64, 64)
    w.add(20 * CELL, 20 * CELL, R0, W0)
    if vertical: w.add(20 * CELL, 20 * CELL + 2 * R0, R0, W0)
    else: w.add(20 * CELL + 2 * R0, 20 * CELL, R0, W0)
    seq = []
    for _ in range(8):
        w.advance(); seq.append(tuple(a['d'][1] for a in w.p))
    for _ in range(300): w.advance()
    dx = w.p[1]['x'] - w.p[0]['x']; dy = w.p[1]['y'] - w.p[0]['y']
    print('case4', 'vertical' if vertical else 'side by side', seq, 'after 308:', [a['d'] for a in w.p], 'gap', isqrt(dx*dx+dy*dy) - 2*R0)


def case5():
    w = World(64, 64)
    w.add(64 * CELL - 100000, 20 * CELL, R0, 0)
    w.add(100000, 20 * CELL, R0, 0)
    w.advance()
    print('case5 wrap moves', [a['d'] for a in w.p])


def case6():
    w = World(64, 64, seed=3)
    w.add(20 * CELL, 20 * CELL, R0, 0); w.add(20 * CELL, 20 * CELL, R0, 0)
    w.advance()
    print('case6 same centre', [a['d'] for a in w.p], 'capped', w.capped)


def relax(kfac, label, squeeze=0.8):
    w = World(64, 64, seed=9, kfac=kfac)
    s = int(2 * R0 * squeeze)
    for q in range(-2, 3):
        for rr in range(-2, 3):
            if abs(q + rr) <= 2:
                w.add(32 * CELL + s * q + s * rr // 2, 32 * CELL + (s * rr * 866) // 1000, R0, 0)
    last = None; rises = 0; first_rise = None
    for i in range(6000):
        moved, energy, *_ = w.advance()
        if last is not None and energy > last:
            rises += 1
            if first_rise is None: first_rise = (w.step, energy - last, last)
        last = energy
        if moved == 0: break
    print(label, 'steps', w.step, 'energy rises', rises, first_rise, 'capped', w.capped, 'final energy', last)


def heap(label, npieces=24, wcells=12, hcells=24):
    w = World(wcells, hcells, seed=5)
    for i in range(npieces):
        r = R0 if i % 3 else R0 * 3 // 4
        w.add(rnd(5, i, 0, 0) % w.wp, 2 * CELL + (rnd(5, i, 1, 0) % ((hcells - 10) * CELL)), r, W0 if i % 3 else W0 * 9 // 16)
    rest_at = None; bad = 0
    for _ in range(200000):
        moved, energy, sfx, sfy, wall = w.advance()
        if sfx != 0 or sfy != sum(a['w'] for a in w.p) + wall: bad += 1
        if moved == 0: rest_at = w.step; break
    worst = 0
    for i, a in enumerate(w.p):
        worst = max(worst, a['y'] + a['r'] - w.yf)
        for b in w.p[i + 1:]:
            dx = b['x'] - a['x']
            if dx > w.wp // 2: dx -= w.wp
            elif dx < -(w.wp // 2): dx += w.wp
            worst = max(worst, a['r'] + b['r'] - isqrt(dx * dx + (b['y'] - a['y']) ** 2))
    top = min(a['y'] - a['r'] for a in w.p)
    print(label, 'rest at', rest_at, 'capped', w.capped, 'force sums wrong', bad, 'worst overlap', worst,
          '= r/%d' % (R0 // max(worst, 1)), 'heap height in diameters', (w.yf - top) // (2 * R0))


def tower(n):
    w = World(64, 64)
    for m in range(n):
        w.add(32 * CELL, 64 * CELL - R0 - 2 * R0 * m, R0, W0)
    still = 0
    while still < 200 and w.step < 100000:
        moved, *_ = w.advance()
        still = still + 1 if moved == 0 else 0
    ys = [a['y'] for a in w.p]
    over = [ys[0] + R0 - w.yf] + [2 * R0 - (ys[m] - ys[m + 1]) for m in range(n - 1)]
    print('tower of', n, 'overlaps from the floor up', over, 'steps', w.step, 'x moved', any(a['x'] != 32 * CELL for a in w.p))


def slow():
    # a piece 100 times lighter than the dead band of the first form
    w = World(64, 64)
    w.add(32 * CELL, 10 * CELL, R0, 1000)
    y0 = w.p[0]['y']
    for _ in range(32768): w.advance()
    print('slow piece: weight 1000 moved', w.p[0]['y'] - y0, 'in 32768 steps; exact', 1000 * M * 32768 // (ONE * R0))


def wide_heap():
    w = World(40, 40, seed=5)
    k = 0
    for row in range(6):
        for col in range(9):
            r = R0 if k % 3 else R0 * 3 // 4
            jx = rnd(5, k, 0, 0) % 30000; jy = rnd(5, k, 1, 0) % 30000
            w.add((col * 4 * CELL + 2 * CELL + jx) % w.wp, 4 * CELL + row * 5 * CELL + jy, r, W0 if k % 3 else W0 * 9 // 16)
            k += 1
    bad = 0; still = 0; maxmove_late = 0
    for _ in range(60000):
        moved, energy, sfx, sfy, wall = w.advance()
        if sfx != 0 or sfy != sum(a['w'] for a in w.p) + wall: bad += 1
        still = still + 1 if moved == 0 else 0
        if w.step > 50000: maxmove_late = max(maxmove_late, max(max(abs(a['d'][0]), abs(a['d'][1])) for a in w.p))
        if still >= 500: break
    worst = 0
    for i, a in enumerate(w.p):
        worst = max(worst, a['y'] + a['r'] - w.yf)
        for b in w.p[i + 1:]:
            dx = b['x'] - a['x']
            if dx > w.wp // 2: dx -= w.wp
            elif dx < -(w.wp // 2): dx += w.wp
            worst = max(worst, a['r'] + b['r'] - isqrt(dx * dx + (b['y'] - a['y']) ** 2))
    top = min(a['y'] - a['r'] for a in w.p)
    print('wide heap 54: steps', w.step, 'still for', still, 'largest move after step 50000', maxmove_late, 'capped', w.capped,
          'force sums wrong', bad, 'worst overlap', worst, '= r/%d' % (R0 // max(worst, 1)), 'height in diameters x10', (w.yf - top) * 10 // (2 * R0))


def dump(name, steps):
    made = {}
    class Rec(World):
        def __init__(self, *a, **k):
            super().__init__(*a, **k); made['w'] = self
        def advance(self):
            if self.step >= steps: raise StopIteration
            return super().advance()
    g = globals(); g['World'] = Rec
    fn = {'case4_side': lambda: case4(False), 'case4_vertical': lambda: case4(True), 'tower8': lambda: tower(8),
          'relax': lambda: relax(256, 'relax')}.get(name, g.get(name))
    try:
        fn()
    except StopIteration:
        pass
    w = made['w']
    while w.step < steps: World.advance(w)
    for a in w.p: print(a['n'], a['x'], a['y'], a['ox'], a['oy'], a['rx'], a['ry'])


if __name__ == '__main__':
    import sys
    if len(sys.argv) == 4 and sys.argv[1] == 'dump':
        import io, contextlib
        buf = io.StringIO()
        dump(sys.argv[2], int(sys.argv[3])); sys.exit(0)
    case1(); case2(); case2(256); case3(); case4(False); case4(True); case5(); case6()
    relax(256, 'relax, law as written')
    relax(1024, 'relax, contact 4x stiffer than the law allows')
    tower(8); slow(); wide_heap()
