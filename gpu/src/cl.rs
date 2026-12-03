// The only file with unsafe code: calls into OpenCL.dll, behind safe wrappers.
#![allow(non_camel_case_types, non_snake_case, clippy::too_many_arguments)]
use std::ffi::c_void;
use std::ptr::{null, null_mut};

type Handle = *mut c_void;

// raw-dylib did not link here (dlltool needs an assembler that is not shipped), so the
// library is loaded at run time with LoadLibraryA and GetProcAddress.
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(name: *const u8) -> Handle;
    fn GetProcAddress(h: Handle, name: *const u8) -> Handle;
}

macro_rules! opencl {
    ($( fn $name:ident($($a:ident : $t:ty),*) -> $r:ty; )*) => {
        struct Api { $( $name: unsafe extern "system" fn($($t),*) -> $r, )* }
        unsafe impl Send for Api {}
        unsafe impl Sync for Api {}
        fn api() -> &'static Api {
            static API: std::sync::OnceLock<Api> = std::sync::OnceLock::new();
            API.get_or_init(|| unsafe {
                let lib = LoadLibraryA(b"OpenCL.dll\0".as_ptr());
                if lib.is_null() {
                    eprintln!("cannot load OpenCL.dll");
                    std::process::exit(1);
                }
                Api { $( $name: {
                    let p = GetProcAddress(lib, concat!(stringify!($name), "\0").as_ptr());
                    if p.is_null() {
                        eprintln!("missing {}", stringify!($name));
                        std::process::exit(1);
                    }
                    std::mem::transmute::<Handle, unsafe extern "system" fn($($t),*) -> $r>(p)
                }, )* }
            })
        }
        $( unsafe fn $name($($a: $t),*) -> $r { (api().$name)($($a),*) } )*
    };
}

opencl! {
    fn clGetPlatformIDs(n: u32, out: *mut Handle, num: *mut u32) -> i32;
    fn clGetPlatformInfo(p: Handle, param: u32, size: usize, val: *mut c_void, ret: *mut usize) -> i32;
    fn clGetDeviceIDs(p: Handle, ty: u64, n: u32, out: *mut Handle, num: *mut u32) -> i32;
    fn clGetDeviceInfo(d: Handle, param: u32, size: usize, val: *mut c_void, ret: *mut usize) -> i32;
    fn clCreateContext(props: *const isize, n: u32, devs: *const Handle, notify: *const c_void,
                       user: *mut c_void, err: *mut i32) -> Handle;
    fn clCreateCommandQueue(ctx: Handle, dev: Handle, props: u64, err: *mut i32) -> Handle;
    fn clCreateProgramWithSource(ctx: Handle, n: u32, src: *const *const u8, lens: *const usize,
                                 err: *mut i32) -> Handle;
    fn clBuildProgram(p: Handle, n: u32, devs: *const Handle, opts: *const u8, notify: *const c_void,
                      user: *mut c_void) -> i32;
    fn clGetProgramBuildInfo(p: Handle, d: Handle, param: u32, size: usize, val: *mut c_void,
                             ret: *mut usize) -> i32;
    fn clCreateKernel(p: Handle, name: *const u8, err: *mut i32) -> Handle;
    fn clCreateBuffer(ctx: Handle, flags: u64, size: usize, host: *mut c_void, err: *mut i32) -> Handle;
    fn clSetKernelArg(k: Handle, idx: u32, size: usize, val: *const c_void) -> i32;
    fn clEnqueueNDRangeKernel(q: Handle, k: Handle, dim: u32, off: *const usize, global: *const usize,
                              local: *const usize, nev: u32, evs: *const Handle, ev: *mut Handle) -> i32;
    fn clEnqueueWriteBuffer(q: Handle, b: Handle, blocking: u32, off: usize, size: usize,
                            ptr: *const c_void, nev: u32, evs: *const Handle, ev: *mut Handle) -> i32;
    fn clEnqueueReadBuffer(q: Handle, b: Handle, blocking: u32, off: usize, size: usize,
                           ptr: *mut c_void, nev: u32, evs: *const Handle, ev: *mut Handle) -> i32;
    fn clFinish(q: Handle) -> i32;
    fn clFlush(q: Handle) -> i32;
    fn clReleaseMemObject(m: Handle) -> i32;
    fn clReleaseKernel(m: Handle) -> i32;
    fn clReleaseProgram(m: Handle) -> i32;
    fn clReleaseCommandQueue(m: Handle) -> i32;
    fn clReleaseContext(m: Handle) -> i32;
}

