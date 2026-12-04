/* ---- laws L9 and L10 inside the whole step (E014 stage D) ----
   The arithmetic of engine/src/makeup.rs (derive) and engine/src/divide.rs (lifecycle), operation
   for operation. Appended after move.cl (isqrt_m, ONE, QS and the flags are there).

   Pieces live in slots: the slot of a piece is its number, so a piece taken "in the order of its
   number" is a piece taken in the order of its slot. A slot with alive[i] == 0 is a free number
   (or one never used). The back daughter of the j-th piece to divide takes the j-th lowest free slot.

   mk[f * n + i] holds, for each slot, the fields of `Make`: 0 on, 1 sw, 2 and 3 permeability of the
   front and back half, 4 and 5 adhesion, 6 seal, 7 the amount at which it divides (0 never), 8 the
   share of the front daughter, 9 the step it was made.

   flags[0]: bit 12 (4096) = matter times water in the make-up would not fit in 63 bits;
             bit 13 (8192) = a division found no free slot (cannot happen within the limit of pieces).
   cnt[10] = divided, cnt[11] = refused, cnt[12] = removed, cnt[13] = one more than the highest slot
   ever in use, cnt[14] = one more than the last step in which a piece divided.
   Codes of a slot after the end of pieces: bit 0 alive; bit 1 divides if there is room; bit 2 refused
   because a daughter would hold under 2^28. */

#define VOLM 23320000L
#define RMINL 4096L
#define RMAXL (1L << 20)
#define TMINL (1L << 28)
#define MKF 10

/* The record of events (E014 stage R). Each event takes one place of `ev`, EVW longs wide:
   0 kind (0 removed, 1 divided, 2 refused), 1 step, 2 number of the piece (the parent), 3 the back
   daughter's number (divided) or the age (removed), 4 the step the parent was made, 5 x, 6 y,
   7 built matter of the front daughter, 8 of the back daughter. evc[0] counts the places asked for;
   a place past `evp` is not written and evc[1] holds one more than the first step that asked for
   one (the host stops the run with an error naming that step; nothing is dropped silently).
   The places come in no fixed order: the host puts them in the engine's order. */
#define EVW 9
long ev_slot(__global long* evc, const long evp, const ulong step)
{
    const long e = atom_add(&evc[0], 1L);
    if (e >= evp) {
        atom_cmpxchg(&evc[1], 0L, (long)step + 1);
        return -1;
    }
    return e * EVW;
}

long radius_of(const long a, const long b, const long c, const long sw, __global int* flags)
{
    const long t = a + b + c;
    if (t == 0) return RMINL;
    const long p = t * sw;
    if (mul_hi(t, sw) != 0 || p < 0) {
        atomic_or(&flags[0], 4096);
        return RMAXL;
    }
    const long vk = p / (VOLM * ONE);
    if (vk >= (1L << 30)) return RMAXL;
    long r = (long)isqrt_m((ulong)((vk << 28) / 201));
    if (r < RMINL) r = RMINL;
    if (r > RMAXL) r = RMAXL;
    return r;
}

/* Law L9: the properties of every piece that is made by the law, from what it holds. */
__kernel void makeup(__global const uint* alive, __global const long* mk, __global const long* built,
                     __global long* pr, __global long* pw, __global long* ps, __global long* ppt,
                     __global long* ppf, __global long* ppb, __global long* paf, __global long* pab,
                     __global long* kt, __global long* lopt, __global long* locap, __global uint* lact,
                     __global int* flags, const int n, const long world_kt)
{
    const int i = get_global_id(0);
    if (i >= n || !alive[i] || mk[i] == 0) return;
    const long A = built[i], B = built[(long)n + i], C = built[2L * n + i];
    const long t = A + B + C;
    const long sw = mk[(long)n + i];
    const long perm0 = mk[2L * n + i], perm1 = mk[3L * n + i];
    const long adh0 = mk[4L * n + i], adh1 = mk[5L * n + i];
    const long seal = mk[6L * n + i];
    long r, w, s, smax, pt, pf, pb, af, ab;
    long opt[6];
    if (t == 0) {
        r = RMINL; w = 0; s = 64; smax = 0; pt = 410; pf = 64; pb = 64; af = 0; ab = 0;
        for (int q = 0; q < 6; q++) opt[q] = 0;
    } else {
        const long a = (A * ONE) / t, b = (B * ONE) / t, c = (C * ONE) / t;
        const long pk = (ONE * ONE) / sw;
        r = radius_of(A, B, C, sw, flags);
        w = (12L * A + 7L * B - 2L * C) >> 21;
        s = 64 + ((a * pk) >> 10) * 3;
        if (s > ONE) s = ONE;
        smax = (4L * b * pk) >> 10;
        if (smax > ONE) smax = ONE;
        const long heat = (pk * 8L) >> 10;
        const long sc = (a * pk * 96L) >> 20;
        const long sl = seal < smax ? seal : smax;
        pt = (410L * (ONE - sl)) >> 10;
        pf = max(64L, min(perm0, smax));
        pb = max(64L, min(perm1, smax));
        af = min(adh0, smax);
        ab = min(adh1, smax);
        opt[0] = (b * pk * 144L) >> 20; opt[1] = heat; opt[2] = sc;
        opt[3] = (c * pk * 144L) >> 20; opt[4] = heat; opt[5] = sc;
    }
    pr[i] = r; pw[i] = w; ps[i] = s; ppt[i] = pt; ppf[i] = pf; ppb[i] = pb; paf[i] = af; pab[i] = ab;
    kt[i] = world_kt;
    uint any = 0;
    for (int q = 0; q < 6; q++) {
        lopt[(long)q * n + i] = opt[q];
        if (opt[q] > 0) any = 1;
    }
    locap[i] = opt[0];
    locap[(long)n + i] = opt[3];
    lact[i] = any;
}

