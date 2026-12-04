/* ---- law L3 (bonds) inside the whole step (E014 stage F) ----
   The arithmetic of engine/src/pieces.rs (try_form, bond_effect, the turning in update_piece) and of
   engine/src/divide.rs (what law L10 does to bonds), operation for operation. Appended after life.cl.

   Each piece (slot) holds its own copy of each of its bonds, in `bl` places (a marked constant of the
   host, 16 to start with). A bond's forming, force and breaking are functions of its two pieces at the
   start of the step, so both ends compute the same thing and no kernel writes into another piece's
   places. Two sets of lists, current and next, are swapped each step.

   bd[(slot * bl + k) * BF + f]: f 0..7 the four numbers (pi, qi, pj, qj) of each of the two places;
   f 8 = lower slot | higher slot << 28 | (front of the lower) << 56 | (front of the higher) << 57.
   bc[slot] = the number of bonds the slot holds. The lower slot is the lower number, which is the
   engine's lower place (the pieces of the engine are in the order of their numbers).

   flags[0]: bit 14 (16384) = a piece would hold more than `bl` bonds (cnt[18] holds (step + 1) << 28 |
   slot of the first); flags[1] = the greatest number of bonds any piece held.
   cnt[15] = bonds formed, cnt[16] = bonds broken (each counted by its lower piece).

   For law L10: dvr[f * n + slot] of a piece that divided in this step: 0 step + 1, 1 radius of the
   front daughter, 2 of the back daughter, 3 and 4 the shift of the front daughter, 5 and 6 of the back
   daughter, 7 the slot of the back daughter; dpar[f * n + slot] of a back daughter: 0 step + 1,
   1 the slot of the parent; bstat[0] = step + 1 when a piece was removed or divided in this step. */

#define BF 9
/* neighbours in reach the bonded movement kernel holds for a piece (the kernel without bonds holds MAXN = 64;
   clumps held by bonds are denser) */
#define MAXNB 128
#define SUNIT_B (1L << 16)
#define BSCL (1L << 15)
#define WIDTHB 4L

/* the quotient of a 128-bit number by d (hi < d < 2^63) */
ulong udiv128(ulong hi, ulong lo, ulong d)
{
    ulong q = 0, r = hi;
    for (int i = 63; i >= 0; i--) {
        r = (r << 1) | ((lo >> i) & 1UL);
        if (r >= d) { r -= d; q |= (1UL << i); }
    }
    return q;
}

/* (n * m) / d, truncated toward zero, the product held in 128 bits; d > 0 */
long muldiv_w(long n, long m, long d)
{
    const int neg = ((n < 0) != (m < 0));
    const ulong un = n < 0 ? (ulong)(-n) : (ulong)n;
    const ulong um = m < 0 ? (ulong)(-m) : (ulong)m;
    const ulong hi = mul_hi(un, um), lo = un * um;
    const ulong q = hi == 0 ? lo / (ulong)d : udiv128(hi, lo, (ulong)d);
    return neg ? -(long)q : (long)q;
}

/* (n * m) / 2^45, truncated toward zero, the product held in 128 bits */
long mulshr45(long n, long m)
{
    const int neg = ((n < 0) != (m < 0));
    const ulong un = n < 0 ? (ulong)(-n) : (ulong)n;
    const ulong um = m < 0 ? (ulong)(-m) : (ulong)m;
    const ulong hi = mul_hi(un, um), lo = un * um;
    const ulong q = (hi << 19) | (lo >> 45);
    return neg ? -(long)q : (long)q;
}

/* the place (p, q) of a bond in the frame of a piece of radius r and axis (ax, ay), as a vector */
void b_lever(const long r, const long ax, const long ay, const long p, const long q, long* lx, long* ly)
{
    const long wx = p * ax - q * ay;
    const long wy = p * ay + q * ax;
    *lx = mulshr45(r, wx);
    *ly = mulshr45(r, wy);
}

/* a vector in the frame of a piece */
void b_inframe(const long r, const long ax, const long ay, const long lx, const long ly, long* p, long* q)
{
    *p = muldiv_w(lx * ax + ly * ay, BSCL, r * QS);
    *q = muldiv_w(ly * ax - lx * ay, BSCL, r * QS);
}

/* What the bond whose copy is b (nine numbers) does to piece `me`: 0 if it breaks, else 1 with the
   force and the torque on `me`. */
