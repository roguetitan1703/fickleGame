# For experiment E034: what the laws give for a hand-made unit whose water is held at a fixed
# amount of dissolved matter, by the size at which it divides and by its drives.
#
# Law L10's case "growing" (one unit made by hand in a lit world of 24 by 24 cells), with one
# device that is not a law: after every step the oxidised dissolved A, B and C of every cell
# are set back to `c`, so the water does not run out as it does in a closed world. The accounts
# of law L5 are therefore not kept by this program, and no figure of it is a figure of a world.
# It answers one question: with energy in plenty and the matter outside held low, what decides
# how long a unit takes from one division to the next?
#
# usage: python E034-size.py            (the whole table)
import sys
import L5, L12
from L4 import BIG, CELL
from L5 import AO, BO, CO
from L9 import G


def run(c, light, divide_at, drive, steps):
    wd = L12.World(24, 24); wd.heatlaw = False
    L5.even(wd, {AO: c, BO: c, CO: c})
    wd.L0 = [light * BIG, light * BIG]; wd.kw = [8, 4]
    a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G), red=(drive,) * 3, syn=(drive,) * 3)
    a['divide_at'] = divide_at * 10 ** 9; a['share'] = 512
    n0 = a['n']
    times = []; last = wd.divided; full = 0; seen = 0
    while wd.step < steps:
        before = {p['n']: sum(p['built']) for p in wd.p}
        wd.run(1)
        L5.even(wd, {AO: c, BO: c, CO: c})
        if wd.divided != last:
            now = {p['n']: sum(p['built']) for p in wd.p}
            if n0 in now and now[n0] < before.get(n0, 0) * 3 // 4: times.append(wd.step - 1)
            last = wd.divided
        for p in wd.p:
            if p['n'] == n0:
                seen += 1
                if p['E'] >= 4 * sum(p['built']) - sum(p['built']) // 64: full += 1
    gaps = [b - a for a, b in zip(times, times[1:])]
    built = sum(sum(p['built']) for p in wd.p)
    return times, gaps, built, len(wd.p), full / max(seen, 1)


def report():
    steps = 6000
    print('one hand-made unit, the water held at c of each oxidised element in every cell, %d steps' % steps)
    print('c (thousand millions a cell) | light | divides at | drives | steps of the first unit\'s divisions | '
          'steps between them | pieces at the end | share of steps with a full store')
    for c in (BIG * 3 // 10, BIG, 3 * BIG):
        for light in (12,):
            for divide_at, drive in ((315, 128), (315, 140), (315, 114), (283, 128), (252, 128), (158, 128)):
                t, g, b, n, f = run(c, light, divide_at, drive, steps)
                print('%4.1f | %2d | %3d | %3d | %s | %s | %d | %.2f' % (
                    c / BIG, light, divide_at, drive, ' '.join(map(str, t[:8])), ' '.join(map(str, g[:7])), n, f))
                sys.stdout.flush()


if __name__ == '__main__':
    report()
