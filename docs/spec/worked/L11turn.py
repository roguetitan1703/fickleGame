# The lead's own working of an addition to law L11: the turning of a free piece by the water.
# Written 5 Dec 2026, after research note 91 and its two readings by the lead (Nayak et al. 2018;
# Karp-Boss and Jumars 1998), and after E029's sideways run was read. A draft until plan check 11
# is filed. Laws L1 and L4 to L11 are included unchanged (imported from L11.py). Integers only.
#
# What is to be seen: a free cell keeps no direction from one division to the next.
# How it arises: a cell smaller than the smallest eddies feels a laminar shear and rotates in it;
#   a sphere in a shear G turns once in 4 pi / G. At 0.03 to 0.1 a second that is 126 to 419
#   seconds, 6 to 700 turns in a generation. Our water holds no shear at that scale: world C's own
#   flow would turn a piece once in about 570 generations (note 91, the lead's arithmetic).
# So the law carries what is left of the turning at the scale we resolve:
#   (c) when a piece that has no bond divides, its axis is first drawn anew: one of 64 directions,
#       evenly spaced round the circle, each with the same chance, from the world's own random
#       numbers (the seed, the step, the piece's number). Both daughters then take that axis and
#       are set along it as law L10 says. A piece that has a bond keeps its axis: law L3 turns it.
#   The draw is rnd(seed, step, n, TURN) & 63, where n is the number of the piece that divides.
#   A world has the turning or has it not; a world without it is what it was.
# The 64 directions: direction k is at k 64ths of a turn. The table holds a quarter of the circle
#   (17 numbers, Q times the cosine, rounded once and written out here); the rest follows by
#   symmetry, so the 64 directions add up to nothing exactly and none is favoured.
import sys
import L11
from L11 import *
from L4 import rnd

TURN = 0x5455524E      # the fourth number of the draw: the letters TURN
QUARTER = [1073741824, 1068571464, 1053110176, 1027506862, 992008094, 946955747, 892783698,
           830013654, 759250125, 681174602, 596538995, 506158392, 410903207, 311690799,
           209476638, 105245103, 0]


def direction(k):
    # the axis at k 64ths of a turn from pointing right, turning toward down (y grows downward)
    q, i = divmod(k & 63, 16)
    c, s = QUARTER[i], QUARTER[16 - i]
    return ((c, s), (-s, c), (-c, -s), (s, -c))[q]


class World(L11.World):
    turn = False

    def lifecycle(self):
        if self.turn:
            # the pieces that will divide in this step, by law L10's own conditions and order
            left = [a for a in self.p if not ('sw' in a and sum(a['built']) == 0)]
            count = len(left)
            for a in sorted(left, key=lambda q: q['n']):
                if 'sw' not in a or not a.get('divide_at') or sum(a['built']) < a['divide_at']: continue
                sh = a['share']
                fb = sum((v * sh) >> 10 for v in a['built'])
                if fb < TMIN or sum(a['built']) - fb < TMIN or count >= NMAX: continue
                a['ax'], a['ay'] = direction(rnd(self.seed, self.step, a['n'], TURN))
                count += 1
        super().lifecycle()


def report():
    D = [direction(k) for k in range(64)]
    print('the 64 directions: sum', (sum(d[0] for d in D), sum(d[1] for d in D)),
          '| all different', len(set(D)) == 64,
          '| greatest error of length, in units of the axis scale 2^-30:',
          max(abs(d[0] ** 2 + d[1] ** 2 - Q * Q) for d in D) / (2 * Q))
    print('   pointing up (ay < 0)', sum(d[1] < 0 for d in D), 'down', sum(d[1] > 0 for d in D),
          'level', sum(d[1] == 0 for d in D))
    print('   direction 0, 16, 32, 48:', D[0], D[16], D[32], D[48])
    # the draws: 64,000 of them, as a world of 640 pieces dividing at 100 steps would make
    cnt = [0] * 64
    for step in range(1, 101):
        for n in range(640):
            cnt[rnd(1, step, n, TURN) & 63] += 1
    chi = sum((c - 1000) ** 2 for c in cnt) / 1000
    print('64,000 draws with seed 1: least', min(cnt), 'most', max(cnt), 'of 1,000 expected; chi-square',
          round(chi, 1), 'on 63 degrees of freedom')
    # one piece dividing at 6,400 steps in a row: is a direction related to the one before?
    seq = [rnd(1, step, 0, TURN) & 63 for step in range(1, 6401)]
    same = sum(a == b for a, b in zip(seq, seq[1:]))
    near = sum(min((a - b) & 63, (b - a) & 63) <= 8 for a, b in zip(seq, seq[1:]))
    print('one piece, 6,400 divisions in a row: the same direction as the last', same, '(100 expected);',
          'within an eighth of a turn of the last', near, '(1,700 expected)')
    # 127 is 2.7 standard deviations (9.9) above 100, so the same count for 40 pieces and seeds:
    res = []
    for seed in range(1, 9):
        for n in range(5):
            seq = [rnd(seed, step, n, TURN) & 63 for step in range(1, 6401)]
            res.append(sum(a == b for a, b in zip(seq, seq[1:])))
    mean = sum(res) / len(res)
    sd = (sum((v - mean) ** 2 for v in res) / len(res)) ** 0.5
    print('   the same count for seeds 1 to 8 and pieces 0 to 4: mean', round(mean, 1), 'spread', round(sd, 1),
          'least', min(res), 'most', max(res), '(100 and 9.9 expected)')
    # law L10's case of equal halves, with the turning: where the daughters lie, and the accounts
    for seed in (1, 2):
        wd = World(24, 24); wd.heatlaw = False; wd.seed = seed; wd.turn = True
        wd.L0 = [0, 0]; wd.kw = [8, 4]
        a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G), energy=4 * 10 ** 11)
        a['m'] = [10 ** 9 + k for k in range(8)]; a['m'][HEAT] = 0
        a['divide_at'] = 1; a['share'] = 512
        k = rnd(seed, wd.step, 0, TURN) & 63
        wd.run(1)
        print(f'halves, seed {seed}: direction drawn {k} = {direction(k)}; pieces {len(wd.p)}')
        for b in wd.p:
            print(f'   piece {b["n"]}: centre ({b["x"]:,}, {b["y"]:,}) radius {b["r"]:,} axis ({b["ax"]:,}, {b["ay"]:,})'
                  f' built {sum(b["built"]):,}')
    # without the turning the world is law L10's: the same case gives the figures of L10.py
    wd = World(24, 24); wd.heatlaw = False
    wd.L0 = [0, 0]; wd.kw = [8, 4]
    a = wd.add_made(12 * CELL, 12 * CELL, (G, G, G), energy=4 * 10 ** 11)
    a['m'] = [10 ** 9 + k for k in range(8)]; a['m'][HEAT] = 0
    a['divide_at'] = 1; a['share'] = 512
    wd.run(1)
    print('halves, no turning:', [(b['x'], b['y']) for b in wd.p], '(L10.py: (786432, 748041) and (786432, 824823))')


if __name__ == '__main__':
    report()
