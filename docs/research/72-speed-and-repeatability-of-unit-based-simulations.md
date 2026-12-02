# 72. Speed and exact repeatability of unit-based simulations: what existing systems report

**What was asked and what was read.** The question was what existing simulations built from many small interacting units (particles, cells, voxels, agents) actually achieve in speed, how the fast ones get it, what breaks bit-for-bit repeatability on processors and graphics processors (GPUs), which techniques restore it, how conservation of mass and energy is kept, what a small network per unit costs, and what fits on a 4 GB card. This note reports what sources say. It designs and recommends nothing. Seventeen sources were read in full text (PDFs converted with `pdftotext`, or web pages through the fetch tool), about twenty more were seen only as abstracts or search snippets, and four could not be read in usable form. Tags: `[read]` = in the source's own text; `[snippet]` = search result or abstract only; `[memory]` = recalled, not checked. Caveat on `[read]` for web pages: the fetch tool returns an extract produced by a small model, not the raw page; PDFs were converted locally and read as text. Figures are given with the hardware they were measured on and are not converted to any other machine. Terms defined once: *bit-for-bit repeatability* = identical output bits from identical inputs; *FMA* = fused multiply-add, one rounding for a*b+c; *SoA* = structure of arrays, one array per field; *ulp* = unit in the last place.

---

## 1. Measured throughput of existing unit-based systems

