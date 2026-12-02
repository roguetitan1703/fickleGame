/* Law L1, same arithmetic as spread_planes, for one band of a world cut across.
   in/out: k blocks (one per species) of w*hb cells. halo: [0,k*w) the row above the band,
   [k*w,2*k*w) the row below it, each as k blocks of w. edge (written): [0,k*w) the first row
   of the new band, [k*w,2*k*w) its last row. has_up / has_dn say whether a neighbour row exists
   above / below the band (false only at the top and bottom of the whole world). */
__kernel void spread_band(__global const long* in, __global long* out, __global const long* num,
                          __global const long* halo, __global long* edge,
                          const int w, const int hb, const int k, const int shift, const long mask,
                          const int has_up, const int has_dn)
{
    const int x = get_global_id(0);
    const int y = get_global_id(1);
    const int s = get_global_id(2);
    const long p  = (long)s * w * hb;
    const long c  = p + (long)y * w + x;
    const long l  = p + (long)y * w + (x == 0 ? w - 1 : x - 1);
    const long r  = p + (long)y * w + (x == w - 1 ? 0 : x + 1);
    const long hu = (long)s * w + x;
    const long hd = (long)k * w + (long)s * w + x;
    const long a = in[c];
    const long nu = num[s];
    long sum = 0;
    long v;
    v = nu * (a - in[l]); sum += (v + ((v >> 63) & mask)) >> shift;
    v = nu * (a - in[r]); sum += (v + ((v >> 63) & mask)) >> shift;
    if (y > 0)           { v = nu * (a - in[c - w]); sum += (v + ((v >> 63) & mask)) >> shift; }
    else if (has_up)     { v = nu * (a - halo[hu]);  sum += (v + ((v >> 63) & mask)) >> shift; }
    if (y + 1 < hb)      { v = nu * (a - in[c + w]); sum += (v + ((v >> 63) & mask)) >> shift; }
    else if (has_dn)     { v = nu * (a - halo[hd]);  sum += (v + ((v >> 63) & mask)) >> shift; }
    const long res = a - sum;
    out[c] = res;
    if (y == 0)      edge[hu] = res;
    if (y == hb - 1) edge[hd] = res;
}