pub const LINKING: &str = "LoadLibraryA/GetProcAddress (raw-dylib failed: dlltool could not create import library, CreateProcess error, no assembler)";

pub struct DeviceInfo {
    pub index: usize,
    pub platform: usize,
    pub platform_name: String,
    pub name: String,
    pub vendor: String,
    pub is_gpu: bool,
    pub type_bits: u64,
    pub version: String,
    pub global_mem: u64,
    pub max_alloc: u64,
    dev: Handle,
}

fn ck(code: i32, what: &str) -> Result<(), String> {
    if code == 0 { Ok(()) } else { Err(format!("{} failed with OpenCL error {}", what, code)) }
}

fn text(f: impl Fn(usize, *mut c_void, *mut usize) -> i32) -> String {
    let mut n = 0usize;
    if f(0, null_mut(), &mut n) != 0 || n == 0 {
        return String::new();
    }
    let mut buf = vec![0u8; n];
    if f(n, buf.as_mut_ptr() as *mut c_void, null_mut()) != 0 {
        return String::new();
    }
    while buf.last() == Some(&0) {
        buf.pop();
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn num_u64(d: Handle, param: u32) -> u64 {
    let mut v: u64 = 0;
    unsafe { clGetDeviceInfo(d, param, 8, &mut v as *mut u64 as *mut c_void, null_mut()) };
    v
}

pub fn list_devices() -> Result<Vec<DeviceInfo>, String> {
    let mut np = 0u32;
    let r = unsafe { clGetPlatformIDs(0, null_mut(), &mut np) };
    if r != 0 || np == 0 {
        return Err(format!("no OpenCL platform (code {}, count {})", r, np));
    }
    let mut ps = vec![null_mut(); np as usize];
    ck(unsafe { clGetPlatformIDs(np, ps.as_mut_ptr(), null_mut()) }, "clGetPlatformIDs")?;
    let mut out = Vec::new();
    for (pi, &p) in ps.iter().enumerate() {
        let pname = text(|s, v, r| unsafe { clGetPlatformInfo(p, 0x0902, s, v, r) });
        let mut nd = 0u32;
        let r = unsafe { clGetDeviceIDs(p, 0xFFFF_FFFF, 0, null_mut(), &mut nd) };
        if r != 0 || nd == 0 {
            continue;
        }
        let mut ds = vec![null_mut(); nd as usize];
        if unsafe { clGetDeviceIDs(p, 0xFFFF_FFFF, nd, ds.as_mut_ptr(), null_mut()) } != 0 {
            continue;
        }
        for &d in &ds {
            let ty = num_u64(d, 0x1000);
            out.push(DeviceInfo {
                index: out.len(),
                platform: pi,
                platform_name: pname.clone(),
                name: text(|s, v, r| unsafe { clGetDeviceInfo(d, 0x102B, s, v, r) }),
                vendor: text(|s, v, r| unsafe { clGetDeviceInfo(d, 0x102C, s, v, r) }),
                is_gpu: ty & 4 != 0,
                type_bits: ty,
                version: text(|s, v, r| unsafe { clGetDeviceInfo(d, 0x102F, s, v, r) }),
                global_mem: num_u64(d, 0x101F),
                max_alloc: num_u64(d, 0x1010),
                dev: d,
            });
        }
    }
    Ok(out)
}

pub struct Buffer {
    m: Handle,
    pub len: usize,
}
impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe { clReleaseMemObject(self.m) };
    }
}

