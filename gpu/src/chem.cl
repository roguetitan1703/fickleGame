/* ---- law L5, the chemistry (engine/src/chem.rs, operation for operation) ----
   Appended to water.cl. flags[0] bit 3 (8): a product in the chemistry left the 63-bit range, or
   an amount of a piece went negative. cnt[2] = times spending was cut, cnt[3] = energy come in. */

#define OXS 6
#define HEATS 7
#define E_RED 8L
#define E_BOND 1L
#define COST_RED 16L
#define GAIN_OXI 4L
#define COST_SYN 2L
#define STORE 4L

long mulc(long a, long b, __global int* flags)
{
    long p = a * b;
    if (mul_hi(a, b) != (p >> 63)) atomic_or(&flags[0], 8);
    return p;
}

ulong mix64(ulong z)
{
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
    return z ^ (z >> 31);
}

ulong rnd4(ulong seed, ulong a, ulong b, ulong c)
{
    return mix64(mix64(mix64(mix64(seed) ^ a) ^ b) ^ c);
}

/* Law L8 part (d): the multiplier of rates by temperature, in 1,024ths (engine/src/heat.rs).
   `t` is the heat of a block per cell (hb >> 2hs). */
long warm_of(long t, long t0, long tds)
{
    if (tds == 0) return 1024L;
    const long d = t - t0;
    const long whole = d >> tds;
    if (whole >= 4) return 1024L << 4;
    if (whole < -4) return 1024L >> 4;
    const long frac = (d - (whole << tds)) >> (tds - 10);
    if (whole >= 0) return (1024L + frac) << whole;
    return (1024L + frac) >> (-whole);
}

long warm_cell(__global const long* hb, long cx, long cy, int w, int hs, long t0, long tds)
{
    const long bw = w >> hs;
    return warm_of(hb[(cy >> hs) * bw + (cx >> hs)] >> (2 * hs), t0, tds);
}

/* Part (a): oxidation by itself, one work item for each cell. Reads the old amounts, adds to the
   new ones (which hold the result of spreading and exchange). */
__kernel void chem_cells(__global const long* old, __global long* nw, __global const long* kself,
                         __global int* flags, const long cn,
                         __global const long* hb, const int w, const int hs, const long t0, const long tds,
                         const int use_heat)
{
    const long i = get_global_id(0);
    if (i >= cn) return;
    const long ox = old[OXS * cn + i];
    if (ox < 65536) return;
    for (int k = 0; k < 3; k++) {
        const int o = 2 * k, r = 2 * k + 1;
        const long xr = old[r * cn + i];
        long q = mulc((((xr >> 16) * (ox >> 16)) >> 8), kself[k], flags);
        q = min(q, xr >> 3);
        q = min(q, ox >> 4);
        if (q != 0 && use_heat) {
            q = mulc(q, warm_cell(hb, i % w, i / w, w, hs, t0, tds), flags) >> 10;
            q = min(q, xr >> 3);
            q = min(q, ox >> 4);
        }
        if (q != 0) {
            nw[r * cn + i] -= q;
            nw[o * cn + i] += q;
            nw[OXS * cn + i] -= q;
            nw[HEATS * cn + i] += E_RED * q;
            long hv = nw[HEATS * cn + i];
            long a0 = nw[o * cn + i];
            if (hv > LIM46 || a0 > LIM46) atomic_or(&flags[0], 1);
        }
    }
}

/* Parts (b) and (c): one work item for each piece. `pold` holds the pool at the start of the step,
   `pnew` the pool after exchange (changed in place). Heat goes to the cell of the piece's centre. */
