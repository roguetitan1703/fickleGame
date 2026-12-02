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
                       const int n, const long cn)
{
    const int i = get_global_id(0);
    const int s = get_global_id(1);
    const long r = pr[i];
    const long m = pin[(long)s * n + i];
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
    pout[(long)s * n + i] = nm;
    if (hc) atom_add(&cnt[0], hc);
    if (hp) atom_add(&cnt[1], hp);
}