pub struct Session {
    ctx: Handle,
    queue: Handle,
    prog: Handle,
    kernel: Handle,
    dim3: bool,
    pub planes: bool,
}
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            clReleaseKernel(self.kernel);
            clReleaseProgram(self.prog);
            clReleaseCommandQueue(self.queue);
            clReleaseContext(self.ctx);
        }
    }
}

impl Session {
    /// Context, queue, and the program built with no options. On a build error the
    /// message holds the device's build log.
    pub fn new(d: &DeviceInfo, source: &str, kernel_name: &str) -> Result<Session, String> {
        let mut err = 0i32;
        let ctx = unsafe { clCreateContext(null(), 1, &d.dev, null(), null_mut(), &mut err) };
        ck(err, "clCreateContext")?;
        let queue = unsafe { clCreateCommandQueue(ctx, d.dev, 0, &mut err) };
        ck(err, "clCreateCommandQueue")?;
        let src_ptr = source.as_ptr();
        let src_len = source.len();
        let prog = unsafe { clCreateProgramWithSource(ctx, 1, &src_ptr, &src_len, &mut err) };
        ck(err, "clCreateProgramWithSource")?;
        let r = unsafe { clBuildProgram(prog, 1, &d.dev, null(), null(), null_mut()) };
        if r != 0 {
            let log = text(|s, v, rr| unsafe { clGetProgramBuildInfo(prog, d.dev, 0x1183, s, v, rr) });
            return Err(format!("build failed (code {}). Build log:\n{}", r, log));
        }
        let mut name = kernel_name.as_bytes().to_vec();
        name.push(0);
        let kernel = unsafe { clCreateKernel(prog, name.as_ptr(), &mut err) };
        ck(err, "clCreateKernel")?;
        Ok(Session { ctx, queue, prog, kernel, dim3: kernel_name != "spread", planes: kernel_name == "spread_planes" })
    }

    pub fn buffer(&self, len_i64: usize) -> Result<Buffer, String> {
        let mut err = 0i32;
        let m = unsafe { clCreateBuffer(self.ctx, 1, len_i64 * 8, null_mut(), &mut err) };
        ck(err, "clCreateBuffer")?;
        if POISON.load(std::sync::atomic::Ordering::Relaxed) {
            let junk = vec![0x5Au8; (len_i64 * 8).max(8)];
            ck(unsafe { clEnqueueWriteBuffer(self.queue, m, 1, 0, junk.len(), junk.as_ptr() as *const c_void, 0, null(), null_mut()) }, "poison")?;
        }
        Ok(Buffer { m, len: len_i64 })
    }

    pub fn write(&self, b: &Buffer, data: &[i64]) -> Result<(), String> {
        assert!(data.len() <= b.len);
        ck(unsafe {
            clEnqueueWriteBuffer(self.queue, b.m, 1, 0, data.len() * 8, data.as_ptr() as *const c_void,
                                 0, null(), null_mut())
        }, "clEnqueueWriteBuffer")
    }

    pub fn read(&self, b: &Buffer, data: &mut [i64]) -> Result<(), String> {
        assert!(data.len() <= b.len);
        ck(unsafe {
            clEnqueueReadBuffer(self.queue, b.m, 1, 0, data.len() * 8, data.as_mut_ptr() as *mut c_void,
                                0, null(), null_mut())
        }, "clEnqueueReadBuffer")
    }

    pub fn finish(&self) -> Result<(), String> {
        ck(unsafe { clFinish(self.queue) }, "clFinish")
    }

    pub fn flush(&self) -> Result<(), String> {
        ck(unsafe { clFlush(self.queue) }, "clFlush")
    }

    /// Blocking write of `data` at element offset `off`.
    pub fn write_at(&self, b: &Buffer, off: usize, data: &[i64]) -> Result<(), String> {
        assert!(off + data.len() <= b.len);
        ck(unsafe {
            clEnqueueWriteBuffer(self.queue, b.m, 1, off * 8, data.len() * 8, data.as_ptr() as *const c_void,
                                 0, null(), null_mut())
        }, "clEnqueueWriteBuffer")
    }

