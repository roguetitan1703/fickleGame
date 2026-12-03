/* ---- law L2 (pieces of matter in water) inside the whole step (E014 stage C) ----
   The arithmetic of gpu/src/pieces.cl (E010) and engine/src/pieces.rs, operation for operation,
   with the turning step of law L3 for a piece that has no bond (no torque): the axis is brought
   back to a unit vector, which changes it when it was not exactly one. Bonds are not on the card.
   Appended after chem.cl (rnd4 is there). Bins are rebuilt from the positions at the start of
   every step; each piece reads the old values of the pieces near it and writes its own new ones.
   flags[0]: bit 8 (256) = a bin held more than cap pieces; bit 9 (512) = a piece had more than
   MAXN neighbours in reach; bit 10 (1024) = a product n * dx would not fit in 64 bits;
   bit 11 (2048) = the axis of a piece was the zero vector.
   cnt[8] = moves cut short, cnt[9] = ordered pairs with coincident centres. */

#define MAXN 64
#define MM 4096L

long labs_m(long v) { return v < 0 ? -v : v; }

ulong isqrt_m(ulong v)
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

int mbin_of(long x, long y, long bw, long bh, int nx, int ny)
{
    long bx = x / bw;
    if (bx > nx - 1) bx = nx - 1;
    long by = y / bh;
    if (y % bh < 0) by -= 1;
    if (by < 0) by = 0;
    if (by > ny - 1) by = ny - 1;
    return (int)(by * nx + bx);
}

/* geo[0..3] = bins across, bins down, width of a bin, height of a bin (made once, or each step
   by mv_geo when the radii change) */
__kernel void mv_clear(__global uint* counts, __global const long* geo)
{
    long c = get_global_id(0);
    if (c < geo[0] * geo[1]) counts[c] = 0;
}

__kernel void mv_fill(__global const long* px, __global const long* py,
                      __global uint* counts, __global uint* items, __global int* flags,
                      __global const long* geo, const int cap, const int n, __global const uint* alive)
{
    int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    int c = mbin_of(px[i], py[i], geo[2], geo[3], (int)geo[0], (int)geo[1]);
    uint slot = atomic_inc(&counts[c]);
    if (slot < (uint)cap) items[(long)c * cap + slot] = (uint)i;
    else atomic_or(&flags[0], 256);
}

long mv_muldiv(long n, long dx, long d, __global int* flags)
{
    long hi = mul_hi(n, dx);
    long lo = n * dx;
    if (hi != (lo >> 63)) atomic_or(&flags[0], 1024);
    return lo / d;
}

