# Independent reimplementation of law L1, the random fill and the fingerprint, to check the engine.
M = (1 << 64) - 1
def mix(z):
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M
    return z ^ (z >> 31)
def rnd(seed, a, b, c):
    return mix(mix(mix(mix(seed) ^ a) ^ b) ^ c)
def tdiv(n, d):  # division rounding toward zero
    q = abs(n) // d
    return q if n >= 0 else -q
W, H, K, den, num, seed, fill_max, steps = 32, 16, 2, 1024, [128, 32], 7, 1000000000000, 200
cells = [[[rnd(seed, x, y, s) % fill_max for s in range(K)] for x in range(W)] for y in range(H)]
start = [sum(cells[y][x][s] for y in range(H) for x in range(W)) for s in range(K)]
for _ in range(steps):
    new = [[[0] * K for _ in range(W)] for _ in range(H)]
    for y in range(H):
        for x in range(W):
            for s in range(K):
                a = cells[y][x][s]
                tot = tdiv(num[s] * (a - cells[y][(x - 1) % W][s]), den) + tdiv(num[s] * (a - cells[y][(x + 1) % W][s]), den)
                if y > 0: tot += tdiv(num[s] * (a - cells[y - 1][x][s]), den)
                if y + 1 < H: tot += tdiv(num[s] * (a - cells[y + 1][x][s]), den)
                new[y][x][s] = a - tot
    cells = new
end = [sum(cells[y][x][s] for y in range(H) for x in range(W)) for s in range(K)]
b = bytearray(b"FKW1")
for v, n in ((W, 4), (H, 4), (K, 4), (den, 8)): b += v.to_bytes(n, "little")
for v in num: b += v.to_bytes(8, "little")
b += seed.to_bytes(8, "little") + steps.to_bytes(8, "little") + (1).to_bytes(4, "little")
for y in range(H):
    for x in range(W):
        for s in range(K): b += cells[y][x][s].to_bytes(8, "little", signed=True)
h = 0xcbf29ce484222325
for byte in b: h = ((h ^ byte) * 0x100000001b3) & M
print("totals conserved:", start == end, " min:", min(c for r in cells for cc in r for c in cc))
print("fingerprint %016x" % h)
