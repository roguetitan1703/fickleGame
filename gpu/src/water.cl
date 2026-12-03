/* E014 stage A: law L1 with the factors of law L4 part (a), the eight places of each piece and
   exchange (L4 part b), on the card. Integers only, no floating point. The same operations in the
   same order as engine/src/water.rs; division rounds toward zero as in C. Every amount written in
   a step is a function of values at the start of the step; sums into a cell from several places
   are atomic integer adds (any order gives the same total).

   flags[0]: bit 0 = a cell amount left the range 0 to 2^46 (a fixed limit of law L1);
             bit 1 = a pool left the range 0 to 2^52 (a fixed limit: keeps m * 1024 in 64 bits);
             bit 2 = a product k * (cell - pool) would not fit in 63 bits.
   cnt[0] = places held to the cell's limit, cnt[1] = places held to the pool's limit. */

#pragma OPENCL EXTENSION cl_khr_int64_base_atomics : enable

#define CELLP 65536L
#define ONE   1024L
#define QS    (1L << 30)
#define BS    (1L << 15)
#define OUTD  49152L
#define C8    30274L
#define S8    12540L
#define LIM46 (1L << 46)
#define POOLMAX (1L << 52)

/* The eight places: (part along the axis, part across it). */
__constant long PCA[8] = { C8,  S8, -S8, -C8, -C8, -S8,  S8,  C8 };
__constant long PSP[8] = { S8,  C8,  C8,  S8, -S8, -C8, -C8, -S8 };

__kernel void fill_int(__global int* a, const int n, const int v)
{
    int i = get_global_id(0);
    if (i < n) a[i] = v;
}

long short_(long dx, long wp)
{
    if (dx > wp / 2) return dx - wp;
    if (dx < -(wp / 2)) return dx + wp;
    return dx;
}

/* One work item for each piece: the least passage over the pieces that touch each path. */
__kernel void factors(__global const long* px, __global const long* py, __global const long* pr,
                      __global const long* ppt, __global int* gx, __global int* gy,
                      const int w, const int h, const long wp, const int n, __global const uint* alive)
{
    int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    long g = ppt[i];
    if (g >= 1024) return;
    long x = px[i], y = py[i], r = pr[i];
    long rr = r * r;
    long i0 = ((x - r) >> 16) - 1;
    long i1 = ((x + r) >> 16) + 1;
    long j0 = ((y - r) >> 16) - 1;
    if (j0 < 0) j0 = 0;
    long j1 = ((y + r) >> 16) + 1;
    if (j1 > h - 1) j1 = h - 1;
    for (long j = j0; j <= j1; j++) {
        long yc = j * CELLP + CELLP / 2;
        for (long ii = i0; ii <= i1; ii++) {
            long ic = ii % w;
            if (ic < 0) ic += w;
            long x0 = ic * CELLP + CELLP / 2;
            long dx = short_(x - x0, wp);
            long dy = y - yc;
            long ex = dx - min(max(dx, 0L), CELLP);
            long at = j * w + ic;
            if (ex * ex + dy * dy <= rr) atomic_min(&gx[at], (int)g);
            if (j < h - 1) {
                long ey = dy - min(max(dy, 0L), CELLP);
                if (dx * dx + ey * ey <= rr) atomic_min(&gy[at], (int)g);
            }
        }
    }
}

/* One work item for each piece: the cell of each of its eight places (cellof[q * n + i], -1 for
   none) and the count of places in each cell. */
__kernel void places(__global const long* px, __global const long* py, __global const long* pr,
                     __global const long* pax, __global const long* pay,
                     __global int* cellof, __global uint* count,
                     const int w, const int h, const int n, __global const uint* alive)
{
    int i = get_global_id(0);
    if (i >= n || !alive[i]) return;
    long x = px[i], y = py[i], r = pr[i], ax = pax[i], ay = pay[i];
    for (int q = 0; q < 8; q++) {
        long ca = PCA[q], sp = PSP[q];
        long dx = (ca * ax - sp * ay) / QS;
        long dy = (ca * ay + sp * ax) / QS;
        long qx = x + (dx * (r + OUTD)) / BS;
        long qy = y + (dy * (r + OUTD)) / BS;
        long j = qy >> 16;
        if (j < 0 || j >= h) { cellof[(long)q * n + i] = -1; continue; }
        long ic = (qx >> 16) % w;
        if (ic < 0) ic += w;
        int c = (int)(j * w + ic);
        cellof[(long)q * n + i] = c;
        atomic_inc(&count[c]);
    }
}

long cut_(long v, long g)
{
    v = v * g;
    return (v + ((v >> 63) & 1023L)) >> 10;
}

/* Spreading (law L1) with the factors if use_fac, one work item for each (x, y, species). */
__kernel void spread_f(__global const long* in, __global long* out, __global const long* num,
                       __global const int* sact,
                       __global const int* gx, __global const int* gy, __global int* flags,
                       const int w, const int h, const int shift, const long mask, const int use_fac)
{
    const int x = get_global_id(0);
    const int y = get_global_id(1);
    const int s = sact[get_global_id(2)];
    const long p = (long)s * w * h;
    const int lx = (x == 0 ? w - 1 : x - 1);
    const int rx = (x == w - 1 ? 0 : x + 1);
    const long c = p + (long)y * w + x;
    const long a = in[c];
    const long nu = num[s];
    long sum = 0, v, f;
    v = nu * (a - in[p + (long)y * w + lx]); f = (v + ((v >> 63) & mask)) >> shift;
    sum += use_fac ? cut_(f, gx[(long)y * w + lx]) : f;
    v = nu * (a - in[p + (long)y * w + rx]); f = (v + ((v >> 63) & mask)) >> shift;
    sum += use_fac ? cut_(f, gx[(long)y * w + x]) : f;
    if (y > 0) {
        v = nu * (a - in[p + (long)(y - 1) * w + x]); f = (v + ((v >> 63) & mask)) >> shift;
        sum += use_fac ? cut_(f, gy[(long)(y - 1) * w + x]) : f;
    }
    if (y + 1 < h) {
        v = nu * (a - in[p + (long)(y + 1) * w + x]); f = (v + ((v >> 63) & mask)) >> shift;
        sum += use_fac ? cut_(f, gy[(long)y * w + x]) : f;
    }
    long o = a - sum;
    out[c] = o;
    if (o < 0 || o > LIM46) atomic_or(&flags[0], 1);
}

__kernel void copy_cells(__global const long* in, __global long* out, const int w, const int h)
{
    const long c = ((long)get_global_id(2) * h + get_global_id(1)) * w + get_global_id(0);
    out[c] = in[c];
}