/* Law L10 part (a), and the code of each slot for part (b). One work item for each slot. A piece
   made by law L9 that holds no built matter is removed: its pools go to the cell of its centre,
   its usable energy to that cell as heat. */
__kernel void life_remove(__global uint* alive, __global uint* lact, __global const long* mk,
                          __global const long* built, __global const long* en, __global const long* pools,
                          __global const long* px, __global const long* py, __global long* cells,
                          __global uint* codes, __global long* rstamp, __global int* flags, __global long* cnt,
                          const int w, const int h, const int n, const int ks, const long cn, const ulong step,
                          __global long* bstat, const int use_b,
                          __global long* ev, __global long* evc, const int use_ev, const long evp)
{
    const int i = get_global_id(0);
    if (i >= n) return;
    uint code = 0;
    if (alive[i]) {
        const long b0 = built[i], b1 = built[(long)n + i], b2 = built[2L * n + i];
        const long sum = b0 + b1 + b2;
        const int on = mk[i] != 0;
        if (on && sum == 0) {
            long cx = (px[i] >> 16) % w;
            if (cx < 0) cx += w;
            long cy = py[i] >> 16;
            if (cy < 0) cy = 0;
            if (cy > h - 1) cy = h - 1;
            const long c = cy * w + cx;
            for (int s = 0; s < ks; s++) {
                const long v = pools[(long)i * ks + s];
                if (v != 0) {
                    const long before = atom_add(&cells[(long)s * cn + c], v);
                    if (before + v > LIM46 || before + v < 0) atomic_or(&flags[0], 1);
                }
            }
            const long before = atom_add(&cells[7L * cn + c], en[i]);
            if (before + en[i] > LIM46) atomic_or(&flags[0], 1);
            if (use_ev) {
                const long at = ev_slot(evc, evp, step);
                if (at >= 0) {
                    ev[at] = 0; ev[at + 1] = (long)step; ev[at + 2] = i;
                    ev[at + 3] = (long)step - mk[9L * n + i]; ev[at + 4] = 0;
                    ev[at + 5] = px[i]; ev[at + 6] = py[i]; ev[at + 7] = 0; ev[at + 8] = 0;
                }
            }
            alive[i] = 0;
            lact[i] = 0;
            rstamp[i] = (long)step + 1;
            if (use_b) bstat[0] = (long)step + 1;
            atom_add(&cnt[12], 1L);
        } else {
            code = 1;
            const long at = mk[7L * n + i];
            if (on && at != 0 && sum >= at) {
                const long sh = mk[8L * n + i];
                const long f0 = (b0 * sh) >> 10, f1 = (b1 * sh) >> 10, f2 = (b2 * sh) >> 10;
                const long fs = f0 + f1 + f2;
                const long bs = sum - fs;
                code = (fs >= TMINL && bs >= TMINL) ? 3 : 5;
            }
        }
    }
    codes[i] = code;
}

/* The r-th free slot (counting from 0) in the order of the slots: `dpre[c]` is the number of free
   slots before chunk c. */
int nth_free(__global const uint* codes, __global const uint* dpre, const int r, const int nch, const int csz, const int n)
{
    int lo = 0, hi = nch - 1;
    while (lo < hi) {
        const int mid = (lo + hi + 1) >> 1;
        if ((int)dpre[mid] <= r) lo = mid; else hi = mid - 1;
    }
    int need = r - (int)dpre[lo];
    const int end = min((lo + 1) * csz, n);
    for (int s = lo * csz; s < end; s++) {
        if (!(codes[s] & 1u)) {
            if (need == 0) return s;
            need--;
        }
    }
    return -1;
}

