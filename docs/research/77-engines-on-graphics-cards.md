# Research note 77: engines on graphics cards (GPUs): structure, speed, repeatability, toolkits, two cards

**What was asked, and what was read.** Six questions from the owner: how particle, discrete-element (DEM) and cell-based codes are structured for a graphics card; what speed-ups they report; which of them state exact repeatability and what breaks it; which toolkits exist and what each page says; how a simulation is split over two cards; and what in the simulation's own design decides speed. The note reports what sources say. It designs and recommends nothing. Notes 72 (speed and exact repeatability) and 76 (adhesion and bonds) are cited, not repeated. Our own measurements (E003, E005) are cited as ours and are not sources about other systems. Today is 2 Dec 2026.

**Tags.** `[full]` = full text of the paper or page, as far as stated. `[page]` = documentation or web page opened through the fetch tool, which returns an extract made by a small model, not the raw page; where it said the page was longer than it read, the characters read are given. `[abstract]` = abstract page only. `[snippet]` = a search-result summary, not the source text. `[note72]` = taken from note 72, which read it. `[recalled]` = recalled, not read. Grades: Established, Demonstrated (named study), Reported (one source, not checked), Argued, Not shown, Not found.

**Access problems.** Five PDFs (Green 2010, Hesam 2021, FLAME GPU 2, Tinker-HP, Shanmugavelu 2024) came back from the fetch tool as binary; the tool saved its own copy and I converted that copy to text locally with `pdftotext`. Nothing else was downloaded. Refused or failed and not worked around: ya||a paper (access denied), Shaw et al. 2009 Anton paper (HTTP 403), PyBONDEM-GPU (HTTP 403), one MDPI mirror and the Illinois abstract page (certificate errors), the NVIDIA SC11 multi-GPU slides (binary, not converted), two Warp and Taichi sub-pages (404). Several claims below are therefore snippet-level; each is marked.

---

## 1. How these simulations are structured for a card

### 1.1 Neighbour search

| System (year) | Method | Read as |
|---|---|---|
| Green, NVIDIA whitepaper "Particle Simulation using CUDA", v1.0 Sept 2007, v1.3 May 2010 | Uniform grid, cell size = particle diameter, rebuilt from scratch every step. Each particle is put in one cell by its centre ("loose grid") and checks the 3 x 3 x 3 = 27 cells around it. Two ways to build: (a) atomic counters plus fixed maximum particles per cell; (b) a (cell hash, particle id) pair per particle, radix-sorted by hash, then a kernel marks where each cell starts. Positions and velocities are also reordered into sorted order | `[full]` |
| Harada, GPU Gems 3 ch. 29, 2007 | Grid in a "flat" 3D texture, voxel = particle diameter, up to 4 particle ids per voxel written by four render passes; 27 voxels searched. No sort | `[page]` |
| HOOMD-blue 1.0 MPI paper (Glaser et al. 2015) | Cell list built with atomics; neighbour list stored as one row per particle, filled by intra-warp stream compaction; 1 to 32 threads per particle chosen by an auto-tuner | `[page]` (ar5iv, whole text) |
| HOOMD-blue 2.x paper (Anderson et al. 2020) | Cell list (atomics) or a bounding-volume tree, which the paper says is faster for size ratios of 2:1 or more | `[page]` |
| Chrono::GPU (Fang et al. 2021, Processes 9:1813) | Linked cells ("subdomains") of 3.5 particle diameters; one subdomain per CUDA block of threads, its elements loaded to shared memory; each particle touches at most 8 subdomains; 60 to 100 elements per subdomain in packed material | `[page]` (first 100,000 of 124,538 characters) |
| BioDynaMo GPU (Hesam et al. 2021) | Uniform grid; agent data sorted along a space-filling curve | `[full]` |
| GPU DEM, Titan V (2022, Appl. Sci. 12:3107) | Coarse cells of 2 x largest radius, fine cells smaller than 2 x smallest radius so each holds at most one particle; the sparse list is compacted to a dense one; contact pair list rebuilt only every few steps, count chosen by trial | `[page]` |
| FLAME GPU 2 (Richmond et al. 2023) | "Spatial messaging": agents write messages, then read nearby ones through a grid built each step; a "sort frequency" parameter controls how often the order is refreshed | `[full]` |
| LAMMPS GPU package | Neighbour lists "can be built on the CPU or on the GPU" | `[page]` (docs git date 13 Nov 2026) |

Fixed capacity appears in four forms: a fixed maximum per cell (Green, Harada: argued from non-overlap, 4 per cell in 3D), one particle per fine cell (GPU DEM), one row per particle (HOOMD), and a geometric cap on neighbours (PhysiCell `[note72]`). Grade for "uniform grid, sorted or compacted, is the standard method": Established (six independent codes above, full text or page).

Sorting versus atomics, same-paper comparison: Green states that on most hardware the sort-based grid is fastest, because it improves memory coherence and reduces divergence between threads in a warp, and that the atomic build is more sensitive to how particles are distributed `[full]`. Grade: Demonstrated (one author, no numbers given for the comparison).