__kernel void chem_pieces(__global const long* pold, __global long* pnew, __global long* nw,
                          __global const long* px, __global const long* py, __global const long* pid,
                          __global long* built, __global long* en, __global const long* kd,
                          __global const long* kt, __global const long* drv,
                          __global const long* income, __global int* flags, __global long* cnt,
                          const int w, const int h, const int n, const int ks, const long cn,
                          const ulong seed, const ulong step,
                          __global const long* hb, const int hs, const long t0, const long tds, const int use_heat,
                          __global const uint* alive)
{
    const int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    long b[3], dec[3], red[3], oxi[3], syn[3], brk[3];
    long m[8], pl[8];
    for (int s = 0; s < 8; s++) {
        m[s] = pold[(long)i * ks + s];
        pl[s] = pnew[(long)i * ks + s];
    }
    for (int k = 0; k < 3; k++) b[k] = built[(long)k * n + i];
    const long kdi = kd[i], kti = kt[i];
    long e = en[i];
    long heat = 0;
    for (int k = 0; k < 3; k++) {
        long v = mulc(b[k], kdi, flags);
        long q = v >> 20;
        if ((rnd4(seed, step, (ulong)pid[i], (ulong)k) & ((1UL << 20) - 1)) < (ulong)(v & ((1L << 20) - 1))) q += 1;
        dec[k] = min(q, max(b[k] >> 3, min(b[k], 1L)));   // an eighth; 1 where 1 to 7 are left (law L5 as corrected 5 Dec)
    }
    const long cx0w = (px[i] >> 16) % w;
    const long cxw = cx0w < 0 ? cx0w + w : cx0w;
    long cyw = py[i] >> 16;
    if (cyw < 0) cyw = 0;
    if (cyw > h - 1) cyw = h - 1;
    long cap = mulc(b[1], kti, flags) >> 10;
    if (use_heat) cap = mulc(cap, warm_cell(hb, cxw, cyw, w, hs, t0, tds), flags) >> 10;
    long dr[12];
    long dsum0 = 0;
    for (int d = 0; d < 12; d++) {
        dr[d] = drv[(long)d * n + i];
        dsum0 += dr[d];
    }
    const long dsum = max(1024L, dsum0);
    for (int k = 0; k < 3; k++) {
        const int o = 2 * k, r = 2 * k + 1;
        red[k] = min(mulc(cap, dr[k], flags) / dsum, m[o] >> 2);
        oxi[k] = min(min(mulc(cap, dr[3 + k], flags) / dsum, m[r] >> 3), m[OXS] >> 3);
        syn[k] = min(mulc(cap, dr[6 + k], flags) / dsum, m[r] >> 3);
        brk[k] = min(mulc(cap, dr[9 + k], flags) / dsum, b[k] >> 3);
    }
    long cost = COST_RED * (red[0] + red[1] + red[2]) + COST_SYN * (syn[0] + syn[1] + syn[2]);
    long cutn = 0;
    if (cost > e) {
        long f = mulc(e, 1024L, flags) / cost;
        for (int k = 0; k < 3; k++) {
            red[k] = mulc(red[k], f, flags) >> 10;
            syn[k] = mulc(syn[k], f, flags) >> 10;
        }
        cost = COST_RED * (red[0] + red[1] + red[2]) + COST_SYN * (syn[0] + syn[1] + syn[2]);
        cutn = 1;
    }
    for (int k = 0; k < 3; k++) {
        const int o = 2 * k, r = 2 * k + 1;
        pl[o] += oxi[k] - red[k];
        pl[r] += red[k] - oxi[k] - syn[k] + brk[k] + dec[k];
        pl[OXS] += red[k] - oxi[k];
        b[k] += syn[k] - brk[k] - dec[k];
    }
    const long sr = red[0] + red[1] + red[2];
    const long so = oxi[0] + oxi[1] + oxi[2];
    const long ss = syn[0] + syn[1] + syn[2];
    const long sb = brk[0] + brk[1] + brk[2];
    const long sd = dec[0] + dec[1] + dec[2];
    heat += E_RED * sr + (E_RED - GAIN_OXI) * so + E_BOND * ss;
    heat += E_BOND * (sb + sd);
    e = e - cost + GAIN_OXI * so + income[i];
    const long top = STORE * (b[0] + b[1] + b[2]);
    if (e > top) {
        heat += e - top;
        e = top;
    }
    for (int s = 0; s < 8; s++) {
        if (pl[s] < 0 || pl[s] > POOLMAX) atomic_or(&flags[0], 2);
        pnew[(long)i * ks + s] = pl[s];
    }
    for (int k = 0; k < 3; k++) {
        if (b[k] < 0) atomic_or(&flags[0], 8);
        built[(long)k * n + i] = b[k];
    }
    if (e < 0) atomic_or(&flags[0], 8);
    en[i] = e;
    const long cx0 = (px[i] >> 16) % w;
    const long cx = cx0 < 0 ? cx0 + w : cx0;
    long cy = py[i] >> 16;
    if (cy < 0) cy = 0;
    if (cy > h - 1) cy = h - 1;
    const long cell = cy * w + cx;
    long before = atom_add(&nw[HEATS * cn + cell], heat);
    if (before + heat > LIM46) atomic_or(&flags[0], 1);
    if (cutn) atom_add(&cnt[2], 1L);
    atom_add(&cnt[3], income[i]);
}