/* The counts of each chunk of slots: one work group of nch work items, each with a chunk of csz
   slots (a multiple of 4; `codes` is padded to nch * csz). chunk[c] = pieces that divide if there is
   room, before chunk c; chunk[nch + c] = free slots before chunk c. lstat[0] = pieces alive,
   lstat[1] = pieces that would divide, lstat[2] = how many may (the limit of pieces). */
__kernel void life_scan(__global const uint* codes, __global uint* chunk, __global long* lstat,
                        __global long* cnt, const int n, const int csz, const int nch, const long maxp,
                        const ulong step, __local uint* la, __local uint* lo, __local uint* ld)
{
    const int t = get_local_id(0);
    uint a = 0, o = 0, d = 0;
    const int base = t * csz;
    const int end = min(base + csz, n);
    for (int s = base; s < end; s += 4) {
        const uint4 c4 = vload4(s >> 2, codes);
        const uint cq[4] = { c4.x, c4.y, c4.z, c4.w };
        for (int q = 0; q < 4; q++) {
            if (s + q < end) {
                const uint c = cq[q];
                a += c & 1u;
                o += (c >> 1) & 1u;
                d += (~c) & 1u;
            }
        }
    }
    la[t] = a; lo[t] = o; ld[t] = d;
    barrier(CLK_LOCAL_MEM_FENCE);
    if (t == 0) {
        uint pa = 0, po = 0, pd = 0;
        for (int c = 0; c < nch; c++) {
            chunk[c] = po;
            chunk[nch + c] = pd;
            pa += la[c]; po += lo[c]; pd += ld[c];
        }
        long allow = maxp > (long)pa ? maxp - (long)pa : 0;
        if (allow > (long)po) allow = (long)po;
        lstat[0] = pa; lstat[1] = po; lstat[2] = allow;
        if (allow > 0) {
            const int j = nth_free(codes, chunk + nch, (int)(allow - 1), nch, csz, n);
            if (j >= 0 && (long)j + 1 > cnt[13]) cnt[13] = (long)j + 1;
            cnt[14] = (long)step + 1;
        }
    }
}

void ev_refuse(__global long* ev, __global long* evc, const long evp, const ulong step, const int i)
{
    const long at = ev_slot(evc, evp, step);
    if (at >= 0) {
        ev[at] = 2; ev[at + 1] = (long)step; ev[at + 2] = i; ev[at + 3] = 0; ev[at + 4] = 0;
        ev[at + 5] = 0; ev[at + 6] = 0; ev[at + 7] = 0; ev[at + 8] = 0;
    }
}

/* Law L10 part (b): every piece that divides. The front daughter keeps the slot, the back daughter
   takes the r-th free slot, r the piece's place among those that divide. */