| System | What a unit is | Scale run | Speed / wall-clock, hardware | Longest run reported |
|---|---|---|---|---|
| **ALIEN** (Heinemann; CUDA) | Particle of a 2D soft-body engine; some particles are "cells" (15 types) each with its own small neural network; cells joined by elastic connections that carry energy and signals [read: alien-project.org objectives page] | "Millions of particles in real time"; "hundreds of thousands of objects" moved with the mouse [read] | No frames-per-second, step time or benchmark given anywhere read. Needs NVIDIA compute capability 7.5 or higher (GTX 16 series and up) or AMD RDNA2 (experimental); no VRAM or RAM minimum stated [read] | Not reported |
| **Biomaker CA** (Randazzo, Mordvintsev 2023; JAX) | One grid cell of three grids (type, state vector, organism id); each organism has its own parameter set; agent logic with about 300 or over 10,000 parameters [read: arXiv 2307.09320 full text] | Grid sizes and agent counts per run not found in the text; meta-evolution needed "hundreds if not thousands" of simulated agents per fitness evaluation, called "very costly and not well scalable" [read] | No steps per second, no hardware model stated; "runs entirely on GPU or TPU" [read] | An agent dies within 300 steps in the petri-dish setting; parameters "extracted" from agents that survived 6,200 steps; meta-evolution in 1,000-step inner runs, 30 outer steps [read] |
| **Protozoa** (Cope 2023; Java, 2D Verlet physics, spatial hash) | A cell with a gene regulatory network (a recurrent network, evolved with NEAT); cells can bind into multicells [read: arXiv 2305.12249 full text; repository README via fetch] | Repository performance example caps 1,500 protozoa, 7,000 plants, 1,000 meat items [read]; largest multicell mean about 12 cells [read] | README: needs "a relatively powerful machine"; speed multiplier x10 to x20 possible; `physics_substeps` 3 to 1 is the first speed-up; "performance degrades the longer the simulation runs" on weaker machines [read]. No steps per second, no hardware stated | One "long run of the simulation over 3 days"; text discusses events to about generation 330, multicellularity beginning within about 100 generations of a trait plateau [read] |
| **Flow Lenia** (Plantec et al.; JAX) | Grid cell holding real-valued mass; update conserves total mass [read: arXiv 2212.07906v2 full text] | 128 x 128 world, 1 channel, 10 kernels [read] | 255 us +/- 3.11 us per step on a Tesla T4 GPU [read] | Evolution runs "5000 generations" mentioned for finding single-channel patterns [read] |
| **Particle Lenia** (Mordvintsev, Niklasson, Randazzo 2022) | Point particle moved by gradient descent on an energy function | Not found | Project page not read; only a search snippet [snippet] | Not found |
| **Pandora** (scaling of Particle Lenia; web demo and CUDA/PyTorch backend) | Particle with a state vector of D floats | "Up to millions of particles"; example N = 10^6 [read: blog page] | No steps per second, no GPU model, no memory figure [read] | Not reported |
| **JaxLife** (Lu et al. 2024; JAX) | An embodied agent (network: per-entity encoders, cross-attention, LSTM) plus programmable "bots" on a terrain grid [read: arXiv 2409.00853 full text] | 128 agents + 32 bots in the main runs; 32, 64, 128, 256 agents in the scaling study [read] | Single NVIDIA A100; no steps per second printed in the paper; the repository README (fetched) states no speed, memory or seed figures [read] | 2^16 = 65,536 time steps (the text extraction lost the superscript; Fig. 6 axis runs to 60,000 and Fig. 7 shows step 18,000) [read]; number of generations not stated |
| **Neural cellular automata, many cells** | Grid cell with a small shared update network | 64 x 64 image-to-image network with 19,376 inference parameters: 29.18 ms per training step, 2,813.2 MB peak training memory, on an RTX 4090 [snippet, arXiv 2604.24990 as quoted by search]. CAX library claims "up to 2,000 times faster" simulation, baseline and hardware not named [read: abstract only] | as left | Not applicable |
| **The Bibites** (closed-source game) | Agent with an evolving neural network | Forum reports: more than 400 individuals; "100k simulation hours"; frame rate falling to 5 to 6 per second after an hour of simulated time on a user's machine [snippet: itch.io comments] | Anecdotal user reports only | Anecdotal |
| **Avida** | A virtual-CPU program ("avidian"), one per cell of a 60 x 60 torus | 3,600 organisms; 100,000 updates in one study; 5 to 10 updates per generation; an update is 30N instructions for population N [snippet: arXiv search results] | No updates per second found | 100,000 updates (about 10,000 to 20,000 generations at 5 to 10 updates per generation, my arithmetic from the snippet) |
| **Polyworld** (Yaeger) | An agent with a neural network (vision input) | Typical about 300 organisms with 200 neurons each; population capped at 300 "to limit computational demands" [snippet] | "about 13 seconds" per time step on 1990s hardware, from a review of the original paper [snippet] | Not found |
| **Framsticks** | Stick-and-muscle creature | Not found | Version 4.0 added multithreading; a paper (Komosinski and co-authors) measured how throughput depends on physical cores, logical cores and thread count on five machines; no numbers in the abstract [snippet] | Not found |
| **Voxelyze / VoxCad lineage** (Cheney et al. 2013) | A soft voxel (mass-spring cell) | 1,000-generation runs archived on Dryad [snippet] | No time per evaluation found | 1,000 generations [snippet] |
| **Evolution Gym** (Bhatia et al. 2021) | 2D mass-spring voxel; 50 Hz control, 1,500 Hz simulation sub-step | Scaling test with n x n robots, n = 5 to 35, 10 simulated seconds each [read: appendix, text part only] | Single core of an Intel Xeon at 2.80 GHz; the plotted steps-per-second values exist only in a figure, not in the text; text states a robot "can be simulated with hundreds of steps per second" and that the speed is slower than rigid-body MuJoCo [read] | Not given in the text |
| **Titan** (Clay et al. 2022, arXiv 2207.09334; CUDA mass-spring) | Mass and spring | Up to about 77,000 springs ("bars") per device | See Table 1a below | Not applicable |
| **PhysiCell** (Ghaffarizadeh et al. 2018) | Off-lattice cell with phenotype state and a neighbour list | 10^6 cells | See Table 1b below | 17 to 18.2 simulated days |
| **BioDynaMo** (Breitwieser et al.) | Agent (cell, neurite, person) | 1 billion agents on one server; 1.72 billion in the 2023 paper [snippet]; TeraAgent 500 billion agents on 84,096 cores [read: abstract] | See Table 1c below | 500 iterations (neuroscience case) |
| **GPU cellular Potts** (arXiv 2312.09317) | Cell on a lattice | 3,359,752 T cells in a 1 mm sphere | See Table 1d below | One virtual day |
| **Chaste, CompuCell3D, Morpheus** | Cell-based tissue models | Chaste: simulations of 10^5 or more cells [snippet, quoted in the PhysiCell paper]; no timed benchmark found | No numbers found | Not found |

