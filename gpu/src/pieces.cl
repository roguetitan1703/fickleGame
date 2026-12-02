/* E010: law L2 (pieces of matter in water) on the card. Integers only, no floating point.
   Same operations, same order, as engine/src/pieces.rs; division rounds toward zero as in C.
   Each piece (one work item) reads the old values of the pieces near it and writes its own
   new values. Bins are rebuilt from the old positions at the start of every step. */

#define ONE 1024L
#define MM  4096L

#define MAXN 64      /* neighbours of one piece inside reach; more sets the error flag */

/* flags[0]: bit 0 = a bin overflowed, bit 1 = a piece had more than MAXN neighbours in reach.
   stats[0] = moves cut short, stats[1] = pairs with coincident centres (ordered),
   stats[2] = products that would not fit in 64 bits. */

long labs_(long v) { return v < 0 ? -v : v; }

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

ulong isqrt64(ulong v)
{
    if (v < 2) return v;
    int bits = 64 - (int)clz(v);
    ulong x = 1UL << ((bits + 1) / 2);
    for (;;) {
        ulong y = (x + v / x) / 2;
        if (y >= x) return x;
        x = y;
    }
}

ulong isqrt64_nd(ulong v)   /* timing probe only: division by x replaced by a shift */
{
    if (v < 2) return v;
    int bits = 64 - (int)clz(v);
    ulong x = 1UL << ((bits + 1) / 2);
    for (;;) {
        ulong y = (x + (v >> 10)) / 2;
        if (y >= x) return x;
        x = y;
    }
}

int bin_of(long x, long y, long bw, long bh, int nx, int ny)
{
    long bx = x / bw;
    if (bx > nx - 1) bx = nx - 1;
    long by = y / bh;
    if (y % bh < 0) by -= 1;          /* floor division */
    if (by < 0) by = 0;
    if (by > ny - 1) by = ny - 1;
    return (int)(by * nx + bx);
}

__kernel void clear_bins(__global uint* counts, const int nbins)
{
    int c = get_global_id(0);
    if (c < nbins) counts[c] = 0;
}

__kernel void fill_bins(__global const long* px, __global const long* py,
                        __global uint* counts, __global uint* items, __global int* flags,
                        const long bw, const long bh, const int nx, const int ny,
                        const int cap, const int n)
{
    int i = get_global_id(0);
    if (i >= n) return;
    int c = bin_of(px[i], py[i], bw, bh, nx, ny);
    uint slot = atomic_inc(&counts[c]);
    if (slot < (uint)cap) items[(long)c * cap + slot] = (uint)i;
    else atomic_or(&flags[0], 1);
}

long mul_div_checked(long n, long dx, long d, __global uint* stats)
{
    long hi = mul_hi(n, dx);
    long lo = n * dx;
    if (hi != (lo >> 63)) atomic_inc(&stats[2]);   /* would not fit in 64 bits; run not valid */
    return lo / d;
}

