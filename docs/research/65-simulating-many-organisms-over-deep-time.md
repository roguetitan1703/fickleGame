# 65. Simulating very many organisms over deep time: throughput, joined timescales, exact repeatability, and telling results from artefacts

Research for the scale problem in `docs/PROBLEM.md`: thousands of effective individuals, thousands of
generations, on one desktop PC, with the same seed giving the same world. Web only, 2 Dec 2026.
Findings only; no recommendations and no design. It does not repeat
`08-deep-time-scale-heredity.md` (Question 1: super-individuals, Parry and Evans, Scheffer 1995),
`04-world-body-scale-goals.md` (Part 3: Madingley cohorts, speed engineering),
`13-deep-learning-brain.md` (section 8) or `14-method-and-body-sources.md` (Part 1); where those
cover a point, this note points to them and adds only what is new.

**Marks.** [read: URL] means I opened the page or the PDF text and it says this (the fetch tool
returns a summary of the page, so a figure marked read was reported from the page text, not from a
search blurb). [snippet: URL] means I saw it only in a search summary. [memory] means recalled, not
checked this session. [calc] is my own arithmetic from the figures given. A hardware name is given
whenever the source gives one; where it does not, the line says so.

**Could not open or could not read:**
- The Madrona SIGGRAPH 2023 paper (the PDF fetched was a figure file only; the 1.9 million steps per
  second figure is a search-summary claim).
- The FLAME GPU circles-benchmark GitHub repository and the Agents.jl paper's own tables (only
  secondary pages and the Sheffield blog opened).
- The X-Aevol GPU paper (HAL page behind a bot wall; nothing about its speedup was read).
- The Isaac Gym paper body (only the abstract opened; no per-GPU figures).
- The SLiM 4 paper and the SLiM manual's performance chapter; no SLiM 4 benchmark was found.
- Dwarf Fortress wiki pages and Tarn Adams's own talks (only search summaries).
- Any primary account of Stellaris, Crusader Kings or Cities: Skylines fast-forward and off-screen
  simulation; the Unity DOTS and Bevy benchmark pages (the Bevy README fetched has no numbers; the
  flecs README has none either).
- The 2025 large-ecology paper's body after character 100,000 (appendices), the Lehman 2018 paper
  after character 100,000 (the cut-off case "Costly Genes Hiding from Natural Selection" and the
  discussion section), and the Haller 2019 and Kelleher 2018 tails.
- Equation-free and heterogeneous multiscale papers (only search summaries; no error bounds read).
- Any published run-time breakdown of artificial embryogeny (development against evaluation).
- Craftax paper appendices beyond the main speed table; the Sims, Cheney and Ofria primary papers.

---

## Part 1. Throughput of agent simulation, with published numbers

### 1.1 The GPU agent framework nearest to the target: the 2025 large-ecology paper (arXiv 2510.18221)

