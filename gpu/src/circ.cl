/* ---- law L11 (the circulation of the water) on the card (E014 stage E) ----
   Part (a): across each side with flow F an amount (old * |F|) >> cq of each species moves from
   the cell the flow leaves to the cell it enters, all read from the amounts at the start of the
   act. The same arithmetic as engine/src/circ.rs `row`: each cell works from its own four sides
   and the old amounts only, so no atomic add is needed. fu[y * w + x] is the flow across the left
   side of cell (x, y) (positive to the right), fv[y * w + x] the flow across its upper side
   (positive downward; row h is the floor, zero). Flows are held as 32-bit numbers (none is
   greater than 2^16). A species in its own block of w * h numbers. The old amounts are held to
   0 to 2^46 (so that an amount times a flow fits in 63 bits); one outside the range, or a new
   amount above it, sets flags[0] bit 0 (the card's fixed limit of a cell). Placed after
   chem.cl and before move.cl; LIM46 and CELLP are defined in water.cl. */

__kernel void circ_step(__global const long* old, __global long* out,
                        __global const int* fu, __global const int* fv, __global int* flags,
                        const int w, const int h, const int cq)
{
    const int x = get_global_id(0), y = get_global_id(1), s = get_global_id(2);
    if (x >= w || y >= h) return;
    const long cn = (long)w * h;
    const long base = (long)s * cn;
    const long a = (long)y * w + x;
    const int lx = x == 0 ? w - 1 : x - 1;
    const int rx = x + 1 == w ? 0 : x + 1;
    const long me = old[base + a];
    long v = me;
    if (me < 0 || me > LIM46) atomic_or(&flags[0], 1);
    /* the left side: positive flow enters this cell from the left */
    long f = fu[a];
    if (f > 0) v += (old[base + (long)y * w + lx] * f) >> cq;
    else if (f < 0) v -= (me * -f) >> cq;
    /* the right side is the left side of the cell on the right */
    f = fu[(long)y * w + rx];
    if (f > 0) v -= (me * f) >> cq;
    else if (f < 0) v += (old[base + (long)y * w + rx] * -f) >> cq;
    /* the upper side: positive flow enters from above (row 0 has none) */
    f = fv[a];
    if (f > 0) v += (old[base + a - w] * f) >> cq;
    else if (f < 0) v -= (me * -f) >> cq;
    /* the lower side is the upper side of the cell below (the floor has none) */
    f = fv[a + w];
    if (f > 0) v -= (me * f) >> cq;
    else if (f < 0) v += (old[base + a + w] * -f) >> cq;
    if (v < 0 || v > LIM46) atomic_or(&flags[0], 1);
    out[base + a] = v;
}

/* Part (b): the water's move round the cell of the point (x, y), as `Flow::water_move`:
   ((U(i, j) + U(i+1, j)) * 32768) / 2^(cq + nc) across and the same of V down, each rounded
   toward zero (C division), the row held inside the world. */
void circ_water(__global const int* fu, __global const int* fv, const int w, const int h,
                const int wsh, const long x, const long y, long* wx, long* wy)
{
    long ci = x >= 0 ? x / CELLP : -((-x + CELLP - 1) / CELLP);
    ci = ((ci % w) + w) % w;
    long cj = y >= 0 ? y / CELLP : -((-y + CELLP - 1) / CELLP);
    if (cj < 0) cj = 0;
    if (cj > h - 1) cj = h - 1;
    const long a = cj * w + ci;
    const long r = cj * w + (ci + 1) % w;
    const long den = 1L << wsh;
    *wx = (((long)fu[a] + fu[r]) * 32768L) / den;
    *wy = (((long)fv[a] + fv[a + w]) * 32768L) / den;
}
