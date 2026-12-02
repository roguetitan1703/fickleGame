__kernel void spread(__global const long* in, __global long* out, __global const long* num,
                     const int w, const int h, const int k, const int shift, const long mask)
{
    const int x = get_global_id(0);
    const int y = get_global_id(1);
    const long c  = ((long)y * w + x) * k;
    const long l  = ((long)y * w + (x == 0 ? w - 1 : x - 1)) * k;
    const long r  = ((long)y * w + (x == w - 1 ? 0 : x + 1)) * k;
    const long u  = ((long)(y - 1) * w + x) * k;   /* used only if y > 0 */
    const long d  = ((long)(y + 1) * w + x) * k;   /* used only if y + 1 < h */
    for (int s = 0; s < k; s++) {
        const long a = in[c + s];
        const long nu = num[s];
        long sum = 0;
        long v;
        v = nu * (a - in[l + s]); sum += (v + ((v >> 63) & mask)) >> shift;
        v = nu * (a - in[r + s]); sum += (v + ((v >> 63) & mask)) >> shift;
        if (y > 0)     { v = nu * (a - in[u + s]); sum += (v + ((v >> 63) & mask)) >> shift; }
        if (y + 1 < h) { v = nu * (a - in[d + s]); sum += (v + ((v >> 63) & mask)) >> shift; }
        out[c + s] = a - sum;
    }
}

__kernel void spread_one(__global const long* in, __global long* out, __global const long* num,
                         const int w, const int h, const int k, const int shift, const long mask)
{
    const int x = get_global_id(0);
    const int y = get_global_id(1);
    const int s = get_global_id(2);
    const long c  = ((long)y * w + x) * k;
    const long l  = ((long)y * w + (x == 0 ? w - 1 : x - 1)) * k;
    const long r  = ((long)y * w + (x == w - 1 ? 0 : x + 1)) * k;
    const long u  = ((long)(y - 1) * w + x) * k;
    const long d  = ((long)(y + 1) * w + x) * k;
    const long a = in[c + s];
    const long nu = num[s];
    long sum = 0;
    long v;
    v = nu * (a - in[l + s]); sum += (v + ((v >> 63) & mask)) >> shift;
    v = nu * (a - in[r + s]); sum += (v + ((v >> 63) & mask)) >> shift;
    if (y > 0)     { v = nu * (a - in[u + s]); sum += (v + ((v >> 63) & mask)) >> shift; }
    if (y + 1 < h) { v = nu * (a - in[d + s]); sum += (v + ((v >> 63) & mask)) >> shift; }
    out[c + s] = a - sum;
}

/* Same arithmetic; each species in its own block: index s*w*h + y*w + x. */
__kernel void spread_planes(__global const long* in, __global long* out, __global const long* num,
                            const int w, const int h, const int k, const int shift, const long mask)
{
    const int x = get_global_id(0);
    const int y = get_global_id(1);
    const int s = get_global_id(2);
    const long p  = (long)s * w * h;
    const long c  = p + (long)y * w + x;
    const long l  = p + (long)y * w + (x == 0 ? w - 1 : x - 1);
    const long r  = p + (long)y * w + (x == w - 1 ? 0 : x + 1);
    const long u  = p + (long)(y - 1) * w + x;
    const long d  = p + (long)(y + 1) * w + x;
    const long a = in[c];
    const long nu = num[s];
    long sum = 0;
    long v;
    v = nu * (a - in[l]); sum += (v + ((v >> 63) & mask)) >> shift;
    v = nu * (a - in[r]); sum += (v + ((v >> 63) & mask)) >> shift;
    if (y > 0)     { v = nu * (a - in[u]); sum += (v + ((v >> 63) & mask)) >> shift; }
    if (y + 1 < h) { v = nu * (a - in[d]); sum += (v + ((v >> 63) & mask)) >> shift; }
    out[c] = a - sum;
}
