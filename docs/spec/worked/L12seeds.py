# Law L12 at more than one seed (plan check 13, decision 4, after experiment E032).
# L12.py and its print are not changed: this reads them. Run: python L12seeds.py > L12-seeds.txt
#
# The starting genome is written in readings and acts and translated into each world's patterns.
# The patterns of a world are placed at least 4 bits apart, and a pattern 4 or 5 bits from a
# gene's site still binds it (a strength of 4 or of 1 in 1,024). So what the same genome does
# differs a little from seed to seed. This prints, for seeds 1 to 4:
#   1. what lies within 5 bits of the dividing gene's site or of the act of dividing;
#   2. the growing unit by its genome, dim and bright: the step and the size of its first
#      division, and the shares of its two daughters one step after it.
import L12
import L5

R, A = L12.READS, L12.ACTS


def near(seed):
    rp, ap, _ = L12.place(seed)
    vol = rp[R.index('volume')]
    div = ap[A.index('divide')]
    out = []
    for k, p in zip(R, rp):
        s = L12.strength(p, vol)
        if s and k != 'volume':
            out.append(f'reading {k} to the dividing gene\'s site {s}')
    for k, p in zip(A, ap):
        s = L12.strength(p, vol)
        if s:
            out.append(f'product for {k} to the dividing gene\'s site {s}')
        s = L12.strength(p, div)
        if s and k != 'divide':
            out.append(f'product for {k} to the act divide {s}')
    return out


def grow(seed, light, steps=1400):
    wd = L12.World(24, 24)
    wd.heatlaw = False
    wd.seed = seed
    L5.even(wd, {L12.AO: L12.BIG, L12.BO: L12.BIG, L12.CO: L12.BIG})
    wd.L0 = [light * L12.BIG, light * L12.BIG]
    wd.kw = [8, 4]
    a = wd.add_made(12 * L12.CELL, 12 * L12.CELL, (L12.G, L12.G, L12.G))
    L12.give(wd, a, L12.start_genome(wd))
    for _ in range(steps):
        n0 = len(wd.p)
        b0 = sum(wd.p[0]['built'])
        wd.run(1)
        if len(wd.p) > n0:
            return wd.step - 1, b0 // 10 ** 9, [L12.shares(q['P'], q['built'][1]) for q in wd.p]
    return None, None, []


if __name__ == '__main__':
    for seed in (1, 2, 3, 4):
        n = near(seed)
        print(f'seed {seed}: within 5 bits (strength of 1,024): ' + ('; '.join(n) if n else 'nothing'))
        for light, name in ((4, 'dim'), (16, 'bright'), (64, 'four times bright')):
            s, b, sh = grow(seed, light)
            print(f'   {name}: first division at step {s}, built matter of the parent {b} thousand millions;'
                  f' the daughters\' shares one step after: {sh[0]} and {sh[1]}')