### 1.2 Contacts and persistent bonds between pairs

- **Contacts are recomputed, not stored, in most codes read.** Harada recomputes spring-dashpot forces each iteration `[page]`; Green recomputes DEM collisions each step `[full]`. Where tangential memory is needed, Chrono::GPU accumulates tangential displacement over the life of a contact and stores "friction history", which makes its checkpoint files large; the in-memory layout of that history is not described `[page]`. The GPU DEM paper carries shear force between steps by rotating the old value with the change of contact normal, with no dedicated structure described `[page]`. Grade: Demonstrated for these two; layout Not found.
- **Bonds as a list of pairs.** HOOMD-blue stores a bond as an unordered pair of particle IDs plus a type number; angles and dihedrals use the same generic group template. Bonds can be added or removed during a run. A bond lives on the domain that owns its particles and migrates with them; when one member crosses a domain boundary the bond is kept on both sides, and bonded ghost particles are sent to the neighbours listed in a per-domain "rank table". A bond cannot span more than two domains, so its length is effectively limited to half a domain `[page]` (Glaser 2015). Grade: Demonstrated (HOOMD-blue).
- Titan (mass-spring, CUDA) stores each spring-to-mass link twice, once per access direction `[note72]`. Tinker-HP computes bonded forces in the same way as non-bonded ones, "simpler" `[full]`.
- **Bond formation by neighbour search.** MATILDA.FT (arXiv 2302.02474) uses a separate neighbour list for dynamic bonding, filled only for donor particles and filtered to acceptors, to avoid thread divergence `[snippet]`. Grade: Reported.
- A GPU bonded-particle DEM exists (PyBONDEM-GPU, Numba-CUDA, 2021); its page returned 403, so its storage and speeds are `[snippet]`: Not read. No source read compares bond-storage layouts with numbers (Not found).

### 1.3 Forces without two threads writing the same place

Three patterns, each seen in a source read:

1. **Each particle gathers its own sum; nothing is written to another particle.** Green: each particle loops over 27 cells and changes only its own velocity `[full]`. HOOMD: w threads (power of two up to 32) share one particle's neighbours and combine with an intra-warp reduction before one write `[page]`. LAMMPS KOKKOS default on GPUs is full neighbour lists with the Newton flag off, i.e. each pair computed twice; the page adds that with half lists CUDA always uses atomic operations `[page]` (docs for LAMMPS 11 Feb 2026, Kokkos 5.0.2). Grade: Established.
2. **Atomic adds.** Tinker-HP uses atomic updates for the charge grid and for energy `[full]`. BioDynaMo's GPU kernel needed atomics to build shared structures and the text blames them for stalls; the text says the redesigned version was 28% slower `[full]` (the sentence is partly garbled in the text extraction). Grade: Demonstrated.
3. **Conflict resolution by a second pass.** FLAME GPU 2 names a hierarchical sub-model that resolves competing claims on a resource inside a step, "which would otherwise introduce race conditions" `[full]`.

Double buffering: Green stores positions in two arrays so that updating one does not disturb particles not yet processed `[full]`. FLAME GPU 2 describes the state-based model as "inherently parallel" `[full]`.

### 1.4 Data layout

- HOOMD-blue keeps particle data "in a structure of dense arrays" for the communication kernels; after migration, holes are removed by a scan-based stream compaction and new particles are appended, about every 5 to 20 steps when the neighbour list is rebuilt `[page]`. FLAME GPU 2 stores each agent variable as its own array, "to promote efficient memory coalescing" `[full]`. Green uses `float4` arrays (position and velocity packed to 16 bytes) `[full]`. The GPU DEM paper does not say which layout it uses `[page]`.
- Grade: structure of arrays is Established as the layout in two of the full-text systems (HOOMD, FLAME GPU 2); Green's `float4` is an array of 16-byte records, not a split by field.
- Our own E003 result (not a source): one block of memory per species gave about 9.6 thousand million updates per second at any number of species, against 612 million at 16 species for one piece of work per cell.

---

## 2. Reported speed-ups

Each row says what the comparison is against. "Core" = one processor core; "socket/node" = many cores. Cards are as stated by the source.

