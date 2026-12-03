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

/* Part (a): oxidation by itself, one work item for each cell. Reads the old amounts, adds to the
   new ones (which hold the result of spreading and exchange). */
__kernel void chem_cells(__global const long* old, __global long* nw, __global const long* kself,
                         __global int* flags, const long cn)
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
                          const ulong seed, const ulong step)
{
    const int i = get_global_id(0);
    if (i >= n) return;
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
        dec[k] = min(q, b[k] >> 3);
    }
    const long cap = mulc(b[1], kti, flags) >> 10;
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
                     const int w, const int h, const int n, const long cn)
{
    const int i = get_global_id(0);
    if (i >= n) return;
    const long b0 = built[i], b1 = built[(long)n + i], b2 = built[2L * n + i];
    const long tot = b0 + b1 + b2;
    long e = en[i];
    long kdv = 0;
    if (tot != 0) {
        long cat = mulc(b1, 1024L, flags) / tot;
        if (cat < 32) cat = 32;
        const long base = (768L * cat) >> 10;
        const long top = mulc(STORE, tot, flags);
        const long lack = top - min(e, top);
        kdv = mulc(base, lack, flags) / top;
    }
    long leak = 0;
    if (e > 0) {
        leak = e >> 12;
        if (leak < 1) leak = 1;
    }
    e -= leak;
    kd[i] = kdv;
    en[i] = e;
    const long cx0 = (px[i] >> 16) % w;
    const long cx = cx0 < 0 ? cx0 + w : cx0;
    long cy = py[i] >> 16;
    if (cy < 0) cy = 0;
    if (cy > h - 1) cy = h - 1;
    const long cell = cy * w + cx;
    long before = atom_add(&nw[HEATS * cn + cell], leak);
    if (before + leak >= LIM46) atomic_or(&flags[0], 1);
}