/* Law L7 (engine/src/chem.rs, digest): one work item for each piece, at the start of the step.
   The rate kd from the built matter and the usable energy now held, then the loss from the store
   (at least 1 if it holds any), added as heat to the cell of the piece's centre. */
__kernel void digest(__global const long* px, __global const long* py, __global const long* built,
                     __global long* en, __global long* kd, __global long* nw, __global int* flags,
                     const int w, const int h, const int n, const long cn,
                     __global const long* hb, const int hs, const long t0, const long tds, const int use_heat,
                     __global const uint* alive, const long world_kd, const long world_kl)
{
    const int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    const long b0 = built[i], b1 = built[(long)n + i], b2 = built[2L * n + i];
    const long tot = b0 + b1 + b2;
    long e = en[i];
    long kdv = 0;
    if (tot != 0) {
        long cat = mulc(b1, 1024L, flags) / tot;
        if (cat < 32) cat = 32;
        const long base = (world_kd * cat) >> 10;
        const long top = mulc(STORE, tot, flags);
        const long lack = top - min(e, top);
        kdv = mulc(base, lack, flags) / top;
    }
    const long cx0 = (px[i] >> 16) % w;
    const long cx = cx0 < 0 ? cx0 + w : cx0;
    long cy = py[i] >> 16;
    if (cy < 0) cy = 0;
    if (cy > h - 1) cy = h - 1;
    if (use_heat) kdv = mulc(kdv, warm_cell(hb, cx, cy, w, hs, t0, tds), flags) >> 10;
    long leak = 0;
    if (e > 0) {
        leak = (e * world_kl) >> 12;
        if (leak < 1) leak = 1;
    }
    e -= leak;
    kd[i] = kdv;
    en[i] = e;
    const long cell = cy * w + cx;
    long before = atom_add(&nw[HEATS * cn + cell], leak);
    if (before + leak >= LIM46) atomic_or(&flags[0], 1);
}

/* Law L8 at the end of the step (engine/src/heat.rs, end_of_step): one work item for each block.
   The heat of the block's cells (species 7 of the new amounts) is summed and added to the block,
   the cells are set to 0, then the block spreads to its neighbours and the top row loses, all from
   the heat of the blocks at the start of the step (`hold`). cnt[4] = heat gone through the top. */
#define HLIMIT (1L << 60)
__kernel void heat_end(__global const long* hold, __global long* hnew, __global long* nw,
                       __global int* flags, __global long* cnt,
                       const int w, const int bw, const int bh, const int hs, const long ks, const long cn)
{
    const long a = get_global_id(0);
    if (a >= (long)bw * bh) return;
    const int bi = (int)(a % bw), bj = (int)(a / bw);
    const int side = 1 << hs;
    long v = hold[a];
    for (int dy = 0; dy < side; dy++) {
        __global long* row = nw + 7 * cn + (long)(bj * side + dy) * w + (long)bi * side;
        for (int dx = 0; dx < side; dx++) {
            v += row[dx];
            row[dx] = 0;
        }
    }
    int nb[4];
    int n = 2;
    nb[0] = bj * bw + (bi + 1) % bw;
    nb[1] = bj * bw + (bi + bw - 1) % bw;
    if (bj > 0) { nb[n] = (int)a - bw; n++; }
    if (bj < bh - 1) { nb[n] = (int)a + bw; n++; }
    const long oa = hold[a];
    for (int q = 0; q < n; q++) v -= (oa - hold[nb[q]]) / 8;
    if (bj == 0) {
        const long q = (oa >> 10) * ks;
        v -= q;
        atom_add(&cnt[4], q);
    }
    if (v < 0 || v >= HLIMIT) atomic_or(&flags[0], 16);
    hnew[a] = v;
}