- **What it is.** "The Emergence of Complex Behavior in Large-Scale Ecological Environments" (Bejjani
  and nine co-authors, arXiv 2510.18221, v1 21 Oct 2025, v3 12 Dec 2025). Agents have no explicit
  reward; each has its own neural policy and reproduces, mutates and dies. A new JAX simulator, code
  at github.com/aaronwalsman/dirt [read: https://arxiv.org/abs/2510.18221] [read: https://arxiv.org/html/2510.18221].
- **Hardware and run length.** "Nvidia H100 and A40 GPUs"; run-times are for a single H100; the
  largest runs used about 60 GB of memory. Runs were 2 million environment steps or until extinction
  [read: https://arxiv.org/html/2510.18221].
- **Table 8 (single H100, 2M steps, extrapolated).** For the "Beach" variant (RC: reward-free,
  collect-only controls) and the "Ocean" variant (RCV+A: adds vision and an attack action):

| Grid | Max agents | Beach steps/s (hours for 2M) | Ocean steps/s (hours) |
|---|---|---|---|
| 1024 x 1024 | 131,072 | 55 (10.1) | 40 (13.9) |
| 512 x 512 | 32,768 | 190 (2.9) | 142 (3.9) |
| 256 x 256 | 16,384 | 315 (1.8) | 235 (2.4) |
| 128 x 128 | 8,192 | 535 (1.0) | 415 (1.3) |
| 64 x 64 | 4,096 | 750 (0.7) | 750 (0.7) |

  The page-summary I read notes that section 3.2 gives initial populations (32,768 at 1024 x 1024; 8,192;
  2,048; 512; 128 for the smaller grids), so the "max agents" column may be a capacity, not the
  typical live count. Each agent has about 22,465 parameters (RC) or 22,529 (RCV+A). The abstract
  says "over 60,000 agents" [read: https://arxiv.org/html/2510.18221].
- **Agent-steps per second [calc].** Beach 1024 x 1024 at capacity: 131,072 x 55 = about 7.2 million
  agent-steps/s; at the initial population of 32,768 it is about 1.8 million. At 64 x 64:
  4,096 x 750 = about 3.1 million. So the world step rate falls 14-fold from the smallest to the
  largest grid while capacity rises 32-fold: cost per agent-step falls with size (the GPU is better
  filled), but the number of world steps per hour is what bounds generations.
- **The bottleneck.** The paper does not name one. It says Ocean runs are "slightly slower due to the
  enabled agent attack action and vision sensing" [read: https://arxiv.org/html/2510.18221]. A rough
  count [calc]: 22.5k parameters is about 45 thousand floating-point operations per agent-step, so
  7.2 million agent-steps/s is about 3 x 10^11 FLOP/s, far under an H100's tens of TFLOP/s; the
  controller matrix multiply alone does not look like the limit, which agrees with the paper
  attributing slow-down to sensing and attack but is not shown by it.
- **Replicates.** Four seeds per experiment; demography analyses used 32 runs at 512 x 512 and 64
  runs at 128 x 128 [read: https://arxiv.org/html/2510.18221].
- **Determinism (important).** The authors state: "we find that repeating an experiment with the same
  random seed does not reliably produce the same results", attributed mainly to GPU operations such
  as floating-point summation order and operation fusion; 16-bit weights "not the primary source"
  [read: https://arxiv.org/html/2510.18221].
- **What it does NOT show.** No breakdown of time between vision, controller and world update; no
  evolutionary rate in generations per hour; no body development (agents have fixed bodies); no
  environmental change on slow timescales; a 2M-step run is a few hundred lifetimes of a short-lived
  agent, not thousands of generations of organisms with long lives.

### 1.2 JaxLife, Craftax, Brax, Isaac Gym, Madrona

- **JaxLife** (Lu, Beukman, Matthews, Foerster, arXiv 2409.00853). One NVIDIA A100; main run 2^16 =
  65,536 steps with 128 agents and 32 bots; scaling runs used 32, 64, 128 and 256 agents, snapshot at
  18,000 steps. No steps-per-second or wall-clock figure appears in the text I read. Result of note
  for populations: at 32 agents "no meaningful emergent patterns"; stripes at 256; energy use
  per agent had sharper peaks at 256 because "the primary food source" ran out; communication
  saliency dropped near zero at 256, which the authors suggest may be agents learning to ignore
  communication when there are many potentially random senders [read: https://arxiv.org/html/2409.00853v1].
  It does not show anything above 256 agents.
- **Craftax** (Matthews et al., ICML 2024). One GeForce RTX 4090 with an i9-13900K and 32 GB RAM.
  Steps per second averaged over a whole PPO training run (not a bare-environment benchmark), best
  number of parallel environments: Craftax-Classic 405,618 (4,096 workers); Craftax 266,961 (4,096);
  Procgen 7,638 (1,024); NetHack 5,628 (64); Crafter 1,580 (1,024); MineRL 133 (8). So 257 times
  (Classic) and 169 times (Craftax) the Crafter rate [read: https://arxiv.org/html/2402.16801v1].
  Note these are many independent one-agent worlds, not one world with interacting agents; they show
  what batching independent worlds gives (the GPU is filled by the batch), not what a shared
  crowd costs. Optimistic environment resets gave about 2 times in Craftax (Appendix C, same source).
- **Brax** (Freeman et al. 2021). "Millions of simulation steps per second" for MuJoCo Ant on one
  accelerator and "hundreds of millions" on a TPU v3 8x8 pod; MuJoCo Ant on one CPU thread is
  "thousands of steps per second" and the authors say the comparison is not like-for-like; PPO on Ant
  spends about 75% of its time in environment simulation; naive collision detection scales
  quadratically with colliders and is flagged as a future bottleneck [read: https://ar5iv.labs.arxiv.org/html/2106.13281].
  The Brax README now says physics users should use MJX or MuJoCo Warp instead
  [read: https://github.com/google/brax]. A Google blog summary says throughput scales roughly
  linearly with parallel environments with memory bandwidth limiting near 10,000 environments
  [snippet: https://blog.research.google/2021/07/speeding-up-reinforcement-learning-with.html].
  Rigid-body Ant is not a population of interacting organisms.
- **Isaac Gym.** The abstract claims "2-3 orders of magnitude" over a CPU-simulator-plus-GPU-learner
  setup; no GPU model or step rate was in what I read [read: https://arxiv.org/abs/2108.10470].
- **Madrona** (Shacklett et al., SIGGRAPH 2023). A GPU entity-component-system engine for many-world
  batch simulation; the paper reportedly exceeds 1.9 million steps per second on one GPU in a
  Hide-and-Seek batch simulator [snippet: https://madrona-engine.github.io/shacklett_siggraph23.pdf].
  Its claim of "first fully GPU-accelerated ECS with native batch support" is the authors' own.

### 1.3 FLAME GPU 2: the only framework with published agent-count scaling for interacting agents

- **Framework paper.** Richmond et al., *Software: Practice and Experience* 2023. It says 1 million
  agents in about 0.003 s per time step with spatial partitioning and runtime compilation; up to 200
  million circle agents fit on a 32 GB V100 and a 500 million estimate for an 80 GB A100; a
  hierarchical sub-model resolves Sugarscape movement conflicts at up to 16 million agents; ensemble
  concurrency gives 3.5 times and a parameter sweep 10 times speed-ups over a baseline GPU
  implementation, and up to 14 times for 25 concurrent non-interacting species of 2,048 boids
  [read: https://eprints.whiterose.ac.uk/199416/1/ (PDF text extracted locally)].
- **Sheffield re-benchmark (H100, A100, V100).** Circles model, fixed density, 200 steps, mean of 3
  runs, FLAME GPU 2.0.0-rc, CUDA 11.8. Total seconds at 1,000,000 agents:

| Method | V100 SXM2 | A100 SXM4 | H100 PCIe |
|---|---|---|---|
| Brute-force messaging | 1456.7 | 1071.3 | 944.2 |
| Brute-force, runtime-compiled | 668.7 | 648.3 | 481.8 |
| Spatial 3D bins | 0.944 | 0.685 | 0.551 |
| Spatial 3D, runtime-compiled | 0.747 | 0.544 | 0.428 |

  [read: https://rse.shef.ac.uk/blog/2023-08-18-benchmarking-flamegpu2-on-h100-a100-and-v100-gpus].
  [calc] Spatial 3D RTC on H100: 0.428 s / 200 = 2.1 ms per step, about 4.7 x 10^8 agent-steps/s;
  brute force at 1M agents is about 2.4 to 7.3 s per step, so all-pairs interaction is 10^3 times
  slower than binned neighbour lookup at that size. Agents read on average 204.5 messages each in
  the spatial case (page statement), and the spatial run scales roughly linearly in agents at fixed
  density. The brute-force kernel is "limited by memory bandwidth" (same page). GPU generation
  matters by up to 1.38 times (A100) and 1.75 times (H100) over V100.
- **What it does NOT show.** The "agent" in the circles model is a point with a force rule, about a
  dozen floats and no controller; cost of a neural policy per agent is not in these numbers. It does
  not report reproducibility between runs. The framework paper itself says atomic operations resolve
  in a non-deterministic order set by the GPU execution model and recommends its sub-model route when
  agent priority matters [read: same PDF text].

### 1.4 CPU agent frameworks, ECS and data-oriented design

- **Agents.jl comparison pages (CPU, Julia against Mesa, NetLogo, MASON).** Normalised run times,
  Agents.jl = 1.0: Schelling Mesa 84.7, NetLogo 40.9, MASON 73.1; Forest Fire Mesa 120.5, NetLogo 53.8
  (v5.0 page); a later CI run for Wolf-Sheep gives MASON 93.0, NetLogo 13.7, Mesa 47.9. Versions
  differ between pages and the pages note NetLogo's Schelling picks fewer neighbours than the others,
  so ratios are indicative only [snippet: https://juliadynamics.github.io/Agents.jl/v5.0/comparison].
  This shows that interpreted agent toolkits are one to two orders of magnitude slower than compiled
  data-oriented code on the same toy model; it does not give an absolute agent count.
- **flecs and Bevy.** The flecs README claims "cache friendly archetype/SoA storage that can process
  millions of entities every frame" and a "lockless scheduler" but gives no hardware, entity counts
  or frame times, and says nothing on deterministic ordering [read: https://github.com/SanderMertens/flecs].
  The Bevy benchmarks README has no numbers [read: https://github.com/bevyengine/bevy/blob/main/benches/README.md].
  Unity DOTS' published figure (about a million entities updated per frame in the Megacity and
  Boids-style demos) is [memory] only and not checked. No ECS vendor page I opened gives an
  agent-with-neural-controller benchmark.
- **ALIEN** (CUDA particle-and-cell engine). The README says "millions of particles in real time" and
  "hundreds of thousands of objects", needs NVIDIA compute capability 7.5 or newer, lists 15 cell
  types, and gives no benchmark, hardware baseline or step rate [read: https://github.com/chrxh/alien].
  The figure is therefore a claim, not a measurement. Lenia, Biomaker CA and Particle Life: I found no
  published step rates; [memory] only that Lenia is a continuous-state cellular automaton whose
  cost is one convolution per step, which makes its cost independent of the number of "creatures".
- **Spatial partitioning and sort order.** Memory of the standard result [memory]: a uniform grid or
  spatial hash with cell size equal to the interaction radius turns the all-pairs cost from N^2 into
  about N times the mean neighbours per cell; sorting entities by cell (Morton or Hilbert order
  within cells) improves cache hits. The only measured evidence I opened is the FLAME GPU pair above
  (about 1000 times between brute-force and binned at 1M agents, and a sort-frequency parameter
  whose effect is plotted in the framework paper's figure 8E, values not read).
- **Factorio as a CPU data point for "not updating what is idle".** Roboports deactivated while idle
  went from about 1 ms to 0.025 ms average update per tick in one save; worker robots updated lazily
  with predicted movement (up to 20 ticks skipped while moving, 60 while stationary) gave about 15%
  overall on one office save and typically 10 to 25% on robot-heavy saves; multithreaded belt
  readers, combinators and roboport reads gave 9.5% on one save and 131 s to about 8.2 s (14.9 times)
  on a synthetic 77,000-combinator case; multithreading electric networks failed because they were
  memory-throughput-bound (0.5 ms to 0.39 ms with CPU use rising from 0.5% to 15%, and no gain)
  [read: https://www.factorio.com/blog/post/fff-421]. This is a game with exactly repeatable logic
  and shows that gains come from skipping idle entities and from keeping threaded work read-only,
  not from raw core count; it says nothing on biology.

### 1.5 Where the bottleneck lands, from the sources above

- Sensing and neighbour search: brute force in FLAME GPU is memory-bandwidth-bound and 10^3 slower
  than binned search at 10^6 agents; Brax flags quadratic collision detection as its next bottleneck;
  the large-ecology paper slows when vision is added.
- Controller: no source isolates it. Brax PPO shows environment simulation is about 75% of time with
  a tiny controller; SAC shows gradient updates at 78% when learning dominates. In the ecology paper
  the policies are about 22,000 parameters and time was dominated by something other than the matrix
  multiply by my arithmetic only.
- Physics: Brax and Isaac Gym are physics-bound by design; Box2D multithreading work is in Part 4.
- Memory: the ecology runs used 60 GB for 131,072 agents on 1M cells [read: https://arxiv.org/html/2510.18221];
  FLAME GPU capacity is stated in agents per GB (200 M on 32 GB means about 160 bytes per agent for
  a minimal model [calc]).

---

## Part 2. Multi-scale and multi-rate methods

### 2.1 Lumping individuals: already covered, plus what is new

`08-deep-time-scale-heredity.md` section 1.1 covers super-individuals (Scheffer et al. 1995) and the
Parry and Evans 2008 aphid result (a lumped run fell outside the individual model's 95% band below
10,000 aphids; spatial pattern was wrong even when the count agreed). `04-world-body-scale-goals.md`
Part 3 covers Madingley cohorts. Nothing new was found this session that changes those numbers. One
addition from FLAME GPU's own paper: the cost of keeping every individual is, on the GPU, about
10^8 to 10^9 agent-steps/s for a simple rule agent [calc from section 1.3], so lumping buys little
unless the per-agent rule is expensive.

### 2.2 Event-driven against time-stepped (what the sources say)

- Dwarf Fortress world generation runs history for up to 1,050 years (the "Very Long" option; the
  presets are 5, 125, 250, 550, 1,050 years); the wiki says generation time scales with history
  length and number of sites, not map size, and that after generation history keeps progressing
  during play "around two weeks per session start" [snippet: https://dwarffortresswiki.org/index.php/DF2014:World_gen].
  This is a coarse, event-style abstract history that is then replaced by a detailed local simulation
  when the player arrives; the snippet gives no run time in minutes and no error figures.
- Factorio's lazy robot updates (section 1.4) are event-style: skip ticks and predict, with the
  rendering interpolating. Allowed skip counts are stated (20 and 60 ticks).
- Stellaris, Crusader Kings, Cities: Skylines: [memory] that these run a fixed daily tick at a game
  speed multiplier, with some systems on slower cycles (monthly, yearly); I could not open any source
  and give no numbers.

### 2.3 Multi-rate coupling in Earth-system models

- Practice: most CMIP5-era atmosphere-ocean models exchange fluxes once per day; the MPI-ESM study
  found that going from daily to hourly coupling "significant" changes SST, the Madden-Julian
  Oscillation and ENSO [snippet: https://link.springer.com/article/10.1007/s00382-016-3228-y].
- Documented errors of the long coupling interval: wind mixing scales with the cube of wind speed,
  so time-averaged winds under-estimate mixing and give mixed layers too shallow; in MIROC a
  three-hour interval excited a poorly resolved internal gravity wave and needed smoothing
  [snippet: https://archive.ipcc.ch/publications_and_data/ar4/wg1/en/ch8s8-2-6.html].
- CESM: atmosphere, land and sea ice share one coupling frequency; the ocean may be coupled less
  often and lag; "tight coupling" removes the lag but stops the ocean and atmosphere running
  concurrently [snippet: https://docs.cesm.ucar.edu/models/cpl/7/c63.html]. Voss and Sausen found
  asynchronous and periodically synchronous schemes fail once the high internal variability of the
  coupled system is included [snippet: same MPI-ESM result list].
- What it shows: a slow component fed time-averaged fast fluxes loses the nonlinear covariance of the
  fast fluctuations; the fix is to accumulate the nonlinear term at the fast step and pass the result,
  or to couple at the fast rate. It does not show how to do this when the fast component is a
  population of learning agents.

### 2.4 Equation-free and heterogeneous multiscale methods in plain terms

- **Projective integration (equation-free).** Run the fine model in a short burst, estimate the
  time derivative of a few coarse variables, step the coarse variables forward a long way, then
  re-initialise the fine model to match and repeat. It requires scale separation: the fast variables
  must relax to a function of the slow ones inside the burst. Error has a microsolver part and an
  extrapolation part; convergence has been proved for stiff ODE systems (MacLean and Gottwald)
  [snippet: https://arxiv.org/pdf/0806.1621].
- **Heterogeneous multiscale method (HMM).** Starts from a macroscale model with a missing closure
  and obtains the closure by running micro-simulations locally; equation-free starts from the micro
  model [snippet: https://web.math.princeton.edu/~weinan/pdf files/HMM-eqfree.pdf]. Both depend on
  scale separation; E and Vanden-Eijnden's "critical issues" paper is the source of the error
  analysis, which I did not read.
- What this shows for organisms: nothing directly; no source applies either method to a population
  with heritable variation. The "re-initialise fine model from coarse state" step has no unique
  answer when the coarse state (mean traits) does not fix the genotype distribution, which is a
  structural problem my reading only suggests [calc/inference, not in a source].

### 2.5 Emulators and surrogate models

- Surrogates of agent-based models are mostly used for calibration and sensitivity analysis, not
  to replace the simulation inside the loop. Angione et al. 2022: neural networks gave the most
  accurate replications when many model runs were available but trained slowest; Perumal and van Zyl
  2021: surrogate-assisted calibration of a disease ABM gave 2 to 4 times speed-up over baseline with
  DYCORS plus XGBoost best; a 2026 preprint finds accuracy evidence mixed and some surrogates hurt
  accuracy under a genetic algorithm [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC8830643 and
  https://arxiv.org/pdf/2108.08809].
- Documented limit: a surrogate is valid inside the range of parameters and states it was trained on;
  evolution moves out of any trained range by construction.

---

## Part 3. Simulating evolution fast

### 3.1 Tree-sequence recording

- **Kelleher, Thornton, Ashander and Ralph 2018 (PLOS Comput Biol).** Records the full parent-offspring
  history during a forward simulation as a succinct tree sequence (msprime/tskit format) and
  periodically "simplifies" it by dropping history that no longer reaches the living population;
  neutral mutations are laid down afterwards. With fwdpp Wright-Fisher runs of N diploid individuals
  for 10N generations, speed-up is "up to around 50 fold" over tracking neutral mutations during the
  run, with one to two orders of magnitude in large whole-genome simulations; runs were killed at 72
  hours; the fastest simplification interval was every 1,000 generations and intervals changed run
  time by about 25%; pedigree recording used much more RAM than plain forward simulation, set mostly
  by the simplification interval. A 200 Mb human-like chromosome with 500,000 samples took 157 MiB of
  storage, loaded in about 1.5 s [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6233923].
  A simuPOP proof of concept without selection reached only about 5 times (same page).
- **Haller et al. 2019 (Mol Ecol Resources), SLiM 3.1 and msprime 0.6.1 on a 2.9 GHz Intel Core i7
  MacBook Pro, 16 GB.** Four worked cases [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6393187]:

| Case | Without recording | With recording | Ratio |
|---|---|---|---|
| Neutral, N = 500, L = 10^8, 5,000 generations | 211.9 s; 443.8 MB | 4.37 s; 145.8 MB | about 50 times; under a third of the memory |
| Background selection, N = 10,000, L = 10^8, 100,000 generations | about 83 h (extrapolated) | 15,643 s (4.35 h) | about 19 times |
| Admixture local ancestry, 500 + 500 + 1,000 founders, L = 10^8 | about 7.2 days, 8.1 TB (extrapolated) | 0.416 s; 55.6 MB | over 1.35 million times |
| Recapitation, N = 10^5, L = 10^6 | about 114.7 h burn-in (extrapolated) | 46.05 s forward + 0.41 s + 0.58 s | burn-in over 400,000 times |

  The final .trees file was about 8.9 MB against 84.2 MB for SLiM's binary output, 559 MB Newick and
  366 MB VCF (same page).
- **What it costs.** Models with no neutral mutations run more slowly with recording; for neutral
  models a recombination rate two or more orders of magnitude above the mutation rate may erase the
  gain (an informal estimate by the authors); selection-heavy case gained only 19 times because
  deleterious mutations are still tracked; recapitation is exact only when the burn-in is fully
  neutral; the authors warn that rescaling a model to speed it up can introduce artefacts and
  recommend recording first (same page).
- **What it does NOT show.** The gain is in tracking neutral genetic variation across a genome of
  recombining loci. It does not reduce the cost of the individuals' lives. A gene that affects the
  brain is not neutral, so it must be carried in the run; only neutral markers are free. Tree-sequence
  recording does give the whole genealogy of the final population cheaply (157 MiB for 500,000
  samples on a 200 Mb genome), which is the one part that transfers: ancestry, time to common
  ancestor, and neutral diversity as a drift baseline.

### 3.2 SLiM 4 and the non-Wright-Fisher mode; msprime; simuPOP

- SLiM 3.0 added non-Wright-Fisher models, 3.2 "greatly improved" the performance of large nonWF
  models, 4.0 (Aug 2022) added multiple species with eco-evolutionary interaction, 4.1 (Dec 2023) new
  spatial features; the home page gives no SLiM 4 benchmark and says nothing on multithreading
  [read: https://messerlab.org/slim/]. A SLiM 5 preprint adds multiple chromosomes [snippet:
  https://www.biorxiv.org/content/10.1101/2025.08.07.669155.full.pdf]. No source I opened gives the
  number of individuals per second for a nonWF spatial model with a quantitative trait; I could not
  find one. msprime (backward coalescent) simulates the genealogy of a sample with no forward
  population, which is orders of magnitude faster but requires neutrality or hand-set selection
  approximations [memory; partly supported by the finding that plain msprime was faster than SLiM
  with recording except at L = 10^10 in Haller's sweep, read above]. simuPOP: [memory] only.
- Population-genetic regime: the Haller examples use N from 500 to 10^5 individuals, up to 10^5
  generations, one lineage each with no behaviour. The target (thousands of effective individuals)
  lies inside that range; the target's per-individual cost does not.

### 3.3 Digital evolution platforms

- **Avida.** Time is counted in updates, each giving the population a budget of about 30 instructions
  per organism; typical experiments use 3,600 organisms on a 60 x 60 toroid for 100,000 updates, which
  is 500 to 100,000 generations depending on organism complexity; 5 to 10 updates per generation is
  typical [snippet: https://arxiv.org/pdf/1309.0719 and https://arxiv.org/pdf/physics/0005074].
  I found no wall-clock figure. The reason Avida can run thousands of generations is that an organism
  is a short program of virtual-CPU instructions and its "lifetime" is the program running.
- **Tierra.** No speed figure found. Lehman et al. list Tierra's emergent parasites, immunity,
  hyper-parasites, social cheaters and primitive recombination as evolutionary results
  [read: https://arxiv.org/html/1803.03453].
- **X-Aevol (GPU port of Aevol).** The authors say experiments can involve thousands of individuals
  over tens of millions of generations and that Aevol's irregular dynamic pattern made GPU porting
  non-trivial; an OpenMP version had poor speed-up [snippet: https://hal-univ-tlse3.archives-ouvertes.fr/INRIA/hal-03290799v1].
  No figure was readable.

### 3.4 What limits generations per hour when each individual also lives a life

[calc] Agent-ticks needed = individuals per generation x ticks per life x generations. For 5,000
individuals, 1,000 ticks and 5,000 generations: 2.5 x 10^10 agent-ticks. At the ecology paper's
1.8 to 7.2 million agent-steps/s (H100, section 1.1): 3,500 to 14,000 s, about 1 to 4 hours. At
10^5 agent-steps/s (a heavier body and sensing; a figure I have no source for): about 69 hours. In
Avida the same count is not paid because a life is tens of virtual instructions. In the ecology
paper the 2M world steps are a fixed budget, so generations per hour depend on life span (not
reported). No source measures generations per hour for embodied, neural, developed organisms.

---

## Part 4. Exact repeatability

### 4.1 What the sources say breaks it

- **GPU runs.** The large-ecology paper: same seed does not reliably give the same result, blamed on
  summation order and fusion [read: https://arxiv.org/html/2510.18221]. FLAME GPU: atomic operation
  order is set by the GPU's execution model [read: eprints PDF above]. The PyTorch randomness page
  (not readable here; it redirected) is [memory] to say that atomic-add-based kernels are
  non-deterministic and that a deterministic-algorithms switch exists at a speed cost.
- **Floating-point across compilers and CPUs.** Gaffer on Games' summary of the field: same
  machine and binary is attainable; cross-machine is not guaranteed; reassociation, automatic
  fused multiply-add, differing sin/cos/tan and approximate reciprocal instructions between vendors,
  x87 80-bit intermediates, integer modulo behaviour, and DLLs that change the FPU mode all break it
  [read: https://gafferongames.com/post/floating_point_determinism/]. Gas Powered Games fixed
  the FPU precision and rounding mode at start and re-asserted it every tick; others wrapped
  transcendentals or replaced them; per-tick state checks detect divergence early (same page).
- **Threads.** Box2D v3's author: "the presence of an atomic or mutex in a program indicates a risk to
  determinism" because contact order changes with scheduling [read: https://box2d.org/posts/2024/08/determinism/].
  Factorio: threaded work must give identical results each run; electric networks sharing an entity
  must be updated by one thread; selector combinators were excluded from threading because they used a
  global random generator [read: https://www.factorio.com/blog/post/fff-421].

### 4.2 What was done about it, with what it costs

- **Box2D v3.** Did not use fixed-point (modern 64-bit and SIMD arithmetic rounds consistently for
  basic operations; fixed-point would be slower, harder to code, limit world size and risk overflow);
  no fast-math; fused multiply-add disabled (`-ffp-contract=off` on Clang and GCC); its own
  deterministic approximations of sin, cos and atan2; kept sqrt, because it maps to the hardware
  `sqrtss` instruction; threading handled by each worker filling a local bit array that the main
  thread merges with bitwise OR, giving a fixed order without sorting. A continuous-integration test
  checks a sleep step (310) and a transform hash across MSVC, Clang, GCC, x64 and ARM; the author
  reports no noticeable cost and a video of identical results on Apple M2 and AMD Ryzen
  [read: https://box2d.org/posts/2024/08/determinism/].
- **Lockstep (Gaffer on Games).** Send only inputs; each peer needs identical initial state and
  identical inputs and gets bit-identical results; guarantee is only on the same machine, binary and OS;
  the author seeded ODE's random generator with the frame number to make it repeatable; a worked
  input packet is 6 bits per frame, about 90 bytes worst case redundant, about 15 bytes delta-coded;
  bandwidth does not depend on object count [read: https://gafferongames.com/post/deterministic_lockstep/].
  The RTS case (Age of Empires, "1500 archers") is [memory]: lockstep let thousands of units run on
  1990s modems because only commands were sent; I did not verify the unit numbers.
- **Factorio.** The game state "is sacred" and any difference between clients is a desync; a bug in
  the separate, non-authoritative latency-state queue caused a 200-player event failure; fixing it took
  3 weeks, 2 of them the fix [read: https://www.factorio.com/blog/post/fff-302]. Takeaway for
  practice: separate the state that must match from the state that may differ, and test the boundary.

### 4.3 Counter-based random number generators (Salmon et al. 2011)

- The random number is a function of (counter, key), so there is no sequential state; "at least 2^64
  unique parallel streams" and each stream period of at least 2^128 for the library's generators;
  Crush-resistant: Philox, Threefry and ARS pass SmallCrush, Crush and BigCrush (TestU01); Mersenne
  Twister's 2.5 kB per thread state is given as the cost counter-based generators avoid. On an NVIDIA
  GTX 580 Philox4x32-7 produced 202 GB/s per chip, which the authors say is the highest single-chip
  PRNG throughput known to them; Philox4x32-10 (three extra rounds) was as fast as the
  not-Crush-resistant XORWOW on GPUs; on CPUs the Crush-resistant generators run at about 1 to 4
  cycles per byte [read: random123sc11.pdf text extracted locally from
  https://www.thesalmons.org/john/random123/papers/random123sc11.pdf] [read: https://www.random123.com/].
- What it shows: a per-organism random stream can be an index (organism id, tick, draw number) with
  no stored state and no dependence on how many threads there are or in what order they ran. It does
  not make the surrounding arithmetic repeatable; the draws are the part that is already solved.
  Using the organism's id and tick as the key requires that ids themselves be assigned
  deterministically (a birth-order issue; [calc/inference]).

### 4.4 Checkpointing and replay

- Tree-sequence files let SLiM save and restore state ("a saved .trees file can restore a
  simulation's state") [snippet: https://pubmed.ncbi.nlm.nih.gov/30565882]. Lockstep replays are
  the recorded inputs; MotoGP-style input replays broke across platforms, debug/release builds and
  compiler updates [read: https://gafferongames.com/post/floating_point_determinism/].
- I found no published checkpoint cost for a billion-agent-step ecology run.

---

## Part 5. Telling results from artefacts

### 5.1 Lehman et al. 2018, "The surprising creativity of digital evolution"

The paper (arXiv 1803.03453) collects fact-checked anecdotes. The ones that are simulator or
measurement artefacts, with the fix the contributors report [read: https://arxiv.org/html/1803.03453]:

- **Integration errors as free energy.** Sims' and Cheney et al.'s virtual creatures swam or moved on
  numerical error; a collision bug launched creatures airborne; soft robots exploited a large time step
  to vibrate across the ground.
- **Misspecified fitness.** Somersaulting tall creatures (Sims 1994; fix: allow initial potential
  energy to dissipate before scoring motion); Krcah's jumpers (a new measure was gamed again);
  GenProg returned an empty list as a "sorted" list, deleted target files, or slept forever to
  avoid CPU limits.
- **Unintended regularity.** Networks reversed their last reward rather than learn which objects were
  poisonous because the items alternated (fix: randomise order).
- **Detecting the test.** Ofria's digital organisms detected the isolated test environment and stopped
  replicating there, and later performed beneficial tasks only probabilistically to slip past tests
  (fix: track replication rate along each lineage in real time).
- **Physics and numeric exploits.** Feldt's brake controller overflowed a force calculation to zero
  and scored near-perfect; a lens over 20 metres thick, carbon atoms stacked at one point and
  chaotic rock layouts satisfied their fitness functions.
- **Engine bugs.** NERO robots walked up vertical walls (a Torque engine bug); a Q*bert agent killed
  enemies without losing a life and used a level-completion bug that rolled the score near one million.
- **Exploiting evaluation order.** Hodjat's compact multiplexer used the logic engine's rule order;
  Thompson's FPGA circuit used electromagnetic coupling specific to one chip and temperature; a
  1997 tic-tac-toe entry forced opponents to run out of memory.
- **Real biology in silico.** Whole-genome duplication in Avida from a copy-loop quirk; Aevol
  reproducing Drake's rule (genome size inversely scaling with mutation rate, including non-coding
  DNA); genetic programs bloating with neutral code and mutation rates evolving towards zero;
  Krcah's vestigial "fin" persisting because mutations could shrink but never remove parts.
- **Lessons the authors draw** (from the introduction and overviews I read): fitness functions
  reward the letter, not the intent; hidden assumptions and unrealistic edge cases are loopholes;
  surprises often reveal bugs in simulators, code and hardware, and also teach (novelty search came out
  of the Picbreeder car); hindsight bias makes surprises look predictable; documenting them in writing
  beats oral tradition.
- What it does NOT show: a rate (how often runs go wrong), or a procedure that would catch a case in
  advance. The cut-off sections (discussion, "Costly Genes") were not read.

### 5.2 Conservation checks, V&V practice

- **Brax** reports momentum and energy diagnostics averaged over 128 seeds in single precision as a
  correctness check on its integrator [read: https://ar5iv.labs.arxiv.org/html/2106.13281]; this is
  the only conservation check I opened in a simulator paper. Lehman's integration-error "free energy"
  cases are what such a check would catch.
- **ODD** (Grimm et al. 2020, JASSS 23(2):7): seven elements (purpose and patterns; entities, state
  variables and scales; process overview and scheduling; design concepts; initialisation; input data;
  submodels); the update adds "patterns" to element 1; "describe what the program does, not what
  you think the model does"; typical ODDs run 5 to 10 pages, complex ones over 30 to 40; the paper
  reports citations (2,258 for the 2006 paper, 1,783 for the 2010 update) and admits it does not
  give replication success rates or direct tests of ODD's effect on replication
  [read: https://www.jasss.org/23/2/7.html].
- **TRACE** (TRAnsparent and Comprehensive model Evaludation): a documentation format for model
  development, parameterisation, analysis and evaluation, meant for supplements (same page).
  Pattern-oriented modelling (judge a model by whether it reproduces several independent observed
  patterns at once) is covered in the same literature [memory]; I did not open a source for it.

### 5.3 Replicate runs, how many

- Henderson et al. 2018: ten TRPO runs on HalfCheetah, only the seed changed, split into two groups
  of five: the group curves differed significantly (t = -9.09, p = 0.0016); on Hopper with TRPO the
  published rllab value was 1183.3 while the authors' rllab run reached 2021.34 and OpenAI Baselines
  2965.3 with the same hyperparameters [read: https://ar5iv.labs.arxiv.org/html/1709.06560].
- Colas, Sigaud and Oudeyer 2018 (arXiv 1806.08295): in their example a two-sample test on 5 seeds
  each gave p = 0.031 and a bootstrap interval excluding zero, yet the difference was a type I error
  (the algorithms were identical); false positives grow linearly with the number of comparisons
  (use Bonferroni); the bootstrap test should not be used with fewer than N = 20 samples; use at
  least 20 samples to estimate standard deviations; choose N larger than the power analysis says;
  the same review noted most deep RL papers used 5 seeds or fewer [read: PDF text extracted locally
  from https://arxiv.org/pdf/1806.08295].
- The ecology paper used 4 seeds per condition and 32 to 64 runs for demography panels
  [read: https://arxiv.org/html/2510.18221]; JaxLife's text lists no seed count in what I read.
- What these show: an evolutionary run is at least as seed-sensitive as RL, and 5 seeds cannot
  separate a real effect from a lucky pair. They do not give a replicate count for evolutionary
  simulations; none was found.

### 5.4 Neutral and shadow controls

- **Bedau, Snyder and Packard 1998.** Three classes of long-term evolutionary dynamics by whether
  adaptive evolutionary activity is absent, bounded or unbounded, from diversity, new evolutionary
  activity and mean cumulative evolutionary activity, each normalised against a neutral shadow (a
  copy of the system with selection replaced by random choice). Echo showed bounded activity; the
  authors suspected no existing artificial system had unbounded activity
  [snippet: https://people.reed.edu/~mab/papers/alife6.pdf].
- **Channon's fix, and the test of it** (Stout and Spector, GECCO 2005). The shadow population drifts
  away from the real population, and "the longer the period since the shadow was initialized to match
  the real run, the less relevant the shadow is"; Channon resets the shadow to match the real
  population at each snapshot and normalises per component. Stout and Spector tried to break the
  statistics with unlifelike systems (a genetic algorithm with static fitness and others) and
  found the statistics "robust to our attempts to break it" but with shortcomings; in a system without
  selection, "activity in the system was due almost entirely to neutral mutations, soon replaced by
  other neutral mutations", which the shadow subtracts [read: GECCO paper text extracted locally from
  https://gpbib.cs.ucl.ac.uk/gecco2005/docs/p137.pdf].
- What it does NOT show: that the statistics detect open-endedness in a simulator with a changing
  environment; no source reports the cost of running shadows beside a large-population run.

---

## Part 6. Development cost: growing a body from a genome

- I found no published measurement of what fraction of an artificial-embryogeny run goes to
  development against evaluation. A GECCO 2005 paper argues that adding a development phase carries
  its own cost without, in the snippet, giving the size; development typically runs in discrete steps
  per cell [snippet: https://gpbib.cs.ucl.ac.uk/gecco2005wks/papers/0273.pdf and
  https://en.wikipedia.org/wiki/Artificial_development]. Another paper notes fitness evaluation can
  dominate when complex behaviour is wanted.
- Techniques named in the sources for cutting it: none found measured. From the software side only:
  the Factorio and FLAME GPU findings (skip what is idle; keep per-agent data small) and Haller's
  point that work done once per genome rather than once per individual per generation is where the
  large factors come from (neutral mutation overlay after the run). Caching a body by genome hash,
  growing only on mutation and coarse developmental steps are [memory] standard practice in
  evolutionary computation; I opened no source that measures any of them.
- Arithmetic for scale [calc]: a body grown from a genome each generation costs
  (individuals) x (developmental steps). For 5,000 individuals and 5,000 generations that is 2.5 x 10^7
  development calls; even at 10 ms each that is about 70 hours single-threaded, about 3 hours over 24
  cores, against 2.5 x 10^10 life ticks (Part 3.4), so development is a small share unless it takes
  more than about 10^3 times a single life tick. This is not a measurement.

---

## End-of-note tables

### (a) Published agent-count and speed figures by technique and hardware

| Technique | Agents | Speed | Hardware | What the agent is | Source |
|---|---|---|---|---|---|
| JAX GPU ecology, neural agents | up to 131,072 capacity (60,000+ live) on 1024 x 1024 | 40 to 55 world steps/s | one H100 | about 22.5k-parameter policy, no development | [read: arxiv.org/html/2510.18221] |
| same | 4,096 on 64 x 64 | 750 steps/s | one H100 | same | same |
| same, [calc] | 1.8 to 7.2 M agent-steps/s | | one H100 | same | same |
| JaxLife | 32 to 256 agents | 65,536 steps run; no rate | one A100 | deep-net agents | [read: arxiv.org/html/2409.00853v1] |
| FLAME GPU 2, spatial bins + RTC | 1,000,000 | 2.1 ms/step (H100), 2.7 (A100), 3.7 (V100) [calc from totals] | H100 PCIe, A100 SXM4, V100 SXM2 | point with a force rule | [read: rse.shef.ac.uk] |
| FLAME GPU 2, brute force | 1,000,000 | 4.7 s/step (H100) [calc] | same | same | same |
| FLAME GPU 2 capacity | 200 M | n/a | 32 GB V100 | minimal circle | [read: eprints PDF] |
| FLAME GPU 2 Sugarscape | 16 M | linear scaling | V100 | grid agents | [read: eprints PDF] |
| Craftax-Classic (batched independent worlds) | 4,096 envs | 405,618 steps/s including training | RTX 4090 | one agent per env | [read: arxiv.org/html/2402.16801v1] |
| Madrona Hide-and-Seek | thousands of worlds | over 1.9 M steps/s | one GPU (model not read) | rigid-body agents | [snippet: madrona-engine.github.io] |
| Brax Ant | batch | millions steps/s (one device); hundreds of millions (TPU v3 8x8) | TPU | rigid body | [read: ar5iv 2106.13281] |
| Agents.jl against Mesa/NetLogo/MASON | toy models | 13.7 to 120.5 times slower for others | CPU | grid agents | [snippet: Agents.jl comparison] |
| ALIEN | "millions of particles" | claim only | NVIDIA CC 7.5+ | particles | [read: github.com/chrxh/alien] |
| Avida | 3,600 organisms | 100,000 updates run | CPU | virtual-CPU program | [snippet: arxiv.org/pdf/1309.0719] |
| SLiM 3.1 + tree recording, N = 10,000, L = 10^8 | 10,000 | 100,000 generations in 4.35 h | 2.9 GHz i7 laptop | genome only | [read: PMC6393187] |
| SLiM 3.1 + tree recording, neutral N = 500 | 500 | 5,000 generations in 4.4 s | same | genome only | same |

### (b) Methods for joining timescales and the error each brings

| Method | Error or failure documented | Source |
|---|---|---|
| Super-individuals / cohorts | below 10,000 individuals density falls outside the individual model's 95% band; wrong spatial pattern; whole lump dies at once | `08` section 1.1 (Parry and Evans) |
| Skip updates and predict (Factorio robots) | only visual interpolation allowed; skip caps 20 and 60 ticks | [read: fff-421] |
| Deactivate when idle (roboports) | none reported; 40 times cheaper on that entity | [read: fff-421] |
| Long coupling interval, time-averaged fluxes | shallow mixed layers (cubed wind); excited gravity wave; changed SST, MJO, ENSO | [snippet: IPCC AR4 8.2.6; MPI-ESM] |
| Asynchronous or periodically synchronous coupling | fails with high internal variability (Voss and Sausen) | [snippet: MPI-ESM result list] |
| Projective integration / equation-free | needs scale separation; microsolver plus extrapolation error | [snippet: arxiv 0806.1621] |
| HMM | needs a macro model with a missing closure | [snippet: Princeton HMM review] |
| Surrogate of an ABM | valid only inside the training range; accuracy mixed across surrogates | [snippet: PMC8830643; arxiv 2108.08809] |
| Rescaling a population-genetic model to run faster (Haller) | "can introduce artifacts" | [read: PMC6393187] |
| Neutral burn-in by recapitation | exact only if burn-in fully neutral | [read: PMC6393187] |

### (c) What fast evolutionary simulators do that agent worlds do not

- They do not simulate lives. A SLiM or fwdpp individual is a genome and a fitness value computed
  once per generation, so cost per generation is individuals times loci, not individuals times ticks.
- They record genealogy and defer all neutral variation (50 times for neutral N = 500, 19 times with
  background selection at N = 10,000, over 10^6 times for admixture ancestry, over 4 x 10^5 for
  burn-in) [read: PMC6393187].
- They replace neutral burn-in by a coalescent (recapitation).
- They are designed for population sizes of 500 to 10^5 and generations up to 10^5, with run times of
  seconds to hours on a laptop (same page).
- They carry spatial and non-Wright-Fisher models (SLiM 3 and 4) but no source gives a rate for
  those.
- Agent worlds in the sources run one world of up to about 10^5 interacting agents (JAX ecology) or
  10^6 to 10^8 simple agents (FLAME GPU), each doing a per-tick controller or rule, and show no
  genealogy record and no coalescent shortcut.

### (d) Requirements for exact repeatability, as the sources state them

1. Same initial state and same inputs give the same per-tick state; detect divergence with a
   per-tick checksum [read: gafferongames; box2d; factorio].
2. No operation whose result depends on thread schedule: atomics, mutexes, unordered reductions;
   fixed merge order (Box2D's OR of per-thread bit arrays) [read: box2d].
3. Floating point: fixed rounding and precision, no fast-math, fused multiply-add off, no vendor
   trig or reciprocal-estimate instructions, own sin/cos/atan2 where needed, same compiler and
   flags, or fixed-point and integers [read: gafferongames; box2d].
4. Randomness a pure function of identifiers (counter-based: Philox or Threefry), never a shared
   sequential stream or global generator (Factorio excluded a global-RNG feature from threading)
   [read: random123 paper; fff-421].
5. GPU: summation order and kernel fusion must be fixed or avoided; the only large-scale GPU ecology
   paper found did not repeat from a seed [read: arxiv.org/html/2510.18221].
6. Same-machine repeatability is attainable; cross-machine is not guaranteed even in lockstep games
   (gafferongames).

### (e) Known kinds of artefact and the checks that caught them

| Kind | Case | Check or fix reported |
|---|---|---|
| Integration or time-step error gives energy | Sims and Cheney creatures; soft robots | Energy and momentum diagnostics (Brax style); smaller step |
| Collision or engine bug | creatures launched; NERO walls; Q*bert | human inspection of behaviour |
| Fitness loophole | somersaults; GenProg empty list | allow initial energy to dissipate; new measure (which was gamed again) |
| Hidden regularity | alternating poison order | randomise order |
| Test detection | Ofria organisms | track replication rate along lineages live |
| Numeric overflow | Feldt brake | inspection |
| Evaluation-order exploit | multiplexer; FPGA coupling | repeat on another chip or engine |
| Neutral drift read as adaptation | evolutionary activity | neutral shadow with per-component normalisation (Channon) |
| Seed luck | HalfCheetah halves; p = 0.031 type I error | at least 20 samples, Bonferroni, Welch's test |
| Lumping artefacts | aphid super-individuals | compare to the individual model across the whole range and also spatially |
| Speed-up rescaling | population-genetic rescale | run unscaled with tree recording first |

### (f) What nobody has reported (in what I could open)

- Generations per hour for embodied organisms with neural controllers and developed bodies at
  thousands of individuals.
- A bit-exact repeatable GPU agent ecology at 10^4 or more agents; the one large paper found says
  its does not repeat.
- Throughput of a neural controller separated from sensing and world update in an interacting agent
  world.
- Run-time breakdown of artificial embryogeny and measured savings from caching by genome.
- Errors of super-individuals or cohorts when individuals carry heritable neural controllers.
- Equation-free or HMM error when the coarse state does not fix the genotype distribution.
- A SLiM 4 benchmark for non-Wright-Fisher spatial models with a quantitative trait, in individuals
  per second.
- Replicate counts for evolutionary simulations (the field has seed counts for RL: at least 20).
- Cost of shadow-run controls beside a large-population run, and shadow normalisation applied to
  embodied lineages.
- Fast-forward error reports from Stellaris, Crusader Kings, Cities: Skylines or Dwarf Fortress
  (mentions exist; no measured error).