| Source, year | Card | Compared against | Size | Reported |
|---|---|---|---|---|
| Harada, GPU Gems 3, 2007 `[page]` | GeForce 8800 GTX | No processor comparison read | 65,536 particles (rigid bodies); 1,048,576 SPH particles | 168 and 152 iterations/s for the two rigid scenes; SPH 1.2 iterations/s |
| Green, 2010 `[full]` | GTX 280; GTX 480 | No processor comparison | 65,536 colliding particles | about 175 and about 460 frames/s (2.5 times between card generations) |
| Anderson et al., HOOMD, 2008 `[snippet]` | not read | "30 processor core cluster"; later abstracts "about 60 times" a single core, "80 to 100 times" for a newer card | not read | Reported only; the paper was not opened |
| Glaser et al., HOOMD-blue 1.0, 2015 `[page]` | GPU model not given in the text read | one 16-core AMD 6276 CPU per node | 430,080 particles (polymer brush) | 12.5 times, node against node |
| Anderson et al., HOOMD-blue 2.6, 2020 `[page]` | V100 | 24-core Xeon Platinum 8160, whole socket pair | 64,000 Lennard-Jones particles, double precision | 275 against 16.1 million particle steps/s, about 17 times (my division); hard-particle Monte Carlo 132 against 20.8 million moves/s, about 6 times; "an order of magnitude" from about 4,000 particles per GPU |
| Hesam et al. (BioDynaMo), 2021 `[full]` | V100 (system B); GTX 1080 Ti (system A) | Xeon Gold 6130, 4 to 64 threads; and serial | up to benchmark B densities | 160 to 232 times against 4 threads; 71 to 113 times against 64 threads; the first, unoptimised GPU version 7.9 times the 20-thread baseline (system A) |
| GPU DEM, Titan V, 2022 `[page]` | Titan V | one core of an i7-6850K; also 10 OpenMP threads | 3,920 to 4,997,600 particles | average 84 times against one core (33 at 3,920 particles); OpenMP 10 threads reached at most 5.7 times |
| Chrono::GPU, 2021 `[page]` | A100, V100 | none stated | up to 123 million particles on one A100 | A100 more than 2 times V100; "well below 1 h per 1 million particles and 1 s of simulation time", step 1e-5 s |
| FLAME GPU 2, 2023 `[full]` | V100 (32 GB) | a baseline GPU implementation | up to 200 million circle agents on one card | 3.5 and 10 times (abstract) for ensembles and concurrency; the conclusion of the same paper says up to 8 and up to 14 times |
| Titan, 2022 `[note72]` | V100, 1080 Ti, GTX 1070 | i7-8700K, 6 cores | up to about 77,000 springs per device | GPUs 10 to 100 times in updates/s (GTX 1070 328 million, 1080 Ti 492 million, V100 1.12 thousand million, against 23.4 million) |
| GPU cellular Potts, 2023 `[note72]` | Titan V | serial CPU code; Morpheus | tissue scale | 600 times against serial 3D; 3,500 times against the authors' CPU code |
| PhysiCell OpenACC (Stack et al. 2022) `[snippet]` | A100 | serial EPYC 7742; and 64-core EPYC 7742 | diffusion solver only | about 40 times against serial; 9 times against 64 cores |
| cellGPU (arXiv 1702.02939) `[snippet]` | not read | CPU codes | large systems | "up to three orders of magnitude" |

What the table shows: against one core, 60 to 600 times; against a whole socket or node, 6 to 17 times (HOOMD 2015 and 2020, BioDynaMo 64 threads, DEM against 10 threads about 15 times by my division of 84 by 5.7). Grade: Demonstrated for each row; a speed-up against one core is not comparable to one against many cores. No source read measures a card of the GTX 1650 class (4 GB, Turing, 2019); the nearest are GTX 1070 and 1080 Ti (Titan, BioDynaMo). The 17 times of E003 (card against six processor threads, grid law, 64-bit integers) falls inside the node-level range above.

Size at which a card pays: HOOMD-blue says an order of magnitude over a socket needs about 4,000 particles per GPU for molecular dynamics and tens of thousands per GPU for hard-particle Monte Carlo `[page]`. FLAME GPU 2 reports that small simulations leave a card under-used and that ensembles raise use by up to 8 times `[full]`. Chrono::GPU is linear up to 123 million particles and slows noticeably beyond, when memory runs out `[page]`.

---

## 3. Exact repeatability on cards

### 3.1 What each system states

| System | Statement | Conditions | Read as |
|---|---|---|---|
| HOOMD-blue 1.0 (2015) | Its communication algorithm uses no atomics and "is fully deterministic"; its cell-list algorithm uses atomics, so "overall execution is therefore non-deterministic" | same text | `[page]` |
| HOOMD-blue 2.x paper and 2026-era docs home page | No statement on determinism (only seeds) | | `[page]` |
| OpenMM 8.6 (docs (c) 2008-2025) | CUDA may compute forces "in ways that are not fully deterministic"; property `DeterministicForces=true` gives fully deterministic results "at the cost of a small decrease in performance"; single-precision CUDA is not deterministic for PME; OpenCL and double-precision CUDA are said to be deterministic for PME; none "guaranteed in future versions" | one platform | `[page]` |
| AMBER 24 performance page | "a given GPU model will produce the same results from the same input time and again" | same GPU model | `[page]` |
| AMBER GPU how-to (undated page, lists Amber26) | tests differ between machines because order of operations on a GPU is not well defined, SPFP precision is limited, and random generators vary across GPU hardware | | `[page]` |
| GROMACS 2026.4 | A trajectory is not reproducible in general; on GPUs the reduction of non-bonded forces has a non-deterministic summation order; `mdrun -reprod` removes the sources it can; observables converge instead | | `[page]` |
| LAMMPS KOKKOS and GPU pages (git 13 Nov 2026) | KOKKOS: no statement. GPU: three-body styles communicate more "to allow deterministic results" | | `[page]` |
| Hallock et al. 2014, multi-GPU reaction-diffusion (PMC4039640) | Random numbers seeded from the timestep and global lattice index make multi-GPU results match the single-GPU version bit for bit | domain split along z, GTX 680 and M2070 | `[page]` |
| Chrono::GPU, FLAME GPU 2, ya||a, Biocellion | No determinism statement found (FLAME GPU 2 full text searched: only reproducibility of its figures) | | `[page]`/`[full]` |