    /// Blocking read into `data` from element offset `off`.
    pub fn read_at(&self, b: &Buffer, off: usize, data: &mut [i64]) -> Result<(), String> {
        assert!(off + data.len() <= b.len);
        ck(unsafe {
            clEnqueueReadBuffer(self.queue, b.m, 1, off * 8, data.len() * 8, data.as_mut_ptr() as *mut c_void,
                                0, null(), null_mut())
        }, "clEnqueueReadBuffer")
    }

    /// One enqueue of `spread_band` over (w, hb, k); not waited for.
    pub fn band(&self, inp: &Buffer, out: &Buffer, num: &Buffer, halo: &Buffer, edge: &Buffer, w: i32,
                hb: i32, k: i32, shift: i32, mask: i64, has_up: i32, has_dn: i32) -> Result<(), String> {
        unsafe {
            let kn = self.kernel;
            let sz = std::mem::size_of::<Handle>();
            ck(clSetKernelArg(kn, 0, sz, &inp.m as *const Handle as *const c_void), "arg0")?;
            ck(clSetKernelArg(kn, 1, sz, &out.m as *const Handle as *const c_void), "arg1")?;
            ck(clSetKernelArg(kn, 2, sz, &num.m as *const Handle as *const c_void), "arg2")?;
            ck(clSetKernelArg(kn, 3, sz, &halo.m as *const Handle as *const c_void), "arg3")?;
            ck(clSetKernelArg(kn, 4, sz, &edge.m as *const Handle as *const c_void), "arg4")?;
            ck(clSetKernelArg(kn, 5, 4, &w as *const i32 as *const c_void), "arg5")?;
            ck(clSetKernelArg(kn, 6, 4, &hb as *const i32 as *const c_void), "arg6")?;
            ck(clSetKernelArg(kn, 7, 4, &k as *const i32 as *const c_void), "arg7")?;
            ck(clSetKernelArg(kn, 8, 4, &shift as *const i32 as *const c_void), "arg8")?;
            ck(clSetKernelArg(kn, 9, 8, &mask as *const i64 as *const c_void), "arg9")?;
            ck(clSetKernelArg(kn, 10, 4, &has_up as *const i32 as *const c_void), "arg10")?;
            ck(clSetKernelArg(kn, 11, 4, &has_dn as *const i32 as *const c_void), "arg11")?;
            let global = [w as usize, hb as usize, k as usize];
            ck(clEnqueueNDRangeKernel(self.queue, kn, 3, null(), global.as_ptr(), null(), 0, null(),
                                      null_mut()), "clEnqueueNDRangeKernel")
        }
    }

    /// One enqueue of `spread(in, out, num, w, h, k, shift, mask)` over (w, h).
    pub fn spread(&self, inp: &Buffer, out: &Buffer, num: &Buffer, w: i32, h: i32, k: i32,
                  shift: i32, mask: i64) -> Result<(), String> {
        unsafe {
            let kn = self.kernel;
            let sz = std::mem::size_of::<Handle>();
            ck(clSetKernelArg(kn, 0, sz, &inp.m as *const Handle as *const c_void), "arg0")?;
            ck(clSetKernelArg(kn, 1, sz, &out.m as *const Handle as *const c_void), "arg1")?;
            ck(clSetKernelArg(kn, 2, sz, &num.m as *const Handle as *const c_void), "arg2")?;
            ck(clSetKernelArg(kn, 3, 4, &w as *const i32 as *const c_void), "arg3")?;
            ck(clSetKernelArg(kn, 4, 4, &h as *const i32 as *const c_void), "arg4")?;
            ck(clSetKernelArg(kn, 5, 4, &k as *const i32 as *const c_void), "arg5")?;
            ck(clSetKernelArg(kn, 6, 4, &shift as *const i32 as *const c_void), "arg6")?;
            ck(clSetKernelArg(kn, 7, 8, &mask as *const i64 as *const c_void), "arg7")?;
            let global = [w as usize, h as usize, k as usize];
            let dim = if self.dim3 { 3 } else { 2 };
            ck(clEnqueueNDRangeKernel(self.queue, kn, dim, null(), global.as_ptr(), null(), 0, null(),
                                      null_mut()), "clEnqueueNDRangeKernel")
        }
    }
}