__kernel void life_divide(__global uint* alive, __global uint* lact, __global const uint* codes,
                          __global const uint* chunk, __global const long* lstat,
                          __global long* mk, __global long* built, __global long* en, __global long* kd,
                          __global long* kt, __global long* drv, __global long* income,
                          __global long* pl0, __global long* pl1, const int pin,
                          __global long* px, __global long* py, __global long* pux, __global long* puy,
                          __global long* pqx, __global long* pqy, __global long* pqt,
                          __global long* pax, __global long* pay,
                          __global long* pr, __global long* pw, __global long* ps, __global long* ppt,
                          __global long* ppf, __global long* ppb, __global long* paf, __global long* pab,
                          __global long* pid, __global long* lfb, __global long* lbb, const int use_light,
                          __global int* flags, __global long* cnt,
                          const int n, const int ks, const int csz, const int nch, const long wp, const ulong step,
                          __global long* dvr, __global long* dpar, __global long* bstat, const int use_b,
                          __global long* ev, __global long* evc, const int use_ev, const long evp)
{
    const int i = get_global_id(0);
    if (i >= n) return;
    const uint code = codes[i];
    if (code == 5u) {
        atom_add(&cnt[11], 1L);
        if (use_ev) ev_refuse(ev, evc, evp, step, i);
        return;
    }
    if (code != 3u) return;
    const int ch = i / csz;
    int r = (int)chunk[ch];
    for (int s = ch * csz; s < i; s++) r += (int)((codes[s] >> 1) & 1u);
    if ((long)r >= lstat[2]) {
        atom_add(&cnt[11], 1L);
        if (use_ev) ev_refuse(ev, evc, evp, step, i);
        return;
    }
    const int j = nth_free(codes, chunk + nch, r, nch, csz, n);
    if (j < 0) {
        atomic_or(&flags[0], 8192);
        return;
    }
    const long sh = mk[8L * n + i];
    const long sw = mk[(long)n + i];
    long bb[3], fb[3];
    for (int k = 0; k < 3; k++) {
        const long v = built[(long)k * n + i];
        fb[k] = (v * sh) >> 10;
        bb[k] = v - fb[k];
    }
    const long pr0 = pr[i];
    const long rf = radius_of(fb[0], fb[1], fb[2], sw, flags);
    const long rb = radius_of(bb[0], bb[1], bb[2], sw, flags);
    const long ax = pax[i], ay = pay[i];
    const long x = px[i], y = py[i];
    if (use_ev) {
        const long at = ev_slot(evc, evp, step);
        if (at >= 0) {
            ev[at] = 1; ev[at + 1] = (long)step; ev[at + 2] = i; ev[at + 3] = j;
            ev[at + 4] = mk[9L * n + i]; ev[at + 5] = x; ev[at + 6] = y;
            ev[at + 7] = fb[0] + fb[1] + fb[2]; ev[at + 8] = bb[0] + bb[1] + bb[2];
        }
    }
    const long sfx = (ax * (pr0 - rf)) / QS, sfy = (ay * (pr0 - rf)) / QS;
    const long sbx = -((ax * (pr0 - rb)) / QS), sby = -((ay * (pr0 - rb)) / QS);
    long nxf = (x + sfx) % wp;
    if (nxf < 0) nxf += wp;
    long nxb = (x + sbx) % wp;
    if (nxb < 0) nxb += wp;
    /* each amount is shared: the front daughter (the parent's slot) takes (X * sh) >> 10 */
    __global long* src = pin == 0 ? pl0 : pl1;
    for (int s = 0; s < ks; s++) {
        const long v = src[(long)i * ks + s];
        const long f = (v * sh) >> 10;
        pl0[(long)i * ks + s] = f;
        pl1[(long)i * ks + s] = f;
        pl0[(long)j * ks + s] = v - f;
        pl1[(long)j * ks + s] = v - f;
    }
    const long e = en[i];
    const long fe = (e * sh) >> 10;
    en[i] = fe;
    en[j] = e - fe;
    for (int k = 0; k < 3; k++) {
        built[(long)k * n + i] = fb[k];
        built[(long)k * n + j] = bb[k];
    }
    kd[j] = kd[i];
    kt[j] = kt[i];
    income[j] = income[i];
    for (int d = 0; d < 12; d++) drv[(long)d * n + j] = drv[(long)d * n + i];
    for (int f = 0; f < MKF; f++) mk[(long)f * n + j] = mk[(long)f * n + i];
    mk[9L * n + j] = (long)step;
    px[i] = nxf; py[i] = y + sfy;
    px[j] = nxb; py[j] = y + sby;
    pux[j] = pux[i]; puy[j] = puy[i];
    pqx[j] = pqx[i]; pqy[j] = pqy[i]; pqt[j] = pqt[i];
    pax[j] = ax; pay[j] = ay;
    pr[j] = pr[i]; pw[j] = pw[i]; ps[j] = ps[i]; ppt[j] = ppt[i]; ppf[j] = ppf[i]; ppb[j] = ppb[i];
    paf[j] = paf[i]; pab[j] = pab[i];
    pid[j] = (long)j;
    if (use_light) {
        lfb[i] = 0; lbb[i] = 0; lfb[j] = 0; lbb[j] = 0;
    }
    lact[j] = lact[i];
    alive[j] = 1;
    if (use_b) {
        /* law L3: what a bond needs to know of this division (the make-up of law L9 has not run yet) */
        const long stamp = (long)step + 1;
        dvr[i] = stamp;
        dvr[(long)n + i] = rf;
        dvr[2L * n + i] = rb;
        dvr[3L * n + i] = sfx;
        dvr[4L * n + i] = sfy;
        dvr[5L * n + i] = sbx;
        dvr[6L * n + i] = sby;
        dvr[7L * n + i] = (long)j;
        dpar[j] = stamp;
        dpar[(long)n + j] = (long)i;
        bstat[0] = stamp;
    }
    atom_add(&cnt[10], 1L);
}

/* The radius of the greatest piece, and the bins of the movement from it (the engine's reach is
   9/4 of the greatest radius; a floor keeps the number of bins within what was made). */
__kernel void mv_rmax(__global const uint* alive, __global const long* pr, __global int* rm, const int n)
{
    const int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    atomic_max(&rm[0], (int)pr[i]);
}

__kernel void mv_geo(__global const int* rm, __global long* geo, const long wp, const long yf, const long floor_)
{
    if (get_global_id(0) != 0) return;
    long reach = (9L * (long)rm[0] + 3L) / 4L;
    if (reach < floor_) reach = floor_;
    if (reach < 1) reach = 1;
    const long nx = max(wp / reach, 1L);
    const long ny = max(yf / reach + 1L, 1L);
    geo[0] = nx; geo[1] = ny; geo[2] = wp / nx; geo[3] = reach;
}