Grade: Established that the commonly used GPU codes are non-deterministic by default and offer a slower option. Demonstrated that bit-identical multi-GPU equals single-GPU (Hallock, one named study, same card type). Not found: any statement of bit-identity across NVIDIA and AMD cards by a particle or cell code.

### 3.2 What breaks it

- **Order of floating-point sums.** Established. Shanmugavelu et al. 2024 (arXiv 2408.05148 v3) measure run-to-run variability of GPU sums caused by non-associative addition `[full]`; the same paper finds an atomic-add-only sum about two orders of magnitude slower than the fastest implementations, and a deterministic pairwise implementation within 0.2% of the fastest non-deterministic one on V100 (7.8% on GH200); it concludes there is no reason to use non-deterministic atomic sums for speed `[full]`. Grade: Demonstrated (one study, sums of 4,194,304 FP64 numbers).
- **Atomic adds.** HOOMD (cell list) `[page]`; BioDynaMo notes atomics only for stalls `[full]`; Green's atomic grid build puts particles into cells in scheduling order, which changes the order inside a cell (my inference from the method; no source states it): Argued. Notes 72 add NVIDIA CCCL and OpenXLA statements.
- **Ties in sorting.** Not found in any source. Green sorts (cell hash, particle id) pairs, so equal cells are separable by id; that no two keys tie is Argued by the structure, not stated.
- **Driver, compiler, hardware.** AMBER: random-number differences across GPU hardware `[page]`. Notes 72: FMA contraction and library transcendental functions differ across machines. GROMACS lists processor type, compiler optimisation and library versions as factors `[page]`. FLAME GPU 2 reports that run-time compilation of agent functions changes speed (2 times for brute-force messages) `[full]`; a determinism consequence is not discussed.
- **Core or rank count and domain split.** GROMACS lists the number of cores because force accumulation order changes `[page]`.

### 3.3 Integer and fixed-point arithmetic for identical results

- **Tinker-HP GPU (Lagardere et al., arXiv 2011.01207) `[full]`.** Force accumulation in 64-bit integers ("fixed point"), 34 fractional bits (from the text; the 30 integer bits are from the search snippet in note 72). The text says fixing the decimal position limits precision but gives "deterministic operations"; on GeForce cards it was 8% faster on average than double-precision accumulation, because integer accumulation runs on the ordinary cores; on V100 there was no difference. Grade: Demonstrated. The determinism claim itself is not tested in the text read (no run-to-run comparison found by search of the text for "reproduc").
- **AMBER SPFP.** Single-precision evaluation with fixed-point accumulation; the Amber 14 page lists it as the "bitwise reproducible" model `[snippet]`; the Amber 24 page limits the claim to the same GPU model `[page]`. Grade: Demonstrated for the same GPU model; not across models (the how-to page says tests differ between machines).
- **Anton (D. E. Shaw Research).** The 2009 paper is said to state that custom fixed-point arithmetic gives results that are deterministic, time-reversible and independent of node count `[snippet; PDF returned 403]`. Slides say fixed-point addition is associative so order does not matter `[snippet]`. Grade: Reported. This is special hardware, not a card.
- **GRAPE-6** accumulated accelerations in 64-bit fixed point `[snippet, note 72]`. **HTMPC** gives bit-identical trajectories across rank counts with fixed-point sums, same architecture and compiler only `[note72]`. **MINT32** (ChemRxiv, January 2026, not peer reviewed) proposes 32-bit integer coordinates for molecular dynamics on GPUs `[snippet]`.
- **Games.** Fixed-point is the standard fix for cross-platform lockstep in real-time strategy games: a developer reports a 32-bit integer with 12 fractional bits because cross-platform play was impossible with floats; a GDC 2024 talk (Frontier) chose fixed-point and blocks non-deterministic types at compile time `[snippet: forum posts and GDC slide list]`. Box2D and Rapier achieve cross-platform floating-point determinism on processors `[note72]`. Grade: Reported (practitioner accounts). No GPU lockstep game physics was found.
- **Not found:** a published particle or cell simulation on a card whose whole state is integer, with a statement of bit-identity across NVIDIA and AMD cards. E003 (ours) is the only cross-vendor integer result known to this note, for a grid law with no pairs. Order independence of integer addition is arithmetic (Established); overflow is the stated cost in HTMPC `[note72]`.

---

## 4. Toolkits, from the newest pages opened

