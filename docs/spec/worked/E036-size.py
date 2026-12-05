# For experiment E036 (plan check 14, decision 3): what the laws give for a hand-made unit by the
# size at which it divides, with the water held at the amounts MEASURED in world C (E035): 35
# million of each oxidised element in a cell (rows 0 to 7) and 550 million (rows 8 to 15).
#
# As E034-size.py: law L10's case "growing" (one unit made by hand in a lit world of 24 by 24
# cells) with one device that is not a law: after every step the oxidised dissolved A, B and C of
# every cell are set back to `c`. The accounts of law L5 are therefore not kept and no figure of
# this program is a figure of a world. Unlike E034-size.py the world's own numbers are used:
# capacity kt 6, decay 2,304, the store's leak 3 (world C), in place of the laws' trial values.
#
# EXPECTED, written by the lead on 5 Dec 2026 before the first run, from law L4's formulas for a
# unit of radius r (its pool settles near 6% of the water's concentration; what it takes up is
# about 0.185 x c x r / 131,072 a step for each element, so its matter grows as the square root
# of its matter):
#   c = 35 million, light 12, store full on more than 0.9 of the steps:
#       steps from one division to the next: 315 -> 9,300; 250 -> 8,300; 200 -> 7,400;
#       160 -> 6,700; each within a tenth. The time goes as the square root of the size.
#   c = 550 million, light 12: the unit runs at its capacity, not at what it takes up:
#       950 to 1,100 steps at every size, the four within a twentieth of each other.
#
# usage: python E036-size.py > E036-size.txt
import sys
import L5, L7, L9, L12
from L4 import BIG, CELL
from L5 import AO, BO, CO
from L9 import G

L7.KD = 2304
L7.KLN = 3
L9.KT = 6


def run(c, light, divide_at, steps, want=3):
    wd = L12.World(24, 24); wd.heatlaw = False
    L5.even(wd, {AO: c, BO: c, CO: c})
    wd.L0 = [light * BIG, light * BIG]; wd.kw = [8, 4]
    a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G), red=(128,) * 3, syn=(128,) * 3)
    a['divide_at'] = divide_at * 10 ** 9; a['share'] = 512
    n0 = a['n']; kt = a.get('kt')
    times = []; last = wd.divided; full = 0; seen = 0; ratio = []
    while wd.step < steps and len(times) < want + 1:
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
    return times, gaps, len(wd.p), full / max(seen, 1), kt, wd.step


def report():
    print('one hand-made unit (drives 128), the water held at c of each oxidised element in every cell;')
    print('world C\'s numbers: capacity kt %d, decay %d, leak %d' % (L9.KT, L7.KD, L7.KLN))
    print('c (millions a cell) | light | divides at | the unit\'s kt | steps of the first unit\'s divisions | '
          'steps between them | pieces at the end | share of steps with a full store | steps run')
    for c, light, steps in ((35 * 10 ** 6, 12, 40000), (550 * 10 ** 6, 12, 8000), (550 * 10 ** 6, 2, 12000)):
        for divide_at in (315, 250, 200, 160):
            t, g, n, f, kt, s = run(c, light, divide_at, steps)
            print('%4d | %2d | %3d | %s | %s | %s | %d | %.2f | %d' % (
                c // 10 ** 6, light, divide_at, kt, ' '.join(map(str, t[:6])), ' '.join(map(str, g[:5])), n, f, s))
            sys.stdout.flush()


if __name__ == '__main__':
    report()