__kernel void step_pieces(__global const long* px, __global const long* py,
                          __global const long* pux, __global const long* puy,
                          __global const long* pqx, __global const long* pqy,
                          __global const long* pr, __global const long* pw, __global const long* ps,
                          __global const long* pn,
                          __global long* nx_, __global long* ny_,
                          __global long* nux, __global long* nuy,
                          __global long* nqx, __global long* nqy,
                          __global const uint* counts, __global const uint* items,
                          __global int* flags, __global uint* stats,
                          const long wp, const long yf, const ulong seed, const ulong step,
                          const long kfac, const long bw, const long bh, const int gnx, const int gny,
                          const int cap, const int n)
{
    const int i = get_global_id(0);
    if (i >= n) return;
    const long ax = px[i], ay = py[i], ar = pr[i], as_ = ps[i];
    const ulong an = (ulong)pn[i];

    long cbuf[MAXN];
    int jbuf[MAXN];
    int nb = 0;
    long fx = 0, fy = 0, cov = 0;
    uint coinc = 0;
#ifdef P_GATHER
    long gs = 0;
#endif
#ifdef P_COUNT
    int c_ex = 0, c_bx = 0, c_rc = 0;
#endif

    /* cell of the piece and the cells to look in: x neighbours deduplicated, y clamped */
    const int cell = bin_of(ax, ay, bw, bh, gnx, gny);
    const int bx = cell % gnx;
    const int by = cell / gnx;
    int xs[3];
    int nxs = 0;
    for (int t = 0; t < 3; t++) {
        int c = (gnx + bx - 1 + t) % gnx;
        bool seen = false;
        for (int q = 0; q < nxs; q++) if (xs[q] == c) seen = true;
        if (!seen) xs[nxs++] = c;
    }
    int y0 = by > 0 ? by - 1 : 0;
    int y1 = by + 1 < gny ? by + 1 : gny - 1;
    const long hwp = wp / 2;

    for (int yy = y0; yy <= y1; yy++) {
        for (int q = 0; q < nxs; q++) {
            const int c = yy * gnx + xs[q];
            uint cnt = counts[c];
            if (cnt > (uint)cap) cnt = (uint)cap;
            for (uint k = 0; k < cnt; k++) {
                const int j = (int)items[(long)c * cap + k];
                if (j == i) continue;
#ifdef P_GATHER
                gs += px[j] + py[j] + pr[j] + ps[j] + pux[j] + puy[j];
                continue;
#endif
#ifdef P_COUNT
                c_ex++;
#endif
                const long bxp = px[j], byp = py[j], br = pr[j];
                long dx = bxp - ax;
                if (dx > hwp) dx -= wp;
                else if (dx < -hwp) dx += wp;
                const long dy = byp - ay;
                const long rsum = ar + br;
                const long h = (ar < br ? ar : br) / 4;
                if (labs_(dx) > rsum + h || labs_(dy) > rsum + h) continue;
#ifdef P_COUNT
                c_bx++;
#endif
#if defined(P_NOROOT)
                const long d = labs_(dx) > labs_(dy) ? labs_(dx) : labs_(dy);
#elif defined(P_NODIV)
                const long d = (long)isqrt64_nd((ulong)(dx * dx + dy * dy));
#else
                const long d = (long)isqrt64((ulong)(dx * dx + dy * dy));
#endif
                const long g = d - rsum;
                if (g >= h) continue;
#ifdef P_COUNT
                c_rc++;
#endif
                const long t = (g <= 0) ? h : h - g;
#ifdef P_NODIV
                const long cc = (ONE * br * t) >> 12;
#else
                const long cc = (ONE * br * t) / (3 * rsum * h);
#endif
                if (g < 0) {
                    const long o = -g;
#ifdef P_NODIV
                    const long rr = (ar * br) >> 12;
#else
                    const long rr = (ar * br) / rsum;
#endif
                    const long kk = (kfac * rr) / MM;
#ifdef P_NODIV
                    const long sij = (2 * as_ * ps[j]) >> 11;
#else
                    const long sij = (2 * as_ * ps[j]) / (as_ + ps[j]);
#endif
                    const long nn = (sij * kk * o) / ONE;
                    if (d > 0) {
#ifdef P_NODIV
                        fx += -((nn * dx) >> 10);
                        fy += -((nn * dy) >> 10);
#else
                        fx += -mul_div_checked(nn, dx, d, stats);
                        fy += -mul_div_checked(nn, dy, d, stats);
#endif
                    } else {
                        coinc++;
                        const ulong bn = (ulong)pn[j];
                        const ulong lo = an < bn ? an : bn;
                        const ulong hi = an < bn ? bn : an;
                        const ulong bit = rnd4(seed, step, lo, hi) & 1UL;
                        const long on_higher = (bit == 1UL) ? nn : -nn;
                        fx += (an < bn) ? -on_higher : on_higher;
                    }
                }
                cov += cc;
                if (nb < MAXN) { cbuf[nb] = cc; jbuf[nb] = j; nb++; }
                else atomic_or(&flags[0], 2);
            }
        }
    }

#ifdef P_GATHER
    nx_[i] = ax; ny_[i] = ay; nux[i] = gs; nuy[i] = 0; nqx[i] = pqx[i]; nqy[i] = pqy[i];
    return;
#endif
    /* floor and surface */
    {
        const long k = (kfac * ar) / MM;
        long o = ay + ar - yf;
        if (o > 0) {
            const long nn = (as_ * k * o) / ONE;
            fy -= nn;
        }
        o = ar - ay;
        if (o > 0) {
            const long nn = (as_ * k * o) / ONE;
            fy += nn;
        }
    }
    fy += pw[i];

    const long den = ONE * ar;
    long sx = 0, sy = 0;
    for (int m = 0; m < nb; m++) {
        long c = cbuf[m];
#ifdef P_NODIV
        if (cov > ONE) c = (c * ONE) >> 10;
#else
        if (cov > ONE) c = (c * ONE) / cov;
#endif
        const int j = jbuf[m];
        sx += c * pux[j];
        sy += c * puy[j];
    }
    const long numx = fx * MM + ar * sx + pqx[i];
    const long numy = fy * MM + ar * sy + pqy[i];
#ifdef P_NODIV
    long ddx = numx >> 20;
    long ddy = numy >> 20;
#else
    long ddx = numx / den;
    long ddy = numy / den;
#endif
    long qx = numx - ddx * den;
    long qy = numy - ddy * den;
    const long capm = ar / 8;
    uint cut = 0;
    if (labs_(ddx) > capm) { ddx = ddx > 0 ? capm : -capm; qx = 0; cut++; }
    if (labs_(ddy) > capm) { ddy = ddy > 0 ? capm : -capm; qy = 0; cut++; }
    long nxv = (ax + ddx) % wp;
    if (nxv < 0) nxv += wp;
    nx_[i] = nxv;
    ny_[i] = ay + ddy;
    nux[i] = ddx;
    nuy[i] = ddy;
    nqx[i] = qx;
    nqy[i] = qy;
#ifdef P_COUNT
    atomic_add(&flags[1], c_ex); atomic_add(&flags[2], c_bx); atomic_add(&flags[3], c_rc);
#endif
    if (cut) atomic_add(&stats[0], cut);
    if (coinc) atomic_add(&stats[1], coinc);
}