// ---- E010: a program with several kernels, 1-D launches, buffers of any size ----

/// Bytes of buffers made through `Multi::buffer` so far (for the report of memory used).
pub static POISON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static ALLOC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Reads and writes of buffers between the processor and the card made through `Multi` (bytes), for E014 check D5.
pub static READ_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static WRITE_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub struct Buf {
    m: Handle,
    pub bytes: usize,
}
impl Drop for Buf {
    fn drop(&mut self) {
        unsafe { clReleaseMemObject(self.m) };
    }
}

pub enum Arg<'a> {
    B(&'a Buf),
    I32(i32),
    I64(i64),
    U64(u64),
    /// local memory of this many bytes
    Local(usize),
}

pub struct Multi {
    ctx: Handle,
    queue: Handle,
    prog: Handle,
    kernels: Vec<Handle>,
}
impl Drop for Multi {
    fn drop(&mut self) {
        unsafe {
            for &k in &self.kernels {
                clReleaseKernel(k);
            }
            clReleaseProgram(self.prog);
            clReleaseCommandQueue(self.queue);
            clReleaseContext(self.ctx);
        }
    }
}

impl Multi {
    pub fn new(d: &DeviceInfo, source: &str, names: &[&str]) -> Result<Multi, String> {
        let mut err = 0i32;
        let ctx = unsafe { clCreateContext(null(), 1, &d.dev, null(), null_mut(), &mut err) };
        ck(err, "clCreateContext")?;
        let queue = unsafe { clCreateCommandQueue(ctx, d.dev, 0, &mut err) };
        ck(err, "clCreateCommandQueue")?;
        let src_ptr = source.as_ptr();
        let src_len = source.len();
        let prog = unsafe { clCreateProgramWithSource(ctx, 1, &src_ptr, &src_len, &mut err) };
        ck(err, "clCreateProgramWithSource")?;
        let r = unsafe { clBuildProgram(prog, 1, &d.dev, null(), null(), null_mut()) };
        if r != 0 {
            let log = text(|s, v, rr| unsafe { clGetProgramBuildInfo(prog, d.dev, 0x1183, s, v, rr) });
            return Err(format!("build failed (code {}). Build log:\n{}", r, log));
        }
        let mut kernels = Vec::new();
        for n in names {
            let mut name = n.as_bytes().to_vec();
            name.push(0);
            let k = unsafe { clCreateKernel(prog, name.as_ptr(), &mut err) };
            ck(err, "clCreateKernel")?;
            kernels.push(k);
        }
        Ok(Multi { ctx, queue, prog, kernels })
    }

    pub fn buffer(&self, bytes: usize) -> Result<Buf, String> {
        let mut err = 0i32;
        let m = unsafe { clCreateBuffer(self.ctx, 1, bytes.max(8), null_mut(), &mut err) };
        ck(err, "clCreateBuffer")?;
        ALLOC.fetch_add(bytes.max(8) as u64, std::sync::atomic::Ordering::Relaxed);
        if POISON.load(std::sync::atomic::Ordering::Relaxed) {
            // `--poison`: every new buffer starts full of 0x5A bytes, so that a read of something not
            // yet written shows in the result
            let junk = vec![0x5Au8; bytes.max(8)];
            ck(unsafe { clEnqueueWriteBuffer(self.queue, m, 1, 0, junk.len(), junk.as_ptr() as *const c_void, 0, null(), null_mut()) }, "poison")?;
        }
        Ok(Buf { m, bytes })
    }