/* ---- law L6, direct light only (engine/src/light.rs, scatter off) ----
   flags[0]: bit 5 (32) = light on a line left the range 0 to 2^46; bit 6 (64) = the numbers of the
   pieces covering one cell reached 65,536; bit 7 (128) = the cover list is longer than its room.
   cnt[5] = light entered, cnt[6] = light left (0 without scattered light), cnt[7] = heat made by light.
   The cover of cells by pieces is made once (the pieces do not move): a counting sort by cell. */

/* One work item for each piece: the cells whose centre its disc covers (the pieces that capture
   anything only). `fillp` is null for the count and the place to fill for the list. */
void cover_walk(const int i, __global const long* px, __global const long* py, __global const long* pr,
                __global const long* pax, __global const long* pay, __global uint* count,
                __global const uint* start, __global uint* fillp, __global uint* items,
                const uint room, __global int* flags, const int w, const int h, const int dofill)
{
    const long r = pr[i], ax = px[i], ay = py[i];
    long j0 = (ay - r) >> 16;
    if (j0 < 0) j0 = 0;
    long j1 = (ay + r) >> 16;
    if (j1 > h - 1) j1 = h - 1;
    const long i0 = (ax - r) >> 16, i1 = (ax + r) >> 16;
    for (long j = j0; j <= j1; j++) {
        const long dy = j * CELLP + CELLP / 2 - ay;
        for (long ii = i0; ii <= i1; ii++) {
            const long dx = ii * CELLP + CELLP / 2 - ax;
            if (dx * dx + dy * dy <= r * r) {
                long cx = ii % w;
                if (cx < 0) cx += w;
                const long cell = j * w + cx;
                if (!dofill) {
                    atomic_inc(&count[cell]);
                } else {
                    const int front = (dx * pax[i] + dy * pay[i]) >= 0;
                    const uint pos = start[cell] + atomic_inc(&fillp[cell]);
                    if (pos >= room) atomic_or(&flags[0], 128);
                    else items[pos] = (uint)i | (front ? 0u : 0x80000000u);
                }
            }
        }
    }
}

__kernel void cover_count(__global const long* px, __global const long* py, __global const long* pr,
                          __global const long* pax, __global const long* pay, __global const int* active,
                          __global uint* count, __global int* flags, const int w, const int h, const int n)
{
    const int i = get_global_id(0);
    if (i >= n || !active[i]) return;
    cover_walk(i, px, py, pr, pax, pay, count, count, count, (__global uint*)count, 0u, flags, w, h, 0);
}

__kernel void cover_fill(__global const long* px, __global const long* py, __global const long* pr,
                         __global const long* pax, __global const long* pay, __global const int* active,
                         __global const uint* start, __global uint* fillp, __global uint* items,
                         const uint room, __global int* flags, const int w, const int h, const int n)
{
    const int i = get_global_id(0);
    if (i >= n || !active[i]) return;
    cover_walk(i, px, py, pr, pax, pay, fillp, start, fillp, items, room, flags, w, h, 1);
}

/* One work item for each cell: the sum of what the pieces covering it capture, absorb and scatter,
   for each waveband (opt[(s * 3 + a) * n + piece]). */
__kernel void cover_tot(__global const uint* start, __global const uint* items, __global const long* opt,
                        __global long* tot, const int n, const long cn)
{
    const long c = get_global_id(0);
    if (c >= cn) return;
    long t0 = 0, t1 = 0;
    for (uint q = start[c]; q < start[c + 1]; q++) {
        const long p = items[q] & 0x7fffffffu;
        t0 += opt[p] + opt[(long)n + p] + opt[2L * n + p];
        t1 += opt[3L * n + p] + opt[4L * n + p] + opt[5L * n + p];
    }
    tot[c] = t0;
    tot[cn + c] = t1;
}

/* Stage R (the recorder): with rec_rows the light that enters each row on each waveband, summed over
   the columns, is added to lrows (the engine's `light_rows`, which depth.tsv holds); nothing else changes. */
/* One work item for each column of the top row: its line of direct light in each waveband, from
   the surface to the floor. The heat each cell makes is written to `lh` (this item is the only
   one to reach the cell in both wavebands); what a piece captures is added to `lacc` by half. */