__kernel void mv_step(__global const long* px, __global const long* py,
                      __global const long* pux, __global const long* puy,
                      __global const long* pqx, __global const long* pqy, __global const long* pqt,
                      __global const long* pax, __global const long* pay,
                      __global const long* pr, __global const long* pw, __global const long* ps,
                      __global const long* pn,
                      __global long* nx_, __global long* ny_,
                      __global long* nux, __global long* nuy,
                      __global long* nqx, __global long* nqy, __global long* nqt,
                      __global long* nax, __global long* nay,
                      __global const uint* counts, __global const uint* items,
                      __global int* flags, __global long* cnt,
                      const long wp, const long yf, const ulong seed, const ulong step,
                      const long kfac, __global const long* geo,
                      const int cap, const int n, __global const uint* alive,
                      __global const int* fu, __global const int* fv,
                      const int cw_, const int ch_, const int wsh, const int wuse)
{
    const int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    const int gnx = (int)geo[0], gny = (int)geo[1];
    const long bw = geo[2], bh = geo[3];
    const long ax = px[i], ay = py[i], ar = pr[i], as_ = ps[i];
    const ulong an = (ulong)pn[i];

    long cbuf[MAXN];
    int jbuf[MAXN];
    int nb = 0;
    long fx = 0, fy = 0, cov = 0;
    long coinc = 0;

    const int cell = mbin_of(ax, ay, bw, bh, gnx, gny);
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
            uint cn_ = counts[c];
            if (cn_ > (uint)cap) cn_ = (uint)cap;
            for (uint k = 0; k < cn_; k++) {
                const int j = (int)items[(long)c * cap + k];
                if (j == i) continue;
                const long bxp = px[j], byp = py[j], br = pr[j];
                long dx = bxp - ax;
                if (dx > hwp) dx -= wp;
                else if (dx < -hwp) dx += wp;
                const long dy = byp - ay;
                const long rsum = ar + br;
                const long h = (ar < br ? ar : br) / 4;
                if (labs_m(dx) > rsum + h || labs_m(dy) > rsum + h) continue;
                const long d = (long)isqrt_m((ulong)(dx * dx + dy * dy));
                const long g = d - rsum;
                if (g >= h) continue;
                const long t = (g <= 0) ? h : h - g;
                const long cc = (ONE * br * t) / (3 * rsum * h);
                if (g < 0) {
                    const long o = -g;
                    const long rr = (ar * br) / rsum;
                    const long kk = (kfac * rr) / MM;
                    const long sij = (2 * as_ * ps[j]) / (as_ + ps[j]);
                    const long nn = (sij * kk * o) / ONE;
                    if (d > 0) {
                        fx += -mv_muldiv(nn, dx, d, flags);
                        fy += -mv_muldiv(nn, dy, d, flags);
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
                else atomic_or(&flags[0], 512);
            }
        }
    }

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
    long sx = 0, sy = 0, csum = 0;
    for (int m = 0; m < nb; m++) {
        long c = cbuf[m];
        if (cov > ONE) c = (c * ONE) / cov;
        csum += c;
        const int j = jbuf[m];
        sx += c * pux[j];
        sy += c * puy[j];
    }
    /* law L11 part (b): the uncovered share of the surroundings moves with the water round it */
    long wx = 0, wy = 0;
    if (wuse) circ_water(fu, fv, cw_, ch_, wsh, ax, ay, &wx, &wy);
    const long numx = fx * MM + ar * sx + ar * (ONE - csum) * wx + pqx[i];
    const long numy = fy * MM + ar * sy + ar * (ONE - csum) * wy + pqy[i];
    long ddx = numx / den;
    long ddy = numy / den;
    long qx = numx - ddx * den;
    long qy = numy - ddy * den;
    const long capm = ar / 8;
    long cut = 0;
    if (labs_m(ddx) > capm) { ddx = ddx > 0 ? capm : -capm; qx = 0; cut++; }
    if (labs_m(ddy) > capm) { ddy = ddy > 0 ? capm : -capm; qy = 0; cut++; }
    /* turning (law L3) without bonds: no torque */
    const long QQ = 1L << 30;
    long axn = pax[i], ayn = pay[i], qtn = pqt[i];
    if (qtn != 0 || axn != QQ || ayn != 0) {
        const long numt = qtn;
        long st = numt / den;
        qtn = numt - st * den;
        if (labs_m(st) > capm) { st = st > 0 ? capm : -capm; qtn = 0; cut++; }
        const long wq = (st * QQ) / ar;
        const long tx = axn - (ayn * wq) / QQ;
        const long ty = ayn + (axn * wq) / QQ;
        long nn = (long)isqrt_m((ulong)(tx * tx + ty * ty));
        if (nn == 0) { atomic_or(&flags[0], 2048); nn = 1; }
        axn = (tx * QQ) / nn;
        ayn = (ty * QQ) / nn;
    }
    long nxv = (ax + ddx) % wp;
    if (nxv < 0) nxv += wp;
    nx_[i] = nxv;
    ny_[i] = ay + ddy;
    nux[i] = ddx;
    nuy[i] = ddy;
    nqx[i] = qx;
    nqy[i] = qy;
    nqt[i] = qtn;
    nax[i] = axn;
    nay[i] = ayn;
    if (cut) atom_add(&cnt[8], cut);
    if (coinc) atom_add(&cnt[9], coinc);
}