    pub fn write_i64(&self, b: &Buf, data: &[i64]) -> Result<(), String> {
        WRITE_BYTES.fetch_add((data.len() * 8) as u64, std::sync::atomic::Ordering::Relaxed);
        assert!(data.len() * 8 <= b.bytes);
        ck(unsafe {
            clEnqueueWriteBuffer(self.queue, b.m, 1, 0, data.len() * 8, data.as_ptr() as *const c_void,
                                 0, null(), null_mut())
        }, "clEnqueueWriteBuffer")
    }

    pub fn write_u32(&self, b: &Buf, data: &[u32]) -> Result<(), String> {
        WRITE_BYTES.fetch_add((data.len() * 4) as u64, std::sync::atomic::Ordering::Relaxed);
        assert!(data.len() * 4 <= b.bytes);
        ck(unsafe {
            clEnqueueWriteBuffer(self.queue, b.m, 1, 0, data.len() * 4, data.as_ptr() as *const c_void,
                                 0, null(), null_mut())
        }, "clEnqueueWriteBuffer")
    }

    pub fn read_i64(&self, b: &Buf, data: &mut [i64]) -> Result<(), String> {
        READ_BYTES.fetch_add((data.len() * 8) as u64, std::sync::atomic::Ordering::Relaxed);
        assert!(data.len() * 8 <= b.bytes);
        ck(unsafe {
            clEnqueueReadBuffer(self.queue, b.m, 1, 0, data.len() * 8, data.as_mut_ptr() as *mut c_void,
                                0, null(), null_mut())
        }, "clEnqueueReadBuffer")
    }

    pub fn read_u32(&self, b: &Buf, data: &mut [u32]) -> Result<(), String> {
        READ_BYTES.fetch_add((data.len() * 4) as u64, std::sync::atomic::Ordering::Relaxed);
        assert!(data.len() * 4 <= b.bytes);
        ck(unsafe {
            clEnqueueReadBuffer(self.queue, b.m, 1, 0, data.len() * 4, data.as_mut_ptr() as *mut c_void,
                                0, null(), null_mut())
        }, "clEnqueueReadBuffer")
    }

    pub fn finish(&self) -> Result<(), String> {
        ck(unsafe { clFinish(self.queue) }, "clFinish")
    }

    pub fn flush(&self) -> Result<(), String> {
        ck(unsafe { clFlush(self.queue) }, "clFlush")
    }

    /// Set the arguments of kernel `k` and enqueue it over `global` work items (not waited for).
    pub fn launch(&self, k: usize, args: &[Arg], global: usize) -> Result<(), String> {
        self.launch_nd(k, args, &[global])
    }

    /// The same over a 1-, 2- or 3-dimensional range of work items.
    pub fn launch_nd(&self, k: usize, args: &[Arg], global: &[usize]) -> Result<(), String> {
        self.launch_local(k, args, global, &[])
    }

    /// The same with a work-group size (each global size must be a multiple of it).
    pub fn launch_local(&self, k: usize, args: &[Arg], global: &[usize], local: &[usize]) -> Result<(), String> {
        unsafe {
            let kn = self.kernels[k];
            let sz = std::mem::size_of::<Handle>();
            for (i, a) in args.iter().enumerate() {
                let r = match a {
                    Arg::B(b) => clSetKernelArg(kn, i as u32, sz, &b.m as *const Handle as *const c_void),
                    Arg::I32(v) => clSetKernelArg(kn, i as u32, 4, v as *const i32 as *const c_void),
                    Arg::I64(v) => clSetKernelArg(kn, i as u32, 8, v as *const i64 as *const c_void),
                    Arg::U64(v) => clSetKernelArg(kn, i as u32, 8, v as *const u64 as *const c_void),
                    Arg::Local(bytes) => clSetKernelArg(kn, i as u32, *bytes, null()),
                };
                ck(r, "clSetKernelArg")?;
            }
            let g: Vec<usize> = global.iter().map(|v| (*v).max(1)).collect();
            let lp = if local.is_empty() { null() } else { local.as_ptr() };
            ck(clEnqueueNDRangeKernel(self.queue, kn, g.len() as u32, null(), g.as_ptr(), lp, 0, null(),
                                      null_mut()), "clEnqueueNDRangeKernel")
        }
    }
}