The fetch tool summarised each page; "not stated" means the extract did not contain it, not that the toolkit lacks it. Windows and both-vendor columns refer to an NVIDIA card plus an AMD integrated part on Windows 11, as on this PC; our own E003 measured OpenCL on both.

| Toolkit | 64-bit integers in kernels | NVIDIA + AMD integrated on Windows | Needs beyond the driver | Licence | Maintained | Page and date |
|---|---|---|---|---|---|---|
| CUDA | `atomicAdd` listed for `unsigned long long`, not signed `long long`; 64-bit integer types in kernels not addressed in the extract | NVIDIA only (install guide covers NVIDIA GPUs; AMD not addressed) | Visual Studio 2019, 2022 or 2026 (MSVC) for the build customisations; the driver is a separate download since CUDA 13.1 | proprietary `[recalled]` | Programming guide v13.5 | programming guide "last updated Oct 31, 2026"; install guide "Nov 02, 2026" |
| OpenCL | `long` is a signed 64-bit integer; macro `__opencl_c_int64` mandatory on full-profile devices; optional in 3.0 profiles; 64-bit atomics through extensions `cl_khr_int64_base_atomics`, `cl_khr_int64_extended_atomics` | Yes by our measurement E003 (GTX 1650 and AMD gfx90c, same fingerprints); the spec page does not say | the vendor driver's OpenCL loader (E003: already installed) | spec sources CC BY 4.0; published text under Khronos copyright | spec v3.1.2 | OpenCL C 3.0 unified spec, 17 Sep 2026 `[page]` (first 100,000 of 542,983 characters) |
| SYCL | not stated in the part read | not stated | depends on implementation | spec: not stated | spec revision 13 | SYCL 2020 spec, commit 2026-11-06 `[page]` (first 100,000 of 604,451 characters) |
| AdaptiveCpp (a SYCL implementation) | not stated | says "all major vendors"; lists install pages for LLVM, CUDA, ROCm, OpenCL, Level Zero, Vulkan, Metal; Windows not stated | not stated | not stated | page dates March 27, 2026 and March 7, 2024, unlabelled | `[page]` |
| Kokkos | not stated | backends CUDA, HIP, SYCL, HPX, OpenMP, threads; no OpenCL backend listed; Windows not stated | C++20 compiler | Apache-2.0 with LLVM exception | release 5.1.0 (date not stated); LAMMPS page cites Kokkos 5.0.2 and says CUDA 12.2+, HIP with ROCm 6.2.0+ | kokkos.org wiki and GitHub `[page]`, 2026 |
| Vulkan compute | feature `shaderInt64` (core 1.0) lets shaders use signed and unsigned 64-bit integers; `shaderBufferInt64Atomics` (core 1.2) enables 64-bit atomics on buffers; both are optional and must be enabled | not stated; whether each of the two devices reports the feature: not checked | the driver | not stated | spec "latest" | docs.vulkan.org features chapter, no date `[page]` (first 100,000 of 668,123 characters) |
| wgpu (Rust) with WGSL | WGSL core: only i32, u32, f32, f16 seen in the part read (not found in the first 100,000 of 465,558 characters; not ruled out). wgpu feature `SHADER_INT64` allows `i64` and `u64`, native only, on Vulkan, DX12 (DXC only) and Metal; `SHADER_INT64_ATOMIC_MIN_MAX` and `_ALL_OPS` for atomics, Vulkan and DX12 | Vulkan and DX12 backends listed; the two devices' support not checked | the driver; DX12 needs the DXC compiler for int64 | not stated | wgpu 30.0.2 | WGSL Candidate Recommendation Draft 28 Nov 2026 `[page]`; docs.rs wgpu 30.0.2, date not stated `[page]` |
| Taichi | not stated | backends CPU, CUDA, Vulkan, OpenGL 4.3+, Metal, WebAssembly (experimental); Windows listed | Python 3.6 to 3.10, 64-bit | Apache-2.0 | docs list v1.6.0 and a develop branch, footer 2023; release dates and recent commits not shown | `[page]` (GitHub readme; docs home) |
| NVIDIA Warp | not stated | NVIDIA GPUs (Turing sm_75 or newer) and CPU; AMD not stated; Windows wheels | `pip install warp-lang`; R580 or newer driver for the CUDA 13.4 wheels | not stated | Warp 1.20.0, (c) 2022-2026 | nvidia.github.io/warp/stable `[page]`, no date |
| ArrayFire | not stated; the page lists 8, 16 and 32-bit integers only | backends CUDA, oneAPI, OpenCL, CPU; Windows binary installers stated | not stated | BSD-3-Clause | releases section empty, 6,278 commits, 299 open issues | arrayfire.org docs and GitHub `[page]`, no date |
| Rust crates | | | | | | |
| `ocl` 0.19.7 | via OpenCL | via OpenCL | not stated | not stated | no date shown | docs.rs `[page]` |
| `opencl3` 0.12.4 | via OpenCL 3.0 | via OpenCL | not stated | Apache-2.0 | no date shown | docs.rs `[page]` |
| `cubecl` (Tracel) | not stated | CUDA, HIP, wgpu (Vulkan, WebGPU), Metal, CPU; DX12 not stated | Rust 1.95 or later | MIT or Apache-2.0 | releases section empty | GitHub `[page]` |
| `cust`, `rust-gpu`, `vulkano`, `ash` | | | | | | `[recalled, not read]` |