int b_effect(__global const long* b, const int me,
             __global const long* px, __global const long* py,
             __global const long* pax, __global const long* pay,
             __global const long* pr, __global const long* ps,
             __global const long* paf, __global const long* pab,
             const long wp, const long kfac, long* ofx, long* ofy, long* otq)
{
    const long pk = b[8];
    const int bi = (int)(pk & 0xFFFFFFFL);
    const int bj = (int)((pk >> 28) & 0xFFFFFFFL);
    const int fi = (int)((pk >> 56) & 1L);
    const int fj = (int)((pk >> 57) & 1L);
    const long ar = pr[bi], br = pr[bj];
    long dx = px[bj] - px[bi];
    const long hwp = wp / 2;
    if (dx > hwp) dx -= wp;
    else if (dx < -hwp) dx += wp;
    const long dy = py[bj] - py[bi];
    const long d = (long)isqrt_m((ulong)(dx * dx + dy * dy));
    const long rsum = ar + br;
    const long rr = (ar * br) / rsum;
    const long sa = ps[bi], sb = ps[bj];
    const long sij = (2 * sa * sb) / (sa + sb);
    const long kb = (sij * ((kfac * rr) / MM)) / (4 * ONE);
    const long ha = fi ? paf[bi] : pab[bi];
    const long hb = fj ? paf[bj] : pab[bj];
    const long sg = (ha < hb ? ha : hb) * SUNIT_B;
    const ulong sgs = ((ulong)sg * (ulong)sg) >> 2;
    long sfx = 0, sfy = 0, tqi = 0, tqj = 0;
    for (int k = 0; k < 2; k++) {
        long lix, liy, ljx, ljy;
        b_lever(ar, pax[bi], pay[bi], b[4 * k], b[4 * k + 1], &lix, &liy);
        b_lever(br, pax[bj], pay[bj], b[4 * k + 2], b[4 * k + 3], &ljx, &ljy);
        const long ex = dx + ljx - lix;
        const long ey = dy + ljy - liy;
        long enx = 0, eny = 0, en = 0;
        if (d > 0) {
            en = (ex * dx + ey * dy) / d;
            enx = muldiv_w(en, dx, d);
            eny = muldiv_w(en, dy, d);
        }
        const long etx = ex - enx;
        const long ety = ey - eny;
        if (en < 0) { enx = 0; eny = 0; }
        const long fx = kb * (enx + etx);
        const long fy = kb * (eny + ety);
        const ulong afx = fx < 0 ? (ulong)(-fx) : (ulong)fx;
        const ulong afy = fy < 0 ? (ulong)(-fy) : (ulong)fy;
        /* 4 (fx^2 + fy^2) > sg^2: above 2^31 in either, the left side is above 2^64, the right under 2^53 */
        if (afx > (1UL << 31) || afy > (1UL << 31)) return 0;
        if (afx * afx + afy * afy > sgs) return 0;
        sfx += fx;
        sfy += fy;
        tqi += lix * fy - liy * fx;
        tqj += ljx * (-fy) - ljy * (-fx);
    }
    if (me == bi) { *ofx = sfx; *ofy = sfy; *otq = tqi; }
    else { *ofx = -sfx; *ofy = -sfy; *otq = tqj; }
    return 1;
}

/* The places of a new bond for the pair (a lower, b higher) in contact: 1 if both facing halves have
   adhesion (then pl holds the eight numbers and *ffi, *ffj which halves). */
int b_form(const int a, const int b,
           __global const long* px, __global const long* py,
           __global const long* pax, __global const long* pay,
           __global const long* pr, __global const long* paf, __global const long* pab,
           const long wp, long* pl, int* ffi, int* ffj)
{
    const long ar = pr[a], br = pr[b];
    long dx = px[b] - px[a];
    const long hwp = wp / 2;
    if (dx > hwp) dx -= wp;
    else if (dx < -hwp) dx += wp;
    const long dy = py[b] - py[a];
    const long d = (long)isqrt_m((ulong)(dx * dx + dy * dy));
    const long aw = (ar < br ? ar : br) / WIDTHB;
    for (int k = 0; k < 2; k++) {
        const long sgn = k == 0 ? 1L : -1L;
        const long lix = (ar * dx - sgn * aw * dy) / d;
        const long liy = (ar * dy + sgn * aw * dx) / d;
        const long ljx = (-br * dx - sgn * aw * dy) / d;
        const long ljy = (-br * dy + sgn * aw * dx) / d;
        long pi, qi, pj, qj;
        b_inframe(ar, pax[a], pay[a], lix, liy, &pi, &qi);
        b_inframe(br, pax[b], pay[b], ljx, ljy, &pj, &qj);
        pl[4 * k] = pi; pl[4 * k + 1] = qi; pl[4 * k + 2] = pj; pl[4 * k + 3] = qj;
    }
    const long pmi = pl[0] + pl[4];
    const long pmj = pl[2] + pl[6];
    const long ha = pmi >= 0 ? paf[a] : pab[a];
    const long hb = pmj >= 0 ? paf[b] : pab[b];
    *ffi = pmi >= 0;
    *ffj = pmj >= 0;
    return (ha < hb ? ha : hb) > 0;
}

