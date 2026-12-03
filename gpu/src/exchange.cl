/* Exchange (law L4 part b), one work item for each (piece, species). Reads the old amounts `old`
   and the pool `pin`, takes from the cells of `nw` (already holding the result of spreading) with
   atomic adds, and writes the new pool of the piece to `pout` (the same buffer as `pin` is
   allowed). The P_ switches are for the timing probes of `fg water-parts` only (their results are
   never checked); none is defined in the true kernel. Appended to water.cl. */
__kernel void exchange(__global const long* old, __global long* nw, __global const long* pin,
                       __global long* pout,
                       __global const int* cellof, __global const uint* count,
                       __global const long* pr, __global const long* ppf, __global const long* ppb,
                       __global const long* eas, __global int* flags, __global long* cnt,
                       __global const int* act, const int n, const int ks, const long cn)
{
    const int i = get_global_id(0);
    const int s = act[get_global_id(1)];
    const long r = pr[i];
    const long m = pin[(long)i * ks + s];
    const long vk = (r * r * 201) >> 28;
#ifdef P_NODIV
    const long u = (m * ONE) >> 14;
#else
    const long u = (m * ONE) / vk;
#endif
    const long ease = eas[s];
    const long base = (long)s * cn;
    long gain = 0, hc = 0, hp = 0;
    for (int q = 0; q < 8; q++) {
        int cell = cellof[(long)q * n + i];
        if (cell < 0) continue;
        long p = PCA[q] > 0 ? ppf[i] : ppb[i];
        long k16 = (((p * r * 201) >> 24) * ease) >> 10;
#ifdef P_NOREAD
        long oc = (long)cell * 1000;
#else
        long oc = old[base + cell];
#endif
        long d = oc - u;
        long ad = d < 0 ? -d : d;
        if (mul_hi(k16, ad) != 0 || (k16 * ad) < 0) atomic_or(&flags[0], 4);
#ifdef P_NODIV
        long f = (k16 * d) >> 16;
#else
        long f = (k16 * d) / 65536;
#endif
        if (f > 0) {
#ifdef P_NOCOUNT
            int sh = 2;
#else
            uint cnum = count[cell];
            int sh = 2 + (32 - (int)clz(cnum - 1u));
#endif
            long lim = oc >> sh;
            if (f > lim) { f = lim; hc++; }
        } else if (f < 0) {
            long lim = m >> 4;
            if (-f > lim) { f = -lim; hp++; }
        }
#ifdef P_NOATOM
        gain += f;
#else
        long before = atom_sub(&nw[base + cell], f);
        long after = before - f;
        if (after < 0 || after > LIM46) atomic_or(&flags[0], 1);
        gain += f;
#endif
    }
    long nm = m + gain;
    if (nm < 0 || nm > POOLMAX) atomic_or(&flags[0], 2);
    pout[(long)i * ks + s] = nm;
    if (hc) atom_add(&cnt[0], hc);
    if (hp) atom_add(&cnt[1], hp);
}

/* ---- exchange with a buffer of what the cells lose and gain (E014, cheaper exchange) ----
   Same arithmetic. Work items are (species, piece) with the species fastest, so the work items of
   one place write the amounts of one cell side by side: `dl` is laid out by cell, then species
   (`dl[cell * ks + s]`), and holds the sum of -f over the places of the cell. With use_cc the
   old amount is read from `cc`, a copy of the old amounts laid out the same way. */
__kernel void exchange_dl(__global const long* old, __global const long* cc, const int use_cc,
                          __global long* dl, __global const long* pin, __global long* pout,
                          __global const int* cellof, __global const uint* count,
                          __global const long* pr, __global const long* ppf, __global const long* ppb,
                          __global const long* eas, __global int* flags, __global long* cnt,
                          __global const int* act, const int na,
                          const int n, const int ks, const long cn, __global const uint* alive)
{
    const int a = get_global_id(0);
    const int s = act[a];
    const int i = get_global_id(1);
    if (!alive[i]) return;
    const long r = pr[i];
    const long m = pin[(long)i * ks + s];
    const long vk = (r * r * 201) >> 28;
    const long u = (m * ONE) / vk;
    const long ease = eas[s];
    long gain = 0, hc = 0, hp = 0;
    for (int q = 0; q < 8; q++) {
        int cell = cellof[(long)q * n + i];
        if (cell < 0) continue;
        long p = PCA[q] > 0 ? ppf[i] : ppb[i];
        long k16 = (((p * r * 201) >> 24) * ease) >> 10;
        long oc = use_cc ? cc[(long)cell * na + a] : old[(long)s * cn + cell];
        long d = oc - u;
        long ad = d < 0 ? -d : d;
        if (mul_hi(k16, ad) != 0 || (k16 * ad) < 0) atomic_or(&flags[0], 4);
        long f = (k16 * d) / 65536;
        if (f > 0) {
            uint cnum = count[cell];
            int sh = 2 + (32 - (int)clz(cnum - 1u));
            long lim = oc >> sh;
            if (f > lim) { f = lim; hc++; }
        } else if (f < 0) {
            long lim = m >> 4;
            if (-f > lim) { f = -lim; hp++; }
        }
        atom_sub(&dl[(long)cell * na + a], f);
        gain += f;
    }
    long nm = m + gain;
    if (nm < 0 || nm > POOLMAX) atomic_or(&flags[0], 2);
    pout[(long)i * ks + s] = nm;
    if (hc) atom_add(&cnt[0], hc);
    if (hp) atom_add(&cnt[1], hp);
}

/* The copy of the old amounts by cell, then active species (`act`, na of them): a work group of 64
   cells reads 64 amounts of each species (consecutive, so reads are in full lines), and writes its
   block of the copy in order. `tile` holds na * 64 amounts. */
__kernel void cell_copy(__global const long* old, __global long* cc, __local long* tile,
                        __global const int* act, const int na, const long cn)
{
    const int lid = get_local_id(0);
    const long c0 = (long)get_group_id(0) * 64;
    for (int a = 0; a < na; a++) {
        long c = c0 + lid;
        tile[a * 64 + lid] = c < cn ? old[(long)act[a] * cn + c] : 0;
    }
    barrier(CLK_LOCAL_MEM_FENCE);
    const int total = na * 64;
    for (int j = lid; j < total; j += 64) {
        long c = c0 + j / na;
        if (c < cn) cc[c0 * na + j] = tile[(j % na) * 64 + j / na];
    }
}

/* Add what each cell lost and gained to its amounts, and clear the buffer. A work group of 64 cells
   reads its block of the buffer in order (into `tile`, na * 64 amounts), clears it, and each work
   item then adds the amounts of its cell to the arrays of the active species. */
__kernel void apply_dl(__global long* nw, __global long* dl, __local long* tile,
                       __global const int* act, __global int* flags, const int na, const long cn)
{
    const int lid = get_local_id(0);
    const long c0 = (long)get_group_id(0) * 64;
    const int total = na * 64;
    const long lim = cn * na;
    for (int j = lid; j < total; j += 64) {
        long dv = (c0 * na + j < lim) ? dl[c0 * na + j] : 0;
        tile[j] = dv;
        if (dv != 0) dl[c0 * na + j] = 0;
    }
    barrier(CLK_LOCAL_MEM_FENCE);
    const long c = c0 + lid;
    if (c >= cn) return;
    for (int a = 0; a < na; a++) {
        long dv = tile[lid * na + a];
        if (dv != 0) {
            const long idx = (long)act[a] * cn + c;
            long v = nw[idx] + dv;
            nw[idx] = v;
            if (v < 0 || v > LIM46) atomic_or(&flags[0], 1);
        }
    }
}
