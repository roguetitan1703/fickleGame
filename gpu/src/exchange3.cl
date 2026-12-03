/* ---- exchange without atomic adds into cells (E014, step 3 of the cheaper exchange) ----
   The places are sorted by cell once, while the pieces do not move (a counting sort on the card:
   `start[c]` is the first rank of the places of cell c, `sorted[rank]` is piece * 8 + place,
   `rank[place * ... ]` is the inverse). Then, every step:
     exch_a3: one work item for each (species, place in rank order): the amount f of the place
              (the same arithmetic as exchange), written to fbuf[rank * ks + s];
     exch_c3: one work item for each (species, piece): the pool gains the sum of its eight places;
     exch_b3: one work item for each cell: the cell loses the sum of f over its places.
   Appended to water.cl. */

__kernel void scan1(__global const uint* count, __global uint* csum, const long cn)
{
    const long t = get_global_id(0);
    const long lo = t * 1024;
    if (lo >= cn) return;
    long hi = lo + 1024;
    if (hi > cn) hi = cn;
    uint a = 0;
    for (long c = lo; c < hi; c++) a += count[c];
    csum[t] = a;
}

__kernel void scan2(__global uint* csum, const int nch)
{
    if (get_global_id(0) != 0) return;
    uint a = 0;
    for (int t = 0; t < nch; t++) {
        uint v = csum[t];
        csum[t] = a;
        a += v;
    }
    csum[nch] = a;
}

__kernel void scan3(__global const uint* count, __global const uint* csum, __global uint* start,
                    const long cn, const int nch)
{
    const long t = get_global_id(0);
    if (t == 0) start[cn] = csum[nch];
    const long lo = t * 1024;
    if (lo >= cn) return;
    long hi = lo + 1024;
    if (hi > cn) hi = cn;
    uint a = csum[t];
    for (long c = lo; c < hi; c++) {
        start[c] = a;
        a += count[c];
    }
}

/* One work item for each place (i, q): its rank among all places, ordered by cell. */
__kernel void sort_fill(__global const int* cellof, __global const uint* start, __global uint* fillptr,
                        __global uint* sorted, __global int* rank, const int n)
{
    const int i = get_global_id(0);
    const int q = get_global_id(1);
    const long pl = (long)q * n + i;
    const int cell = cellof[pl];
    if (cell < 0) { rank[pl] = -1; return; }
    const uint pos = start[cell] + atomic_inc(&fillptr[cell]);
    sorted[pos] = (uint)i * 8u + (uint)q;
    rank[pl] = (int)pos;
}

__kernel void exch_a3(__global const long* old, __global const long* pin, __global long* fbuf,
                      __global const uint* start, __global const uint* sorted,
                      __global const int* cellof, __global const uint* count,
                      __global const long* pr, __global const long* ppf, __global const long* ppb,
                      __global const long* eas, __global int* flags, __global long* cnt,
                      const int n, const int ks, const long cn)
{
    const int s = get_global_id(0);
    const long r = get_global_id(1);
    if (r >= (long)start[cn]) return;
    const uint pq = sorted[r];
    const int i = (int)(pq >> 3);
    const int q = (int)(pq & 7u);
    const int cell = cellof[(long)q * n + i];
    const long rr = pr[i];
    const long m = pin[(long)i * ks + s];
    const long vk = (rr * rr * 201) >> 28;
    const long u = (m * ONE) / vk;
    const long p = PCA[q] > 0 ? ppf[i] : ppb[i];
    const long k16 = (((p * rr * 201) >> 24) * eas[s]) >> 10;
    const long oc = old[(long)s * cn + cell];
    const long d = oc - u;
    const long ad = d < 0 ? -d : d;
    if (mul_hi(k16, ad) != 0 || (k16 * ad) < 0) atomic_or(&flags[0], 4);
    long f = (k16 * d) / 65536;
    if (f > 0) {
        const uint cnum = count[cell];
        const int sh = 2 + (32 - (int)clz(cnum - 1u));
        const long lim = oc >> sh;
        if (f > lim) { f = lim; atom_add(&cnt[0], 1L); }
    } else if (f < 0) {
        const long lim = m >> 4;
        if (-f > lim) { f = -lim; atom_add(&cnt[1], 1L); }
    }
    fbuf[r * ks + s] = f;
}

__kernel void exch_c3(__global const long* fbuf, __global const long* pin, __global long* pout,
                      __global const int* rank, __global int* flags, const int n, const int ks)
{
    const int s = get_global_id(0);
    const int i = get_global_id(1);
    const long m = pin[(long)i * ks + s];
    long gain = 0;
    for (int q = 0; q < 8; q++) {
        int rk = rank[(long)q * n + i];
        if (rk >= 0) gain += fbuf[(long)rk * ks + s];
    }
    const long nm = m + gain;
    if (nm < 0 || nm > POOLMAX) atomic_or(&flags[0], 2);
    pout[(long)i * ks + s] = nm;
}

__kernel void exch_b3(__global long* nw, __global const long* fbuf, __global const uint* start,
                      __global int* flags, const int ks, const long cn)
{
    const long c = get_global_id(0);
    if (c >= cn) return;
    const uint lo = start[c], hi = start[c + 1];
    if (lo == hi) return;
    long acc[16];
    for (int s = 0; s < 16; s++) acc[s] = 0;
    for (uint r = lo; r < hi; r++)
        for (int s = 0; s < ks; s++) acc[s] += fbuf[(long)r * ks + s];
    for (int s = 0; s < ks; s++) {
        long v = nw[(long)s * cn + c] - acc[s];
        nw[(long)s * cn + c] = v;
        if (v < 0 || v > LIM46) atomic_or(&flags[0], 1);
    }
}