/* Law L2 with law L3: as mv_step, with the bonds. The piece reads its own list (bdc, bcc), writes its
   next list (bdn, bcn): the bonds that do not break, then the bonds that form. */
__kernel void mv_step_b(__global const long* px, __global const long* py,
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
                        const int cw_, const int ch_, const int wsh, const int wuse,
                        __global const long* paf, __global const long* pab,
                        __global const long* bdc, __global const uint* bcc,
                        __global long* bdn, __global uint* bcn, const int bl)
{
    const int i = get_global_id(0);
    if (i >= n) return;
    if (!alive[i]) { bcn[i] = 0; return; }
    const int gnx = (int)geo[0], gny = (int)geo[1];
    const long bw = geo[2], bh = geo[3];
    const long ax = px[i], ay = py[i], ar = pr[i], as_ = ps[i];
    const ulong an = (ulong)pn[i];
    const int adh_i = paf[i] > 0 || pab[i] > 0;
    const int nold = (int)bcc[i];
    __global const long* mine = bdc + (long)i * bl * BF;
    __global long* outl = bdn + (long)i * bl * BF;
    int nnew = 0;
    int over = 0;

    long cbuf[MAXNB];
    int jbuf[MAXNB];
    int nb = 0;
    long fx = 0, fy = 0, cov = 0, tq = 0;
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
                if (nb < MAXNB) { cbuf[nb] = cc; jbuf[nb] = j; nb++; }
                else atomic_or(&flags[0], 512);
                /* law L3: a new bond for a pair in contact whose facing halves both have adhesion, when the
                   two have none yet; the pair is worked from its lower piece, by both of its pieces */
                if (g <= 0 && d > 0 && adh_i && (paf[j] > 0 || pab[j] > 0)) {
                    int has = 0;
                    for (int m = 0; m < nold; m++) {
                        const long pk = mine[(long)m * BF + 8];
                        const int o0 = (int)(pk & 0xFFFFFFFL), o1 = (int)((pk >> 28) & 0xFFFFFFFL);
                        if ((o0 == i && o1 == j) || (o0 == j && o1 == i)) has = 1;
                    }
                    if (!has) {
                        const int lo = i < j ? i : j, hi = i < j ? j : i;
                        long pl[8];
                        int ffi, ffj;
                        if (b_form(lo, hi, px, py, pax, pay, pr, paf, pab, wp, pl, &ffi, &ffj)) {
                            if (nnew < bl) {
                                __global long* e = outl + (long)nnew * BF;
                                for (int f = 0; f < 8; f++) e[f] = pl[f];
                                e[8] = (long)lo | ((long)hi << 28) | ((long)ffi << 56) | ((long)ffj << 57);
                            } else over = 1;
                            nnew++;
                            if (i == lo) atom_add(&cnt[15], 1L);
                        }
                    }
                }
            }
        }
    }

    /* the bonds this piece holds: those that hold exert their force and torque, those that break exert
       nothing and are not kept */
    for (int m = 0; m < nold; m++) {
        __global const long* e = mine + (long)m * BF;
        long bfx, bfy, btq;
        if (b_effect(e, i, px, py, pax, pay, pr, ps, paf, pab, wp, kfac, &bfx, &bfy, &btq)) {
            fx += bfx;
            fy += bfy;
            tq += btq;
            if (nnew < bl) {
                __global long* o = outl + (long)nnew * BF;
                for (int f = 0; f < BF; f++) o[f] = e[f];
            } else over = 1;
            nnew++;
        } else {
            if ((int)(e[8] & 0xFFFFFFFL) == i) atom_add(&cnt[16], 1L);
        }
    }
    atomic_max(&flags[1], nnew);
    if (over) {
        atomic_or(&flags[0], 16384);
        atom_cmpxchg(&cnt[18], 0L, (long)(((step + 1) << 28) | (ulong)i));
        nnew = bl;
    }
    bcn[i] = (uint)nnew;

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
    /* turning (law L3): the torque moves the surface as a force of torque / r would */
    const long QQ = 1L << 30;
    long axn = pax[i], ayn = pay[i], qtn = pqt[i];
    if (tq != 0 || qtn != 0 || axn != QQ || ayn != 0) {
        const long numt = (tq / ar) * MM + qtn;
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

/* Law L10 and the bonds, part one: every slot writes its list as it is after the end of pieces and
   division of this step, into the other set of lists. A back daughter takes the bonds of its parent that
   are recorded on the back half; a front daughter keeps those on the front half; a bond of a removed
   piece goes; a bond whose end divided is written again from the daughter's centre. Nothing is done in a
   step in which no piece was removed or divided. */
__kernel void bond_div_a(__global const long* bdc, __global const uint* bcc,
                         __global long* bdo, __global uint* bco,
                         __global const uint* alive, __global const long* rstamp,
                         __global const long* dvr, __global const long* dpar,
                         __global const long* pr, __global const long* pax, __global const long* pay,
                         __global const long* bstat, __global int* flags, __global long* cnt,
                         const int bl, const int n, const ulong step)
{
    const int s = get_global_id(0);
    if (s >= n) return;
    if (bstat[0] != (long)step + 1) return;
    if (!alive[s]) { bco[s] = 0; return; }
    const long stamp = (long)step + 1;
    int src = s;
    if (dpar[s] == stamp) src = (int)dpar[(long)n + s];
    const int nsrc = (int)bcc[src];
    __global const long* from = bdc + (long)src * bl * BF;
    __global long* to = bdo + (long)s * bl * BF;
    int nout = 0;
    int over = 0;
    for (int m = 0; m < nsrc; m++) {
        __global const long* e = from + (long)m * BF;
        const long pk = e[8];
        int ends[2];
        ends[0] = (int)(pk & 0xFFFFFFFL);
        ends[1] = (int)((pk >> 28) & 0xFFFFFFFL);
        int fr[2];
        fr[0] = (int)((pk >> 56) & 1L);
        fr[1] = (int)((pk >> 57) & 1L);
        if (rstamp[ends[0]] == stamp || rstamp[ends[1]] == stamp) continue;
        long pl[8];
        for (int f = 0; f < 8; f++) pl[f] = e[f];
        for (int end = 0; end < 2; end++) {
            const int at = ends[end];
            if (dvr[at] != stamp) continue;
            const int front = fr[end];
            const long r = pr[at];
            const long rd = front ? dvr[(long)n + at] : dvr[2L * n + at];
            const long shx = front ? dvr[3L * n + at] : dvr[5L * n + at];
            const long shy = front ? dvr[4L * n + at] : dvr[6L * n + at];
            const long ax = pax[at], ay = pay[at];
            for (int k = 0; k < 2; k++) {
                const int o = k * 4 + end * 2;
                long lx, ly, p, q;
                b_lever(r, ax, ay, pl[o], pl[o + 1], &lx, &ly);
                b_inframe(rd, ax, ay, lx - shx, ly - shy, &p, &q);
                pl[o] = p;
                pl[o + 1] = q;
            }
            ends[end] = front ? at : (int)dvr[7L * n + at];
        }
        if (ends[0] != s && ends[1] != s) continue;
        if (ends[0] > ends[1]) {
            /* the two ends change places; so do the two places of the bond */
            long t[8];
            t[0] = pl[6]; t[1] = pl[7]; t[2] = pl[4]; t[3] = pl[5];
            t[4] = pl[2]; t[5] = pl[3]; t[6] = pl[0]; t[7] = pl[1];
            for (int f = 0; f < 8; f++) pl[f] = t[f];
            const int te = ends[0]; ends[0] = ends[1]; ends[1] = te;
            const int tf = fr[0]; fr[0] = fr[1]; fr[1] = tf;
        }
        if (nout < bl) {
            __global long* o = to + (long)nout * BF;
            for (int f = 0; f < 8; f++) o[f] = pl[f];
            o[8] = (long)ends[0] | ((long)ends[1] << 28) | ((long)fr[0] << 56) | ((long)fr[1] << 57);
        } else over = 1;
        nout++;
    }
    atomic_max(&flags[1], nout);
    if (over) {
        atomic_or(&flags[0], 16384);
        atom_cmpxchg(&cnt[18], 0L, (long)(((step + 1) << 28) | (ulong)s));
        nout = bl;
    }
    bco[s] = (uint)nout;
}

/* part two: the lists written by part one go back into the current set */
__kernel void bond_div_b(__global long* bdc, __global uint* bcc,
                         __global const long* bdo, __global const uint* bco,
                         __global const long* bstat, const int bl, const int n, const ulong step)
{
    const int s = get_global_id(0);
    if (s >= n) return;
    if (bstat[0] != (long)step + 1) return;
    const int c = (int)bco[s];
    bcc[s] = (uint)c;
    for (int m = 0; m < c; m++) {
        for (int f = 0; f < BF; f++) bdc[((long)s * bl + m) * BF + f] = bdo[((long)s * bl + m) * BF + f];
    }
}