Our own E003 measurement (not a documentation claim): OpenCL with 64-bit integers compiled and gave identical results on the GTX 1650 (4,095 MiB) and the AMD part (gfx90c, shares main memory), with nothing installed beyond the drivers. Grades: Established for the OpenCL `long` definition and the Vulkan and wgpu feature statements as pages say; Not shown for any claim about this PC's Vulkan driver reports.

---

## 5. Using two cards at once

**One simulation across cards: domain decomposition with halo exchange.**
- Hallock et al. (2014): the lattice is cut into slabs along z, one per GPU, each with halo sites computed redundantly so diffusion needs no communication; halo data goes by peer-to-peer copy if the cards can, otherwise through host memory; two CUDA streams overlap copies with compute. A 32 kB transfer averaged 4.7 microseconds; barrier synchronisation was about 14% of a step on 4 GPUs for a small lattice. Speed-ups: 4 GTX 680, 16 nm lattice: 2.84, 3.30, 3.78, 3.91 for four systems of 40,000 to 10,240,000 particles; 8 Tesla M2070: 1.56 to 6.79 (eight cards gave no gain below 64 cubic micrometres). Results equal the single-GPU run bit for bit `[page]`. Grade: Demonstrated.
- HOOMD-blue 1.0 (2015): strong scaling "essentially ideal" to 32 GPUs on 10,976,000 particles; 70% efficiency at about 200,000 particles per GPU; efficiency near 1 needs about a million or more particles per GPU; a polymer system saturated at 32 GPUs with 13,440 particles per GPU, speed-up about 32 over one GPU; two ranks look inefficient because communication is switched on; weak scaling to 3,375 GPUs, 108 million particles `[page]`. Grade: Demonstrated.
- Tinker-HP: the small DHFR system "too small to scale out" because MPI communication outweighs compute; larger systems scale; the text contrasts about 100 Gb/s card-to-card links with 16 Gb/s PCIe to host, and a node's full bandwidth is only reached using the whole node `[full]`.
- GROMACS 2026.4: multiple GPUs by domain decomposition, one GPU per domain; with GPU-resident update and direct card communication one rank per GPU is typically best; dynamic load balancing is not compatible with GPU-resident mode `[page]`. LAMMPS GPU: one MPI task cannot use more than one GPU, several tasks may share one (2 to 10 per card suggested) `[page]`. OpenMM: `DeviceIndex` list to split work, determinism of multi-GPU not discussed `[page]`.
- AMBER: up to 4 GPUs in a node were possible in the Amber 14/16 era "far from ideal"; as of Amber 18, with GPUs from 2018 on, little benefit beyond one GPU; more than 2 GPUs switches peer-to-peer off `[page]`. Grade: Reported (one vendor-maintained page).
- GPU cellular Potts (2023): four RTX 2080 Ti gave a further 2.3 times over one card `[note72]`.

**Cards of unequal speed.** Hallock et al. rebalance slab sizes at intervals from measured per-GPU step times, subject to each card's memory and thread-block size; on two Tesla K20c plus two Quadro 7000, balancing raised throughput from 1.6 to 2.1 simulated seconds per hour, 32% `[page]`. Grade: Demonstrated (one study, cards from one vendor). Not found: any report of one simulation split across an NVIDIA card and an AMD card, or across a discrete card and an integrated part that shares main memory. A search snippet of a survey on halo exchange says GROMACS halo exchange can take over half of wall time at peak step rates and that GPU-initiated exchange gave 1.5 times (one node) and 2 times (several nodes) `[snippet]`.

**Separate simulations, one per card.** AMBER's page says several small simulations on one card raise total throughput, each running faster than half its single speed, best with CUDA MPS on Volta and Turing; the benefit vanishes above about 100,000 atoms `[page]`. FLAME GPU 2: ensembles of 60 simulations raise device use up to 8 times for small populations `[full]`. GROMACS names `-multidir` only in the context of communication limits `[page]`. No source read reports scaling of independent runs over unequal cards (Not found); independent runs need no exchange, so the topic is the sum of speeds (Argued; no source states it for unequal cards).

---

## 6. What the sources say decides speed in the design