__kernel void light_lines(__global const long* tot, __global const uint* start, __global const uint* items,
                          __global const long* ocap, __global long* lh, __global long* lacc,
                          __global int* flags, __global long* cnt,
                          const int w, const int h, const long cn, const int n,
                          const long l00, const long l01, const long kw0, const long kw1,
                          __global const long* hours, const int nh, const long per, const ulong step,
                          const int has_cover, __global long* lrows, const int rec_rows)
{
    const long x0 = get_global_id(0);
    if (x0 >= w) return;
    const ulong hix = (step / (ulong)per) % (ulong)nh;
    const long amount = hours[2 * hix], k = hours[2 * hix + 1];
    const long pls[3] = { 1024L, 1145L, 1448L };
    const long ak = k < 0 ? -k : k;
    const long pl = pls[ak > 2 ? 2 : ak];
    for (int s = 0; s < 2; s++) {
        const long l0 = s == 0 ? l00 : l01;
        const long kws = s == 0 ? kw0 : kw1;
        const long i0 = mulc(l0, amount, flags) >> 10;
        if (i0 == 0) {
            if (s == 0) {
                for (int j = 0; j < h; j++) {
                    long x = (x0 + (((long)j * k) >> 1)) % w;
                    if (x < 0) x += w;
                    lh[(long)j * w + x] = 0;
                }
            }
            continue;
        }
        atom_add(&cnt[5], i0);
        long i = i0;
        long hsum = 0;
        long xl = x0;
        for (int j = 0; j < h; j++) {
            long x = (x0 + (((long)j * k) >> 1)) % w;
            if (x < 0) x += w;
            xl = x;
            const long c = (long)j * w + x;
            if (rec_rows) atom_add(&lrows[(long)s * h + j], i);
            if (i < 0 || i >= LIM46) atomic_or(&flags[0], 32);
            const long aw = mulc((i * pl) >> 10, kws, flags) >> 10;
            i -= aw;
            long hv = aw;
            const long t = has_cover ? tot[s * cn + c] : 0;
            if (t >= 65536) atomic_or(&flags[0], 64);
            if (t != 0 && i != 0) {
                const long jj = (i * pl) >> 10;
                const long d = 1024 + ((t * pl) >> 10);
                const long loss = mulc(jj, t, flags) / d;
                long taken = 0;
                for (uint q = start[c]; q < start[c + 1]; q++) {
                    const uint it = items[q];
                    const long p = it & 0x7fffffffu;
                    const long u = mulc(jj, ocap[(long)s * n + p], flags) / d;
                    atom_add(&lacc[2 * p + (it >> 31)], u);
                    taken += u;
                }
                hv = aw + loss - taken;
                i -= loss;
            }
            hsum += hv;
            if (s == 0) lh[c] = hv;
            else lh[c] += hv;
        }
        lh[(long)(h - 1) * w + xl] += i;
        hsum += i;
        atom_add(&cnt[7], hsum);
    }
}

/* One work item for each piece: what it captured in the step by each half, the income (half of
   it) and the other half as heat in the cell of its centre. */
__kernel void light_pieces(__global long* lacc, __global long* lf, __global long* lb, __global long* income,
                           __global const long* px, __global const long* py, __global long* lh,
                           __global long* cnt, const int w, const int h, const int n, __global const uint* alive)
{
    const int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    const long f = lacc[2 * i], b = lacc[2 * i + 1];
    lacc[2 * i] = 0;
    lacc[2 * i + 1] = 0;
    lf[i] = f;
    lb[i] = b;
    const long u = f + b;
    const long use = u >> 1;
    income[i] = use;
    const long cx0 = (px[i] >> 16) % w;
    const long cx = cx0 < 0 ? cx0 + w : cx0;
    long cy = py[i] >> 16;
    if (cy < 0) cy = 0;
    if (cy > h - 1) cy = h - 1;
    atom_add(&lh[cy * w + cx], u - use);
    atom_add(&cnt[7], u - use);
}

/* One work item for each cell: the heat made by light is added to the new amounts. */
__kernel void light_add(__global long* nw, __global const long* lh, __global int* flags, const long cn)
{
    const long c = get_global_id(0);
    if (c >= cn) return;
    const long v = nw[7 * cn + c] + lh[c];
    nw[7 * cn + c] = v;
    if (v >= LIM46) atomic_or(&flags[0], 1);
}