**Table 1a. Titan mass-spring simulator, peak throughput by device** [read: arXiv 2207.09334 full text]. Springs ("bars") updated per second at the best problem size: Tesla V100 1.12 billion; RTX 2080 1.01 billion; GTX 1080 Ti 492.34 million (28.99k bars); GTX 1070 328.11 million (28.99k bars); Intel i7-8700K (6 cores) 23.38 million; RTX 3090 9.11 billion (preliminary). Model iteration time for 8,000 active masses on a GTX 1080 Ti: Titan 0.216 ms; ChainQueen forward 0.392 ms; Nvidia Flex 3.5 ms. The paper states the older cards lose speed at about 0.4 million springs because of memory loading. Race conditions between threads writing the same mass are discussed (atomic operations are the naive remedy).

**Table 1b. PhysiCell** [read: PMC5841829 via fetch, first 100,000 of 153,312 characters]. Desktop: Intel i7-4790 (4 cores, 8 threads, 16 GB): over 573,000 cells in about 80 hours (14.6 simulated days). Server node: two 6-core Xeon X5690 (24 threads, 48 GB): about 10^6 cells after 67 hours (17 simulated days, deterministic necrosis) or 76 hours (stochastic). The 24-thread node was 2 to 2.5 times faster than the 8-thread desktop. Default steps: diffusion 0.01 min, mechanics 0.1 min, phenotype 6 min. Cost per simulated hour scales about linearly with agent count. Neighbour lists are capped near 54 times the ratio of mechanical interaction volume to cell volume for live cells.

**Table 1c. BioDynaMo** [read: arXiv 2006.06775 full text]. One billion agents on a 72-core server: neuroscience case 1 h 37 min, oncology 6 h 49 min, epidemiology 3 h 54 min. A 9 million agent neuron-growth run of 500 iterations took 46 seconds on 72 cores. Minimum 65 times speed-up from 1 thread to the full machine (parallel efficiency 0.90 to 1.04); at least 18 times faster than the single-thread baseline Cortex3D. GPU force kernel (Tesla V100 against 32 CPU cores, 64 threads): 1.27 times for cell growth and division, 5.04 times for soma clustering, correlated with the number of collisions.

**Table 1d. GPU cellular Potts model** [read: arXiv 2312.09317 via fetch extract]. One Titan V (with 128 GB host RAM) for main runs; four RTX 2080 Ti for multi-GPU. Serial CPU, 256 micrometre cube, 10 simulated minutes: about 1.2 hours. Organ-scale GPU run: one virtual day in 1.9 days wall-clock. Reported speed-ups: 3,500 times against the authors' CPU code and 25,000 times against Morpheus on a 2D sorting case; 600 times in 3D against serial cellular Potts. Memory is "mostly limited by available GPU memory" but the card size is not stated.

**Not opened.** ALIEN has no published paper that I could find; the project describes itself and was the winner of an ALIFE 2024 virtual creatures competition [snippet]. The ALIEN documentation repository returned 404. Voxcraft-sim's own paper was not found (the arXiv 2207.09334 file is Titan, from a different group). Lenia (Chan 2019) says efficiency comes from fast Fourier transform convolution, a precomputed kernel transform and GPU acceleration [snippet]; a student write-up on a GTX 1050 Ti found the transform only paid off from kernel radius 32 [snippet].

---

## 2. How the fast ones get their speed