| Lever | What was reported | Read as |
|---|---|---|
| Sort particles by cell or space-filling curve | BioDynaMo GPU: sorting along a space-filling curve made the kernel 2.6 times faster than the previous GPU version (527 against 199 in the text's units); Green: sort-based grid fastest on most hardware, reorder positions and velocities too | `[full]` |
| Precision and memory traffic | BioDynaMo: changing state from doubles to floats gave the speed-up the text expected from halving memory traffic (about 2) on a GTX 1080 Ti, whose double-precision rate is 0.354 against 11.34 TFLOPS single; the text concludes the kernel is limited by memory bandwidth. Tinker-HP: integer accumulation 8% faster than double on GeForce. The GPU DEM paper used double because single was too coarse for tiny particles | `[full]`/`[page]` |
| Keep data on the card | BioDynaMo offloads only the mechanical-force step and keeps the rest on the processor; the text names this as a limit (diffusion runs on processor) and other GPU codes as fully resident, which limits agent state by card memory; GROMACS has GPU-resident update and notes frequent energy or virial output has "a large overhead"; our E003: moving 256 MB to and from the card costs 48 and 42 to 45 ms | `[full]`/`[page]`; E003 is ours |
| Fixed-size data, flat arrays | Fixed per-cell capacity (Green), one row per particle (HOOMD), dense arrays with scan compaction (HOOMD); FLAME GPU 2 reports 2 times from run-time compilation that fixes variable-to-memory mapping and registers | `[page]`/`[full]` |
| Avoid atomics | LAMMPS default on GPUs is computing each pair twice to avoid them; Shanmugavelu et al.: deterministic sums were as fast or slightly slower than atomic sums; BioDynaMo atomics cause stalls | `[page]`/`[full]` |
| Rebuild interval of lists | HOOMD rebuilds every about 5 to 20 steps; GPU DEM rebuilds contact lists every few steps by trial; Green rebuilds the grid every step, "constant regardless of how particles move" | `[page]`/`[full]` |
| Work per card | Under about 4,000 particles per GPU (HOOMD) or a few thousand agents (FLAME GPU 2) a card is under-used; ensembles or concurrent species raise use up to 8 and 14 times | `[page]`/`[full]` |
| Time step | PhysiCell uses nested steps (diffusion 0.01, mechanics 0.1, phenotype 6 minutes), Evolution Gym 30 physics sub-steps per control step `[note72]`; Tinker-HP: a multi-time-step integrator allows up to a 10 fs step against 2 fs and about 2 times speed on one GPU (22.53 to 42.83 ns/day for DHFR, 0.57 to 1.11 for STMV) `[full]`; Chrono::GPU uses 1e-5 s. No source compares step size against stability for soft contact with no inertia (Not found) | mixed |
| Brute force against a grid | FLAME GPU 2: a grid beats brute-force messaging except at large radii, where brute force approaches grid speed when about 50% of all messages are examined by each agent | `[full]` |

Grade: sorting, memory bandwidth and avoiding transfers are Demonstrated by named studies; no source provides a controlled comparison of structure of arrays against array of structures with numbers (Not found for this card class; our E003 layout result is the only one in hand).

---

## What was not found

- Any speed or repeatability result for a particle or cell code on a GTX 1650 class card (4 GB, Turing) or on an AMD integrated part.
- Any report of one simulation split over an NVIDIA and an AMD card, or over a discrete and an integrated card; any report for unequal cards from different vendors.
- Any published particle or cell simulation on a card with integer-only state and a statement of bit-identity across vendors. Closest: Tinker-HP and AMBER SPFP (integer accumulation, same GPU model).
- A measured cost of the deterministic mode for a contact-and-bond code (OpenMM says "small", unquantified).
- A source comparing storage layouts for persistent bonds with numbers; PyBONDEM-GPU not readable.
- A determinism statement for Chrono::GPU, FLAME GPU 2, ya||a or Biocellion.
- Speed numbers for ya||a (paper blocked), Biocellion (original not opened; a later paper quotes 4.46 s per iteration on 4,096 cores `[snippet]`), PhysiCell on a card beyond its diffusion solver.
- 64-bit integer statements for Kokkos, SYCL, Taichi, Warp, ArrayFire and CubeCL in the extracts; WGSL and Vulkan pages only partly read.
- Licence for CUDA, SYCL, Vulkan, Warp, `ocl`, wgpu (the last recalled as MIT or Apache-2.0, not read); release dates for most crates and Kokkos.
- Whether this PC's two Vulkan drivers expose `shaderInt64` and 64-bit atomics (not checked; a local query would answer it).

## Sources, with how each was read

Full text (PDF converted locally from the fetch tool's saved copy): Green, "Particle Simulation using CUDA", NVIDIA, v1.3 May 2010; Hesam et al., "GPU Acceleration of 3D Agent-Based Biological Simulations", arXiv 2105.00039 (30 Apr 2021); Richmond et al., "FLAME GPU 2", Softw Pract Exp 2023, DOI 10.1002/spe.3207; Lagardere et al., Tinker-HP on GPUs, arXiv 2011.01207; Shanmugavelu et al., arXiv 2408.05148 v3 (30 Oct 2024).

Page, whole or stated part: Harada, GPU Gems 3 ch. 29 (NVIDIA developer site); Glaser et al., "Strong scaling of general-purpose molecular dynamics simulations on GPUs", arXiv 1412.3387 via ar5iv (whole text); Anderson et al., HOOMD-blue, arXiv 1308.5587 via ar5iv; HOOMD-blue docs home (no version, no date); Fang et al., Chrono::GPU, Processes 9:1813 (2021), first 100,000 of 124,538 characters; GPU DEM on Titan V, Appl. Sci. 12:3107 (2022), first 100,000 of 103,260 characters; Hallock et al., PMC4039640; LAMMPS KOKKOS page and GPU page (docs git info 13 Nov 2026); OpenMM 8.6 user guide platform-specifics page; GROMACS 2026.4 mdrun-performance and managing-simulations pages; AMBER GPU performance page (Amber24) and GPU how-to page; CUDA programming guide v13.5 (31 Oct 2026) and its C++ extensions page; CUDA installation guide for Windows 13.5 (2 Nov 2026); OpenCL C 3.0 unified spec v3.1.2 (17 Sep 2026), first 100,000 of 542,983 characters; OpenCL-Docs GitHub page; SYCL 2020 spec revision 13 (commit 2026-11-06), first 100,000 of 604,451; AdaptiveCpp site; WGSL CRD 28 Nov 2026, first 100,000 of 465,558; Vulkan features chapter (latest, no date), first 100,000 of 668,123; docs.rs wgpu 30.0.2 Features, first 100,000 of 148,828; Kokkos wiki and GitHub; Taichi docs and GitHub; Warp stable docs; ArrayFire docs and GitHub; docs.rs `ocl` 0.19.7 and `opencl3` 0.12.4; CubeCL GitHub.

Search snippet only: HOOMD 2008 Anderson, Lorenz, Travesset (JCP 227:5342) and its later conference abstracts; Anton 2009 and 2007 papers and slides; GRAPE-6; MINT32; the LAMMPS non-reproducibility report (arXiv 2610.37586); Biocellion (Kang et al. 2014) and TeraAgent's quoted comparison; yalla (Germann et al. 2019, Cell Systems); PhysiCell OpenACC (Stack et al. 2022); cellGPU (arXiv 1702.02939); PyBONDEM-GPU; MATILDA.FT; deterministic lockstep forum posts and the GDC 2024 slide list; the halo-exchange survey items; AMBER 14 and 16 pages and Amber GPU papers.

From note 72 (read there): Titan, GPU cellular Potts, BioDynaMo 2020, PhysiCell 2018, Box2D, Rapier, Gaffer On Games, NVIDIA CCCL and CUDA floating-point guide, OpenXLA, HTMPC, Salmon et al.

Could not open: ya||a paper; Shaw et al. 2009 (403); PyBONDEM-GPU (403); MDPI mirror and Illinois abstract (certificate errors); NVIDIA SC11 multi-GPU slides (binary, not converted); Warp and Taichi sub-pages (404).

---

## Added by the lead, 2 Dec 2026: what this means for our engine

Inferences from the note and from our own measurements (E003, E005, E006), marked as such. The
lead has read the note in full and none of its sources.

1. **The form our laws already have is the form a card needs.** Every code read that avoids
   two threads writing one place does it by letting each particle gather its own sum and
   computing each pair from both sides. Law L2 in our engine is computed that way already, and
   rounding toward zero makes the two sides exactly opposite. Reading old state and writing new
   (rule 3 of choice 9) is the double buffering these codes use.
2. **Integers remove the main cause of non-repeatability on cards.** The commonly used codes are
   not repeatable by default because the order of floating-point sums varies. Integer sums give
   the same total in any order. Two production codes accumulate forces in 64-bit integers for
   that reason. No source claims identical results across two makers' cards; our E003 result is
   the only one this note knows of, and only for a grid law.
3. **What has to be added for pieces on a card,** by the standard method: a grid of cells; the
   pieces sorted by cell each step or every few steps, with ties settled by the piece's number;
   every property of a piece in its own array; a fixed number of places for a piece's bonds, each
   bond held by both its pieces. None of this changes a law. The fixed number of bonds per piece
   is a limit that becomes part of law L3.
4. **Expect less than 17 times for pieces.** Reported gains against a whole processor are 6 to
   17 times, and our 17 was for the simplest kind of law. A card also needs enough work: under a
   few thousand pieces it is under-used.
5. **No library is worth changing to.** OpenCL is the only toolkit confirmed, by its
   specification and by our own run, to give 64-bit integers on both of this PC's graphics parts
   with nothing installed. CUDA and Warp run on NVIDIA only. For the others the pages read do not
   say whether 64-bit integers are supported. So nothing needs fetching from the internet.
6. **One world on two cards has a precedent** (Hallock 2014): cut along one axis, exchange the
   edge, results identical to one card, 3.9 times on four equal cards, and 32% gained by
   balancing unequal ones. E008 measures it on our two.
7. **Nested time steps have a precedent** (PhysiCell: diffusion every 0.01, mechanics every 0.1,
   cell state every 6 minutes). That bears on the trial constants: E004 and L3 found weight too
   heavy for stiffness, and more steps of contact per step of the world is one remedy.