- **Uniform grid or spatial hash for neighbour search.** Pandora bins particles on a uniform grid of cell size about the interaction radius, ordered by a Morton (Z-order) hash, in three GPU passes (count, prefix sum, scatter); each particle checks (2r+1)^2 cells, and cost falls from O(N^2) to about O(N) per step [read: Pandora page]. Protozoa uses a spatial hash with a configurable resolution [read]. BioDynaMo determines the environment on a uniform grid [read]. PhysiCell caps each cell's neighbour list by a geometric bound [read].
- **Memory-layout work.** BioDynaMo reports its gains from a NUMA-aware agent iterator, sorting agents along a space-filling curve and a custom heap allocator [snippet: abstract as quoted by search; the 2023 paper itself returned HTTP 403]. The GPU Potts code keeps lattice data along a Z-order curve on the CPU, packs cell size and sum into one 32-bit pair so a single 64-bit compare-and-swap updates both, and caches the cell-identifier grid in shared memory [read]. Titan stores springs and masses consecutively and stores the spring-to-mass connection twice, once for each access direction [read]. Neither Titan nor the others use the phrase structure of arrays, but the packed contiguous arrays are that layout in effect.
- **Reported factors.** GPU Potts: shared-memory caching alone gave "minimal" gain; with kernel specialisation about 10 times; four GPUs a further 2.3 times [read]. Titan on GPU against one CPU about 10 times in throughput for large lattices [read]. BioDynaMo thread scaling 65 to 75 times [read]. PhysiCell: threads give 2 to 2.5 times from 8 to 24 [read].
- **Time-step choice.** PhysiCell uses three nested steps: diffusion 0.01 min, mechanics 0.1 min, phenotype 6 min, with the ratio of diffusion to mechanics steps recommended at most 1:10 [read]. Evolution Gym runs 30 physics sub-steps per control step (1,500 Hz against 50 Hz) [read]. Protozoa lowers `physics_substeps` from 3 to 1 for speed [read].
- **Serial sections kept small.** PhysiCell runs most per-cell loops in OpenMP but queues divisions and removals and applies them serially after the parallel loop [read].
- **Sleeping and skipping.** Box2D skips sleeping bodies; its determinism test records the step at which all bodies sleep [read]. No other source read reports a measured gain from skipping inactive units. Biomaker CA reports only a design remark that interacting with the environment at set stages "results in a tremendous speed up" [read].
- **One shared network over many units.** JAX systems (Biomaker CA, JaxLife, Flow Lenia, CAX) vectorise one update function over all cells. Biomaker CA states that using several distinct agent logics in one environment multiplies computation cost by the number of distinct logics [read]. No source gives a per-unit cost split between the network and the physics.
- **Level of detail.** Protozoa and The Bibites report that dense or late-run states slow the simulation; the Bibites wiki suggests evolving in dense settings and moving individuals to sparse ones when load grows [snippet]. No source reports a quantified level-of-detail scheme.

---

## 3. Exact repeatability

**What breaks it on processors.**
- *Compiler rewrites and FMA.* Gaffer On Games collects practitioner reports: value-changing optimisations (re-association, automatic FMA contraction) change results; PowerPC uses FMA throughout while Intel chips did not; the x87 unit computes at 80 bits internally [read: gafferongames.com Floating Point Determinism]. Box2D: fast-math "reorders arithmetic and breaks determinism"; FMA availability varies by CPU and compiler, disabled with `-ffp-contract=off` on Clang and GCC [read: box2d.org 2024 determinism post].
- *Precision and rounding state.* Gas Powered Games set precision and rounding control at start and re-asserted them every tick because system calls and libraries can change them [read: Gaffer page].
- *Transcendental functions.* Sine, cosine and the like are not specified by IEEE 754 and differ by library; Battlezone 2 found AMD and Intel differed [read: Gaffer page]. Box2D found `atan2f` differed across platforms and wrote its own `sinf`, `cosf`, `atan2f`; `sqrtf` is deterministic because it compiles to the correctly rounded `sqrtss` instruction [read: Box2D]. NVIDIA: individual IEEE 754 operations give the same results on CPU and GPU, but math-library functions "will often differ slightly" [read: CUDA floating-point guide].
- *Threading order.* Floating-point addition is not associative, so summation order changes the result; Maclaren is quoted as calling reproducibility "effectively incompatible with most forms of parallelism" [read: Gaffer page; CUDA guide].
- *Hash-map iteration order.* Not covered by any source read directly. Rapier states that results are identical only if bodies are inserted and removed in the same order [read]. Box2D notes object-pool free lists can reorder bodies, so a world usually must be recreated to reproduce [read]. Hash-map order itself: `[memory]`.
- *WebAssembly.* The design document lists the remaining nondeterminism: NaN bit patterns and the NaN sign bit when an operator makes a NaN from non-NaN input, relaxed SIMD results, shared-memory races, resource exhaustion [read: WebAssembly Nondeterminism.md]. Ordinary float arithmetic is not listed as nondeterministic.

**What breaks it on graphics processors.**
- *Atomics.* NVIDIA CCCL: the fastest reduction mode combines block results with atomic operations, "results can vary slightly between runs" [read: NVIDIA CCCL post]. OpenXLA: `scatter` uses atomic updates from parallel threads in varying order [read: openxla.org/xla/determinism].
- *Compile-time scheduling.* OpenXLA documents a second source: autotuning benchmarks candidate kernels on the live GPU and timing noise (clocks, thermal state) can select different kernels with different summation orders in different compilations [read].
- *Across machines.* PyTorch: "Completely reproducible results are not guaranteed across PyTorch releases, individual commits, or different platforms", and CPU and GPU runs differ with identical seeds [read: PyTorch randomness notes, version 2.5]. NVIDIA: FMA is in GPU hardware by default but CPUs of the period lacked it, so results differ; changing threads per block "reorganizes the reduction" [read].
- *Run-to-run variability measurements.* A 2024 study measured variability of PyTorch GPU kernels on an H100 and found `scatter_reduce` and `index_add` dominant [snippet: arXiv 2408.05148 as quoted by search].

**Techniques reported to restore it.**
- *Same-platform replay.* Gaffer: a deterministic simulation replays recorded inputs with the exact same result on one machine; across compilers or architectures naive floating-point code is "incredibly naive"; exact results need strict IEEE mode and a restricted operation set, with "significantly lower floating point performance" [read].
- *Cross-platform floating point, engineered.* Box2D v3 is tested on x64 and ARM with MSVC, GCC and Clang, with a continuous-integration test that compares a hash of body transforms (a value 0x5e70e5fe is quoted) and the sleep step; an Apple M2 run matched an AMD Ryzen run; the author rejected fixed-point as likely slower and harder, and reported no noticeable performance cost [read]. Rapier offers an `enhanced-determinism` feature: identical results across IEEE 754-2008 targets and WebAssembly, not combinable with its `simd8` feature (a different lane width is a separate determinism domain), and initial values computed with sine, cosine or tangent must come from nalgebra's traits, not the standard library [read: rapier.rs determinism guide].
- *Fixed-point accumulation.* The HTMPC particle library offers an optional bit-perfect mode replacing floating-point sums by fixed-point sums, giving identical particle trajectories independent of rank count and domain decomposition; it holds only for the same architecture, compiler and compiler settings; range against precision is traded because the integer width is fixed and overflow invalidates results; the cost of the mode is not quantified [read: arXiv 2406.15236]. Tinker-HP (molecular dynamics on GPUs) chose 34 fractional bits and 30 integer bits for force accumulation [snippet]. GRAPE-6 hardware accumulated accelerations in 64-bit fixed point [snippet].
- *Reproducible floating-point accumulator.* CUB level `gpu_to_gpu` gives identical results on any GPU using a binned accumulator (default three bins); cost 20 to 30 percent more time for large problems on an H200 against the non-guaranteed mode; `run_to_run` (the default) uses a fixed tree and is reproducible only on the same GPU and launch configuration [read: NVIDIA CCCL post].
- *Counter-based random number generators.* Salmon et al. (SC11): a counter-based generator computes the n-th random number as a keyed bijection of n, removing sequential state; Philox, Threefry and AES-based variants pass the TestU01 BigCrush battery, provide at least 2^64 parallel streams of period at least 2^128, need little or no per-stream memory (compare 2.5 kB per thread for Mersenne Twister), and Philox is reported faster than cuRAND on one NVIDIA GPU [read: random123sc11.pdf, abstract and introduction; the speed table's text layer was garbled, so no per-generator cycles-per-byte values are quoted]. JAX uses a Threefry counter-based generator with explicit keys and a deterministic `split`; JAX states it does not guarantee that N draws one by one equal one draw of shape N, and does not discuss cross-device reproducibility [read: JAX random-numbers page].
- *Fixed pipeline as a policy.* XLA: `--xla_gpu_exclude_nondeterministic_ops` selects deterministic scatter, GEMM and convolution lowerings, disables live autotuning, and stops compilation if an operation has none [read]; autotune results can instead be persisted and required (`--xla_fail_on_autotune_cache_miss`) [read].

**Artificial-life systems.** In the artificial-life systems read (ALIEN, Biomaker CA, Protozoa, JaxLife, Flow Lenia), none states a repeatability guarantee or disclaims one; the ALIEN, Protozoa and JaxLife pages explicitly contain no statement on seeds or determinism [read]. PhysiCell's text gives no random-number generator or reproducibility guarantee; "reproducibility" there means portable builds, not bit-identical reruns [read]. The GPU Potts paper uses a custom GPU generator based on Langdon and a custom xoshiro256 on the CPU, and describes no deterministic scheme [read].

---

## 4. Deterministic parallelism

- **Per-thread results merged in a fixed way.** Box2D: each worker fills a thread-local bit array and the main thread merges them with bitwise OR, "a fixed ordering without expensive sorting"; results are identical across thread counts; atomics and mutexes "don't fix this and signal a risk" [read]. Rapier: its `parallel` feature matches the sequential solver regardless of thread or core count [read].
- **Read old state, write new.** Stated as the structure of the cell-automaton systems (JAX array programmes are functional: a new array is produced from the old); Flow Lenia and Biomaker CA are written this way. No source reads a cost for this layout; the statement is general practice, `[memory]` for any cost.
- **Fixed-order queues for structural changes.** PhysiCell queues divisions and removals and applies them after the parallel loop, serially [read]. This is the only source read that describes the treatment of creation and deletion of units under parallelism; it does not say the order is fixed or sorted.
- **Fixed reduction trees.** CCCL `run_to_run`: per-thread, warp-shuffle, block-shared-memory, then a second kernel over per-block results; "slightly slower" than the atomic mode, and "especially" slower for small arrays [read].
- **Domain decomposition.** HTMPC reproduces identical trajectories across rank counts and decompositions by fixed-point sums [read]. Colouring (updating non-adjacent sets in turn) appears in the GPU Potts code as checkerboard region switching on a periodic schedule [read]; no determinism claim is made for it.
- **Cost of determinism relative to non-deterministic code.** Reported figures: 20 to 30 percent for `gpu_to_gpu` reductions on an H200 [read]; "substantial runtime throughput loss" for deterministic `scatter` in XLA because of added sorting or reduction passes, no figure [read]; "no noticeable" for Box2D, which was designed for it, no figure [read]; PyTorch says deterministic operations are "often slower", no figure [read]; HTMPC gives none [read]. No source gives a measured cost for a unit-based biology simulation run both ways.

---

## 5. Conservation in particle-and-grid simulations

- **Flux-form update.** Flow Lenia redistributes each cell's mass to neighbours so that "a cell cannot send out more mass than it contains nor less", so total mass is conserved; states become unbounded non-negative reals [read: arXiv 2212.07906v2]. The paper tests no numeric drift and states no precision; whether a floating-point implementation conserves to the last bit is not reported.
- **Pairwise symmetric transfer.** Titan, ALIEN and the others do not describe it. ALIEN says elastic connections "carry energy and signals" without describing the bookkeeping [read].
- **Integer or fixed-point quantities.** The only primary sources read describing exact integer-style accumulation are HTMPC (fixed-point sums, for reproducibility rather than conservation) and the GPU Potts code (integer cell sizes packed into 32-bit words) [read]. Conservation of a stored quantity by integer arithmetic is `[memory]`, with no source read stating it.
- **Drift with ordinary floating point.** GROMACS manual: in single precision, constraints cause a drift of about 0.0001 kJ/mol per nanosecond per particle for typical atomistic runs; the default pair-list tolerance is 0.005 kJ/mol/ns per particle, "in practice" about an order of magnitude smaller; drift from SHAKE and LINCS depends quadratically on system size, limiting single-precision systems to about 100 to 200 nm, while SETTLE is linear, allowing about 1000 nm; large coordinates reduce the precision of constrained distances [snippet: search result quoting the 2021 to 2023 manuals]. That is energy drift from a time integrator in molecular dynamics, not mass leakage on a grid; no grid-based source with a measured mass-drift number was found.
- **Structural conservation of graph growth.** Not found in any source.

---

## 6. Cost of a small network in every unit

| Source | Network | Reported cost | Hardware |
|---|---|---|---|
| Biomaker CA | Agent logic with about 300 or over 10,000 parameters, per organism; extended version doubles parameter count when a mutator is added | No time per evaluation; whole-environment runs described as costly [read] | GPU or TPU, model not stated |
| JaxLife | Per-entity encoders, cross-attention and an LSTM; parameter count not printed in the extracted text | No cost reported [read] | One A100 |
| Protozoa | Recurrent gene regulatory network, ticked at intervals; evolved structure (NEAT) | Not reported; README names retina computation as a lag source (`max_retina_size`) [read] | Java, CPU |
| ALIEN | One small network per cell; architecture and size not described on the page read | Not reported [read] | CUDA GPU |
| NCA (19,376 inference parameters) | 3 x 3 neighbourhood image-to-image | 29.18 ms per training step, 2,813.2 MB peak training memory, 64 x 64 [snippet] | RTX 4090 |
| PhysiBoSS | One Boolean network per cell run through MaBoSS, updated on its own regulatory time step | A T-LGL study: 96 simulated hours took about 2 minutes wall time across 28 runs on six nodes; 132 hours took about 25 minutes; cell counts not given [snippet] | Cluster |
| EvoJAX, evosax | Policy networks evaluated in parallel across a population | "Minutes on a single accelerator" against hours or days on CPU [snippet]; population 128, 1,024, 8,192 on an RTX 3090 with a three-layer perceptron, evaluation counts only in a figure [read: arXiv 2601.18446, first 100,000 characters] | RTX 3090 (24 GB), RTX 2080 Ti |
| Polyworld | 200 neurons per brain | About 13 s per step with 300 organisms, 1990s hardware [snippet] | Not stated |

No source read gives units updated per second as a function of network parameter count. No cost per network evaluation separated from the physics step was found.

---

## 7. A graphics card with 4 GB

- ALIEN's minimum is a GTX 16-series class card (compute capability 7.5); the GTX 1650 belongs to that series. No memory per particle and no tested particle count on a card of this class were found [read].
- Titan reported peak throughput on a GTX 1070 (328.11 million spring updates per second at 28.99k bars) and a GTX 1080 Ti (492.34 million at 28.99k bars), both Pascal cards; the paper says model sizes drop off at about 0.4 million springs because of memory loading on older cards [read]. Card memory sizes are not stated in the text read.
- GPU Potts: size limited by GPU memory, memory of the card not stated [read].
- A 64 x 64 NCA training run peaked at 2,813.2 MB on an RTX 4090; the snippet counts training with backpropagation through time, not forward-only simulation [snippet].
- Pandora: no memory per particle; state is D floats per particle, D set by a slider [read]. BioDynaMo states available RAM would allow 3 billion agents in the epidemiology case, giving a host-memory limit, not a per-agent byte count in the text read [read].
- No source gives bytes per unit for a deformable-cell unit with a network. No source reports results on a 4 GB card for a system of this type.

---

## 8. What is not known or not reported

- No source found reports the cost of thousands of developing multicellular organisms, each of tens to hundreds of attached units with per-unit networks, run for hundreds of generations with exact repeatability. I looked in the primary text of Biomaker CA, JaxLife, Protozoa, Flow Lenia, PhysiCell, BioDynaMo, the GPU Potts paper and Titan, the pages of ALIEN and Pandora, and through about fifteen searches covering the other systems; the nearest items are Protozoa (3 days, about 300+ generations, no hardware or repeatability statement), Biomaker CA (a population of whole plants, no timing) and PhysiCell (10^6 cells, no repeatability claim).
- No artificial-life system read states bit-for-bit repeatability across machines.
- No source gives steps per second for ALIEN, Biomaker CA, JaxLife or Particle Lenia.
- No source quantifies the speed cost of deterministic scheduling in a unit-based biology simulation.
- No grid-and-particle source with a measured mass drift in ordinary floating point was found.
- Unread: ALIEN documentation (404), BioDynaMo 2023 paper (403), Evolution Gym's plotted values (in a figure), Chaste, CompuCell3D and Morpheus timing papers, the PhysiCell paper beyond its first 100,000 characters, the second half of the neuroevolution-on-GPU paper.

---

## What is established, demonstrated, argued, not shown

| Claim | Status | Basis |
|---|---|---|
| Float addition is not associative; summation order changes results | Established | NVIDIA CUDA floating-point guide; Gaffer [read] |
| IEEE 754 basic operations are bitwise equal across CPU and GPU under equal modes; library transcendental functions are not | Established | NVIDIA guide; Gaffer; Box2D [read] |
| FMA contraction and fast-math break cross-machine equality; turn them off | Established | Box2D; Gaffer [read] |
| Atomic-based GPU reductions and scatters vary run to run | Established | NVIDIA CCCL; OpenXLA [read] |
| Counter-based generators remove sequential state and give independent parallel streams | Established | Salmon et al.; JAX docs [read] |
| Cross-platform bit equality of a floating-point physics engine on x64 and ARM across three compilers | Demonstrated | Box2D v3 post (author's own test) [read] |
| Cross-platform bit equality with an engine feature set, single-thread equals multi-thread | Demonstrated | Rapier guide, Box2D [read] |
| Fixed-point accumulation gives equal trajectories across rank counts and decompositions on one architecture | Demonstrated | HTMPC [read]; not across architectures; cost unquantified |
| Reproducible GPU reduction across GPUs costs 20 to 30 percent on large inputs (H200) | Demonstrated | NVIDIA CCCL post [read] |
| Uniform-grid neighbour search makes cost about linear in unit count | Demonstrated | Pandora blog [read]; PhysiCell scaling [read] |
| One server runs 10^9 agents; 72 cores give 65 to 75 times over one thread | Demonstrated | BioDynaMo [read] |
| 10^6 off-lattice cells take about 67 to 76 hours for 17 to 18 simulated days on 24 threads | Demonstrated | PhysiCell [read] |
| Mass-conserving grid update (flux form) with 1 channel on 128 x 128 runs 255 us per step on a T4 | Demonstrated | Flow Lenia [read] |
| Mass-spring GPU updates reach about 3 to 5 x 10^8 springs per second on Pascal cards | Demonstrated | Titan [read] |
| Exact mass conservation holds in floating point in a flux-form scheme | Argued | Flow Lenia states conservation by construction; no numeric test reported |
| Integer or fixed-point bookkeeping gives exact conservation | Argued | General practice, `[memory]`; no source read tests it for a cell simulation |
| Deterministic parallel schedules cost little | Argued | Box2D "no noticeable impact", designed-in; no measurement published |
| Per-unit network cost per step for artificial-life systems | Not shown | No source separates it |
| Thousands of developing multicellular organisms for hundreds of generations with exact repeatability: cost | Not shown | Searched, none found |
| Bit-for-bit repeatability claimed by an artificial-life system | Not shown | None of ALIEN, Biomaker CA, Protozoa, JaxLife, Flow Lenia, PhysiCell states one |
| Results on a 4 GB card for a unit-based biological simulation | Not shown | None found |

---

## Sources

Full text read (PDF converted locally or page read via fetch extract):
1. Randazzo, Mordvintsev. Biomaker CA. arXiv 2307.09320 (PDF, full text).
2. Lu, Beukman, Matthews, Foerster. JaxLife. arXiv 2409.00853 (PDF, full text).
3. Cope. Real-time Evolution of Multicellularity with Artificial Gene Regulation. arXiv 2305.12249 (PDF, full text).
4. Plantec et al. Flow-Lenia. arXiv 2212.07906v2 (PDF, full text).
5. Clay et al. A Massively-Parallel 3D Simulator for Soft and Hybrid Robots (Titan). arXiv 2207.09334 (PDF, full text).
6. Bhatia et al. Evolution Gym appendix (PDF, full text; speed values in figure only).
7. Salmon et al. Parallel random numbers: as easy as 1, 2, 3. SC11 (PDF, abstract and introduction legible; table text garbled).
8. Breitwieser et al. BioDynaMo: a general platform. arXiv 2006.06775 (PDF, full text).
9. Ghaffarizadeh et al. PhysiCell. PMC5841829 (page read, first 100,000 of 153,312 characters).
10. GPU cellular Potts model. arXiv 2312.09317 (page read via fetch extract).
11. HTMPC. arXiv 2406.15236 (page read via fetch extract).
12. Gaffer On Games, Floating Point Determinism (page read).
13. Box2D, determinism post, 2024 (page read).
14. Rapier determinism guide (page read).
15. NVIDIA CUDA floating-point guide; NVIDIA CCCL determinism post; OpenXLA determinism page; JAX random numbers page; PyTorch 2.5 randomness notes; WebAssembly Nondeterminism.md (pages read).
16. ALIEN project objectives page and repository page (read); Pandora blog (read); Evolving-Protozoa repository README (read); JaxLife repository README (read).
17. Neuroevolution on GPUs, arXiv 2601.18446 (page read, first 100,000 of 128,941 characters).

Abstract or snippet only: CAX arXiv 2410.02651 (abstract); TeraAgent arXiv 2503.10796 (abstract); BioDynaMo 2023 paper (abstract via search); Particle Lenia project page; Lenia arXiv 1812.05433 and Heidelberg write-up; GROMACS manual (search quotes); Tinker-HP, GRAPE-6, MINT32 (search summaries); arXiv 2408.05148 (search summary); NCA review arXiv 2604.24990 and CAT arXiv 2406.17284 (search summaries); PhysiBoSS papers; EvoJAX, evosax, NeuroEvoBench (search summaries); Avida papers (search results); Polyworld reviews; Framsticks multithreading paper; Cheney et al. 2013; The Bibites forum comments; Chaste JOSS paper.

Could not open or not usable: ALIEN documentation repository (HTTP 404); BioDynaMo PPoPP 2023 PDF at TU Delft (HTTP 403); Biomaker CA project web article (not attempted after the PDF succeeded); Evolution Gym main text figures (images only).
