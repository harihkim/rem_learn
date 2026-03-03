# The Unified Roadmap
## Math × Electronics × Rust — One Interleaved Plan

> **Target:** Robotics · Embedded Systems · HPC · AI/ML/DL
> **Pace:** ~20 hrs/week → ~24 months · ~35 hrs/week → ~14–16 months
> **Philosophy:** Math leads, Electronics and Rust run in parallel, projects converge all three.
> **Track Order:** Math tracks follow **A → D → B → C** — ML/optimization and HPC math first, control/robotics and DSP when hardware demands them.

> [!IMPORTANT]
> **This is not three roadmaps duct-taped together.** The order below is designed so that every concept in one lane is immediately useful in the other two. If you learn SVD on Monday (Math), you compress an image with it on Tuesday (Rust), and understand why your ADC readings need filtering on Wednesday (Electronics). That's the compounding effect.

---

## How to Read This Document

Each month block has **three parallel lanes**. On any given day, you choose which lane to work in based on energy and variety. The rule:

- 🧮 **Math** — ~40% of study time in early months, tapering to ~25% later
- ⚡ **Electronics** — ~30% of study time, increasing as you build hardware
- 🦀 **Rust** — ~30% of study time in early months, increasing as you write real code

> [!TIP]
> **The 48-Hour Rule applies to everything.** Every concept — math theorem, circuit behavior, Rust pattern — must produce something real within 48 hours. No exceptions.

### ⚠️ Ecosystem Staleness Warning

This roadmap was written in **February 2026**. The Rust embedded and ML ecosystems are unusually volatile — `esp-hal` vs `esp-idf-hal` trade-offs, Embassy's API stability, and `candle` vs `Burn` positioning shift on roughly 6-month cycles. Before starting any Phase 9+ Rust domain track:

1. Check the crate's GitHub: last commit date, open issues, breaking changelog entries
2. Read the latest "Are We Embedded Yet" / "Are We Learning Yet" status pages
3. Ask in the relevant Discord/Matrix channel: "Is X still the recommended approach for Y?"

Core Rust (Phases 1–8) and math/electronics fundamentals don't go stale. Domain-specific tooling does.

### 🔬 Hardware Tool Tiers

Don't let equipment stall your progress. Pick the tier you can afford:

| Tool | Plan A (Best) | Plan B (Budget) | Plan C (Minimum) |
|---|---|---|---|
| **Oscilloscope** | Rigol DS1054Z (~₹25,000) | Budget DSO138 kit (~₹2,000) or makerspace/college lab | Sound-card scope via Soundcard Oscilloscope (free software) — low-frequency only (<20kHz) |
| **Logic Analyzer** | Saleae Logic (~₹15,000) | ₹1,500 USB logic analyzer (8ch) — handles UART/I2C/SPI perfectly | Same ₹1,500 analyzer — non-negotiable before Phase 4 |
| **Soldering** | Temperature-controlled station (Hakko/TS100) | TS100 portable (~₹3,000) | Basic iron + flux + patience |
| **Dev Board** | ESP32-S3 + STM32 Nucleo | ESP32 (you already have one) | ESP32 only to start |

### 📋 Monthly Integration Checkpoint

Every month, produce **one integration artifact** that proves all three lanes touched the same concept. Format:

```
📁 month-XX-checkpoint/
├── math/       — derivation or proof (scan handwritten, or LaTeX)
├── rust/       — code implementing the math concept (with tests)
├── electronics/ — measurement screenshot or LTSpice simulation
└── README.md   — one paragraph connecting all three
```

This is your portfolio backbone. By Month 24, you'll have 24 of these — each showing cross-domain competence.

### 📐 Recurring Discipline: Requirements Engineering

From Month 5 onward, every project should include:

- **Timing budget:** Control loop period, sensor update rate, worst-case latency
- **Power budget:** Per-subsystem current draw, peak vs average, headroom margin
- **Interface contracts:** Data format, units, update frequency, error handling between modules
- **Known failure modes:** What breaks first and how you detect it

This is the engineering discipline that separates "it works on the bench" from "it works in the field."

---

## Month 1: Bootstrap Everything

**Goal:** Get all three toolchains set up and working. Build basic fluency in each lane so you can start compounding.

### 🧮 Math — Phase 0: Prerequisites

- **Boolean algebra & bitwise math** — AND/OR/XOR/NOT, De Morgan's laws, bit masking, shift-as-multiply/divide; set bit n: `reg |= (1 << n)`, clear: `reg &= ~(1 << n)`
- **Number systems** — binary, hex, signed vs unsigned, two's complement, overflow/underflow, IEEE 754 intuition (sign/exponent/mantissa)
- **Complex numbers** — $z = a + bi$, polar form $re^{i\theta}$, Euler's formula $e^{i\theta} = \cos\theta + i\sin\theta$, conjugate, modulus — prerequisite for Fourier, Laplace, Z-transform, and quaternion intuition
- **Discrete math** — sets, logic, proof techniques, combinatorics, FSMs
- **Trigonometry & coordinate geometry** — unit circle (from memory), sin/cos/tan, dot/cross products in 2D/3D
- **Graph fundamentals** — adjacency list/matrix representations, BFS, DFS, Dijkstra, A\*, minimum spanning trees, topological sort

> **48-Hour:** Implement a binary/hex converter in Rust. Visualize the unit circle with labeled angles. Implement BFS/DFS on a simple graph.

### ⚡ Electronics — Phase 0 + Phase 1 Start

- **Setup:** Acquire breadboard, resistor/capacitor kit, LEDs, jumper wires, a decent multimeter, and a ~₹1,500 logic analyzer (before Phase 4)
- Install **LTSpice** (free, industry standard) — simulate every circuit before building

**Safety & "Don't Kill Parts":**

> [!CAUTION]
> Learn these habits *before* you power anything on.

- **Current-limited bench supply** — set a current limit before powering; if no bench supply, USB charger + inline 500mA fuse prevents shorts
- **Fuse habits** — always have a fuse in your power path; calculate the right rating for expected peak current
- **LiPo handling** — never charge unattended, never discharge below 3.0V/cell, never puncture; use a LiPo-safe bag; understand C-rating (1000mAh 20C = 20A max)
- **ESD basics** — touch grounded metal before handling ICs; use anti-static mat + wrist strap for MOSFETs, ICs, PCBs
- **Safe probing** — connect scope/multimeter ground *before* signal probe; understand ground loop risks with mains-powered scopes
- **Avoid mains voltage** — stick to low-voltage battery or isolated USB supplies exclusively

**Start Phase 1:** Voltage, current, resistance — Ohm's Law $V = IR$ and Power $P = VI$; Kirchhoff's Laws (KVL & KCL); series vs parallel networks; RC/RL time constants; AC basics (frequency, RMS, sine waves)

> **48-Hour:** Build an LED + resistor circuit. Measure current with your multimeter. Simulate the same circuit in LTSpice and compare values.

### 🦀 Rust — Phase 1-2: Basics + Ownership Begins

- **Toolchain habits:** `cargo check` constantly (faster than full builds); `clippy` from day 1 — it teaches idiomatic Rust passively; `cargo fmt` on every save
- **Basics:** Variables & mutability (`let` vs `let mut`); scalar widths (`u8`/`u16`/`u32`/`u64`, `f32`/`f64`) — when you write memory-mapped register code, `u8` vs `u32` is the difference between correct and broken firmware; `String` vs `&str`; expression-based control flow
- **Ownership (Weeks 2-3):** The Three Laws; move semantics; Copy types vs moved types; borrowing (`&T` vs `&mut T`); slices (`&[T]`, `&str`); **read compiler errors actively — they are the best teacher**

> **48-Hour:** Write a Rust program that converts between binary/hex/decimal (uses Math Phase 0). Fight the borrow checker on string manipulation — that friction is the learning.

### 🔗 Convergence Point

Your binary/hex converter uses **Math** number systems, is **written in Rust**, and directly applies to **Electronics** (reading register values, understanding data widths).

### ✅ Month 1 Success Criteria

> **Do not advance until this repo exists:**
> 1. Rust binary/hex converter (compiles, has tests, passes `clippy`)
> 2. LTSpice file + breadboard photo + measured current for LED circuit
> 3. One page of handwritten math notes (scanned/photographed)
> 4. `README.md` connecting all three

| Resource | Lane |
|---|---|
| 3Blue1Brown "Essence of Linear Algebra" (start watching) | Math |
| *Practical Electronics for Inventors* Ch. 1–2 | Electronics |
| The Rust Book Chapters 1–5 + Rustlings | Rust |

---

## Month 2: The Core Trinity

**Goal:** Linear algebra foundations, RC circuits, and Rust structs/traits — the three pillars everything else stands on.

### 🧮 Math — Phase 1: Linear Algebra + Calculus Start

- Vectors, matrices, dot/cross products, linear transformations
- **Coordinate transforms as a habit** — frames, basis changes, Jacobians as "change of variables," small-angle approximations; reduces friction when entering SE(3), EKF linearization, and kinematics later
- Rank, determinant, null space, column space
- Eigenvalues/eigenvectors — behind PCA, stability analysis, graph Laplacians
- **Matrix decompositions:** LU, QR, Cholesky, SVD — $A = U\Sigma V^T$; SVD underpins PCA, pseudo-inverses, singularity detection, data compression
- **Condition number** $\kappa(A) = \sigma_{\max}/\sigma_{\min}$ — introduce here; ill-conditioned systems appear everywhere
- **Sparse matrices:** CSR/CSC awareness — so Track D doesn't feel alien later
- **Start Calculus:** Limits, derivatives, chain rule, partial derivatives, gradients $\nabla f$, Jacobian matrix, Hessian

> **48-Hour:** Implement matrix multiplication from scratch in Rust. Compute eigenvalues of a 2×2 matrix by hand, verify with code. Store a sparse matrix in CSR format.

### ⚡ Electronics — Phase 1 Finish + Phase 2 Start

- Series vs parallel resistor/capacitor networks
- **RC circuits** — time constants, low-pass filtering; this is Fourier analysis made physical
- AC fundamentals: frequency, RMS, sine waves
- **Phase 2:** Passive component markings & tolerances (resistor color codes, capacitor codes — learn to read without looking up)
- Diodes + flyback protection (non-negotiable around inductors/motors)
- **BJT vs MOSFET switching** — MOSFET is the most important component in this entire roadmap; it's the switch inside every CPU, GPU, and FPGA; learn it deeply
- **Op-Amps** — inverting/non-inverting, comparator, voltage follower
- **Voltage regulators** — LDO vs buck trade-offs (heat vs efficiency); powering MCUs cleanly is non-trivial
- 555 Timer — optional but builds timing circuit intuition

> **48-Hour:** Build an RC low-pass filter on a breadboard. Simulate in LTSpice. Measure the time constant. See math (exponential decay, $\tau = RC$) become physically real.

### 🦀 Rust — Phase 3-4: Structs + Traits + Testing

- Structs, `impl` blocks, enums as algebraic data types, `match`
- `Option<T>`, `Result<T, E>`, the `?` operator; `thiserror` for custom error types once comfortable
- Module system: `mod`, `pub`, file-per-module layout, workspaces
- **Start Phase 4:** Traits, generics, trait bounds, associated types
- Lifetimes: `'a` annotations, elision rules, `'static`
- **Testing structure:** Unit tests (`#[cfg(test)]` modules), integration tests (`tests/` dir), doc-tests (`///`), `#[should_panic]`, `Result<(), E>` return types in tests — start now, practice always

> **48-Hour:** Build a CLI traffic-light FSM with enums + `match`. Define `trait Sensor<T>` with associated types, implement for 2 mock sensors. Write tests for both.

### 🔗 Convergence Point

Your matrix multiply in Rust uses **Math** LA concepts, and your RC filter project introduces **time constants** — the physical manifestation of **eigenvalues** (system response rates). The `trait Sensor` you define in Rust is exactly what you'll use for real sensors in Electronics Phase 5+.

| Resource | Lane |
|---|---|
| Strang's *Intro to Linear Algebra* or 3B1B series | Math |
| *Practical Electronics for Inventors* Ch. 2–4 | Electronics |
| The Rust Book Chapters 5–11 + Rustlings | Rust |

---

## Month 3: Signals, Sensors, and Iterators

**Goal:** Probability, analog signal chains, and Rust iterators/closures — the data pipeline trinity.

### 🧮 Math — Phase 1: Probability + Fourier

- Probability distributions: Gaussian, Bernoulli, Binomial, Poisson, Categorical
- Bayes' theorem, conditional probability, joint/marginal distributions, covariance matrices
- MLE and MAP estimation; hypothesis testing, confidence intervals
- **Fourier Analysis:** Continuous FT: $\hat{f}(\xi) = \int f(x) e^{-2\pi i \xi x} dx$, DFT intuition and matrix form, convolution theorem
- Why Fourier is universal: signal analysis (Electronics), positional encodings (ML), spectral methods (HPC), ADC analysis (Embedded)

> **48-Hour:** Generate a noisy sine wave in Rust, compute its DFT, identify the dominant frequency. Compare with your ESP32 ADC readings later.

### ⚡ Electronics — Phase 2 Finish + Phase 2.5: Analog Signal Chain

- **ADC fundamentals** — resolution (10-bit = 1024 steps), reference voltage, quantization noise floor; **Nyquist condition** $f_s \geq 2f_{\max}$ where $f_{\max}$ is the highest frequency *actually present* (including noise) — anything above half your sample rate reaching the ADC gives aliased readings that *look* valid but are wrong
- **Anti-alias filters** — RC low-pass before the ADC pin; calculate cutoff $f_c = \frac{1}{2\pi RC}$ to reject above Nyquist; this is your Phase 1 RC filter applied to a real problem
- **Op-amp reality checks** — output swing limits (rail-to-rail vs non-R2R), input common-mode range, gain-bandwidth product; an op-amp that works perfectly in LTSpice can oscillate on a breadboard if you ignore these
- **Sensor front-ends** — voltage dividers for thermistors/LDRs/FSRs, Wheatstone bridges for strain gauges, transimpedance amplifiers for photodiodes
- **Noise budgeting** — thermal noise, quantization noise, supply noise; the difference between ±2°C and ±0.1°C is mostly circuit design, not the sensor
- **Signal conditioning chain** — sensor → amplification (op-amp) → filtering (anti-alias) → ADC; understand gain and noise at each stage

> **48-Hour:** Build a thermistor temperature logger: voltage divider → RC anti-alias filter → ESP32 ADC. Compare readings with and without the filter — see aliasing in action.

### 🦀 Rust — Phase 5-6: Iterators + Concurrency

- Collections: `Vec<T>`, `HashMap<K, V>`, `VecDeque<T>`
- Iterator model: lazy evaluation, `.map()`, `.filter()`, `.collect()`, `.fold()`, `.zip()`
- Closures and `move` closures
- **Phase 6:** Smart pointers (`Box`, `Arc`, `Mutex`, `Cow`), threads, `mpsc` channels
- `Arc<Mutex<T>>` for shared mutable state
- **Property-based testing:** `proptest` or `quickcheck` — generate randomized inputs to stress-test invariants; excellent for numerical correctness ("does this function always return finite values?")

> **48-Hour:** Build a multi-threaded sensor simulator: N threads produce `f32` readings into `Arc<Mutex<Vec<f32>>>`, one thread consumes and prints mean/variance (uses Math probability concepts). Add `proptest` to verify statistical properties.

### 🔗 Convergence Point

Your sensor simulator generates noisy data (**probability** from Math), your thermistor logger deals with the **same noise** in the physical world, and the anti-alias filter is a **Fourier** concept made into a physical RC circuit. All three lanes hit "noisy signals" simultaneously.

---

## Month 4: Discrete World + Digital Logic

**Goal:** Bridge continuous math to discrete systems. Digital electronics begins. Rust async prepares for embedded.

### 🧮 Math — Phase 2: Bridge

- First/second-order linear ODEs — math of anything evolving over time
- **Laplace Transform** — converts ODEs to algebra; transfer functions, poles/zeros, Bode plots
- **Discrete-Time:** Sampling, aliasing, Nyquist–Shannon, difference equations, discretization mindset ($s$-domain → $z$-domain)
- **Z-Transform** — discrete counterpart to Laplace; digital filters and sampled-data systems on MCUs
- Numerical ODE solvers: Euler, RK4, stability regions
- **Optimization vocabulary:** loss functions, constraints, gradient descent as "follow $-\nabla f$", learning rate, conditioning as optimization difficulty, least squares as minimization
- **Timer & clock math:** $f_{\text{timer}} = \frac{f_{\text{clock}}}{(\text{Prescaler}+1)(\text{Period}+1)}$, PWM duty cycle, UART baud rate error

> **48-Hour:** Simulate a spring-mass-damper system using RK4 in Rust. Animate its response. Then discretize it and compare Euler vs RK4 stability.

### ⚡ Electronics — Phase 3 + Phase 4: Lab Discipline + Digital

- **Phase 3 exit criteria:** Measure voltage/current/resistance without blowing a fuse; trigger scope on a PWM waveform and read duty cycle/frequency; decode an I2C transaction with your logic analyzer and identify address/data bytes; produce a solder joint that passes a tug test
- **Phase 4:** Number systems (already done in Math!), logic gates, **NAND universality** (NAND alone can build everything)
- Combinational circuits: multiplexers, decoders, adders, comparators
- Sequential circuits: flip-flops (D, JK), registers, counters
- **FSMs** — the mental model behind all firmware and hardware design; master this
- Boolean algebra, Karnaugh maps for simplification

> 📚 *Nand to Tetris* (free, [nand2tetris.org](https://nand2tetris.org)) — do this before buying Morris Mano

> **48-Hour:** Design a 4-bit binary counter using flip-flops. Simplify a Boolean expression with a K-map. Decode an I2C transaction on your logic analyzer.

### 🦀 Rust — Phase 7-8: Async + `no_std`

- **Phase 7:** `async fn` / `.await`, `Future` trait, executors (`tokio`), async vs threads
- **Async pitfall:** Blocking inside async code (`std::thread::sleep` in an `async fn`) stalls the executor. Use `tokio::time::sleep` or `embassy_time::Timer` instead.
- Macros: `macro_rules!`, derive macros, attribute macros — read fluency, not writing mastery
- **Phase 8:** `#![no_std]`, `core` vs `std` vs `alloc`, feature flags
- `unsafe` blocks, raw pointers (`*const T`, `*mut T`), `embedded-hal` trait awareness
- **Embedded prep:** Read `embedded-hal` trait definitions (`I2c`, `Spi`, `Gpio`, `Delay`, `Pwm`). Write a mock driver generic over these traits. Test on desktop with `embedded-hal-mock` crate before any hardware.

> **48-Hour:** Build an async task scheduler with `tokio::select!`. Then compile a `#![no_std]` library for a bare-metal target — your green light for embedded Rust.

### 🔗 Convergence Point

FSMs appear in **all three lanes simultaneously**: Math (discrete-time systems), Electronics (digital logic FSMs), and Rust (enum-based state machines + the `Future` trait is literally an FSM). This is the deepest convergence point in the entire plan.

> **Milestone project:** Implement a traffic-light FSM three ways — as a math state diagram, as a digital logic circuit in simulation, and as a Rust `enum` + `match` state machine.

---

## Month 5–6: Bare Metal + ML Math

**Goal:** Write firmware, control real hardware, and build the mathematical foundation for ML/AI. Electronics and Rust merge permanently while Math Track A gives you the optimization theory underpinning all of machine learning.

### 🧮 Math — Track A: ML / Optimization

- **Optimization Theory:** Convexity, convex sets and functions, gradient descent, SGD, momentum, Adam — convergence conditions
- Lagrange multipliers, KKT conditions for constrained optimization
- **Information Theory:** Shannon entropy $H(X) = -\sum p(x) \log p(x)$, cross-entropy loss, KL divergence, mutual information
- **Automatic Differentiation:** Computational graphs as DAGs, forward-mode AD (JVPs), reverse-mode AD (VJPs = **backpropagation**), dual numbers ($\epsilon^2 = 0$)
- **Advanced Probability:** Markov chains, HMMs, Bayesian networks, variational inference, ELBO
- **Graph Laplacians & GNN Math:** $L = D - A$, spectral graph convolution, GNN message passing
- **Tensor Calculus:** Tensor rank, contraction, Einstein summation notation
- **Quantization Math:** Affine mapping $r = S(q - Z)$, INT8 reformulation, per-layer vs per-channel scaling, QAT vs PTQ

> **48-Hour:** Build a scalar autograd engine from scratch in Rust (micrograd-style, ~100 lines). Then implement SGD + Adam optimizers and train a tiny model on synthetic data.

### ⚡ Electronics — Phase 5-6: MCU + Protocols

- **Phase 5:** GPIO, PWM, ADC, DAC via register-level C on ESP32
- Interrupts & timers (non-blocking code), memory model (stack/heap/`.bss`/`.data`/`.text`, linker scripts)
- Bitwise register manipulation: `|=`, `&=`, `~`, `<<` — the core skill of embedded C
- DMA — move data without CPU involvement; bootloader basics (power-on to `main()`)
- **Debugging:** GDB + OpenOCD + JTAG/SWD — step through a HardFault to find the faulting instruction

**Phase 6 — Protocols** (always verify with logic analyzer; never trust):

| Protocol | Speed | Use Case |
|---|---|---|
| **UART** | Low | Debug console, GPS, Bluetooth modules |
| **I2C** | Medium | IMUs, EEPROMs, OLED displays (multi-device bus) |
| **SPI** | High | Flash memory, high-speed sensors, displays |
| **CAN** | Medium | Multi-node robot control, automotive (differential) |
| **USB** | High | Host/device communication |
| **Ethernet / PCIe** | Very High | HPC interconnects, FPGA ↔ CPU |

> **48-Hour:** Write a bare-metal UART terminal on ESP32 without `printf`. Read an I2C IMU sensor manually (write your own I2C driver in C).

### 🦀 Rust — Track A: Embedded ESP32

- **Choose your workflow:** `esp-idf-hal` (std-like, uses esp-idf-svc) vs `esp-hal` (pure `no_std`); different trade-offs in ecosystem maturity, binary size, and APIs
- Flashing + debugging: `espflash`, `probe-rs`, `defmt` (deferred formatting for `no_std` logging)
- GPIO, I2C, SPI, UART, ADC, PWM using `embedded-hal` traits; understand peripheral ownership (singletons)
- Interrupts & DMA, Embassy async executor, `embassy-time` timers
- **Know RTIC exists:** [RTIC](https://rtic.rs/) provides mathematically provable deadlock-free concurrency for hard real-time; choose Embassy for async ergonomics or RTIC for formal real-time guarantees
- **Sim-first option:** Use [Wokwi](https://wokwi.com/) (browser-based ESP32 simulator) to test `esp-hal` code without hardware
- **Platform-agnostic drivers** — write drivers generic over `embedded-hal` traits so they work on ESP32, STM32, nRF, or any conforming HAL

> **48-Hour:** Blink an LED on ESP32 using Rust + `esp-hal`. Then read your I2C IMU sensor — the same one you just read in C. Compare the experience.

### 🔗 Convergence Point

You're doing the **same hardware task** (reading an IMU over I2C) in both **C** (Electronics Phase 5) and **Rust** (Track A). Meanwhile, the **autograd engine** you built in Math Track A is the exact mechanism that trains the neural networks you'll eventually deploy on this same ESP32. The quantization math connects forward to TinyML deployment later.

> **Milestone project:** Platform-agnostic I2C sensor driver in Rust — generic over `embedded-hal` traits, tested with mocks on desktop, deployed on real ESP32 hardware.

---

## Month 7–9: Architecture + HPC

**Goal:** Understand what happens inside your MCU and CPU. Math Track D and computer architecture are the same topic from two angles — study them together.

> [!WARNING]
> **This block is dense.** Architecture + RTOS + Embedded Linux + HPC math is a lot. Treat Embedded Linux (Phase 10.5) as "minimum Buildroot + cross-compile" — don't go deep into Yocto or custom drivers until a project demands it. Get Phase 9 and 10 solid first.

### 🧮 Math — Track D: HPC Math

- **Memory Access Math:** Strides ($\Delta = N \times \texttt{sizeof(T)}$ for column-access), cache line utilization (64-byte lines; stride-1 = 1 miss per 16 floats), blocked algorithms (tile $T$: $3T^2 \times 4 \leq L1$)
- **SIMD / Vectorization:** Throughput = register width / element width; vectorizability conditions (no loop-carried deps, unit stride, aligned)
- **Roofline Model:** $\text{Perf} = \min(\text{Peak FLOPS}, \text{AI} \times \text{Mem BW})$ — compute-bound vs memory-bound
- **Numerical Analysis:** Floating-point error propagation, catastrophic cancellation, condition numbers (deepened), root-finding (Newton-Raphson, bisection), forward vs backward stability
- **Iterative Solvers:** Conjugate Gradient (SPD systems), GMRES (general sparse), preconditioning
- **Graph Partitioning:** Spectral partitioning via Fiedler vector, METIS-style multilevel — used in MPI-parallel PDE solvers
- **Parallel Computing:** Amdahl's Law $S = 1/((1-p) + p/n)$, Gustafson's Law, work-span model ($T_1/T_\infty$), communication complexity
- **Advanced HPC** (optional depth): Multigrid methods ($O(N)$ for elliptic PDEs), domain decomposition (Schwarz, FETI), GPU occupancy math, communication-avoiding algorithms ($s$-step Krylov)

> **48-Hour:** Profile your matrix multiply kernel from Month 2. Plot it on the Roofline Model. Identify whether it's compute-bound or memory-bound. Then tile it and re-profile.

### ⚡ Electronics — Phase 9-10-10.5: Architecture + RTOS + Embedded Linux

- **Phase 9:** CPU internals (ALU, registers, program counter, instruction cycle); pipelining (fetch → decode → execute → writeback; hazards, stalls, forwarding); memory hierarchy (L1/L2/L3/DRAM — know the latency numbers); ISAs (ARM = your MCUs, RISC-V = open/growing, x86 = HPC clusters); Harvard vs Von Neumann; virtual memory & MMU
- **Phase 10:** FreeRTOS — tasks, scheduler, semaphores, mutexes, queues, event groups; priority inversion (classic RTOS bug); when bare-metal ISR-driven design beats RTOS
- **Phase 10.5** (keep lean): Cross-compilation (`arm-none-linux-gnueabihf-gcc`), device trees (`.dts`, overlays, `compatible` strings), character device driver (`open`/`read`/`write`/`ioctl`), Buildroot minimal image (not Yocto yet), userspace access (`/dev/`, `sysfs`, `mmap`)
- **Platform:** Raspberry Pi for learning, Jetson Nano/Orin for robotics + ML inference

> **48-Hour:** Build a simple CPU in Logisim — ALU + register file + instruction fetch. Create a FreeRTOS app with tasks communicating via queues. Build a minimal Buildroot image with a "Hello World" kernel module.

> 📚 *Nand to Tetris* Part II, then Patterson & Hennessy *Computer Org & Design: ARM Edition*

### 🦀 Rust — Track B: HPC

- Rayon: `par_iter()`, `into_par_iter()`, parallel `fold`/`reduce`
- `criterion` benchmarking, `flamegraph` profiling, `cargo-show-asm` for assembly inspection
- Cache-conscious layout: struct-of-arrays vs array-of-structs, `#[repr(C)]`, false sharing
- SIMD: `std::simd` (nightly) or `packed_simd2`; auto-vectorization via compiler hints
- FFI to C/Fortran numeric libraries (BLAS/LAPACK via `cblas`/`lapack` crates)
- GPU compute: `wgpu` for cross-platform compute shaders; for CUDA-specific work, `cuda-sys`/`cudarc`
- MPI (if distributed): `mpi` crate; understand `Send`/`Sync` implications

> **48-Hour:** Parallelize your matrix multiply with Rayon. Benchmark with `criterion`. Compare struct-of-arrays vs array-of-structs layout. Inspect the generated assembly.

### 🔗 Convergence Point

This is the **pure performance convergence**: the **Roofline Model** (Math Track D) explains why your matrix multiply (Rust Track B) is slow, the **memory hierarchy** (Electronics Phase 9) is *why* cache misses cost 100× more than L1 hits, and **Amdahl's Law** tells you exactly when parallelism stops helping. You're seeing the same concept — **data movement costs more than computation** — from math, hardware, and software simultaneously.

> **Milestone project:** Custom GEMM kernel in Rust — Rayon-parallelized, cache-tiled, benchmarked against BLAS, profiled with `flamegraph`, plotted on the Roofline Model.

---

## Month 10–13: Control & Robotics

**Goal:** Make things move precisely. Math Track B, motors, and Rust converge on control theory. This is the **mega-convergence** — the most rewarding phase of the entire roadmap.

### 🧮 Math — Track B: Robotics Math

- **3D Geometry:** Rotation matrices $SO(3)$, homogeneous transforms $SE(3)$, Euler angles & gimbal lock, axis-angle
- **Quaternions:** $q = w + xi + yj + zk$, SLERP interpolation; **Dual Quaternions** — unify rotation + translation (30–40% more efficient than SE(3) matrices)
- **DH Parameters** for systematic forward kinematics
- **Jacobians & Singularities:** Geometric Jacobian $J(q)$: $\dot{q} \to \dot{x}$; singularity detection via SVD ($\sigma_{\min} \approx 0$); **Damped Least Squares** $J^\dagger_\lambda = J^T(JJ^T + \lambda^2 I)^{-1}$
- **Control Theory:** PID, Ziegler-Nichols tuning, state-space ($\dot{x} = Ax + Bu$, $y = Cx + Du$), controllability/observability (Gramians), root locus, Bode plots, Nyquist criterion
- **State Estimation:** Linear Kalman Filter, EKF, UKF, particle filters, SLAM (factor graphs, pose graph optimization)
- **MPC:** $\min_u \sum (x_k^T Q x_k + u_k^T R u_k) + x_N^T P x_N$, DARE, real-time QP (100–1000 Hz); Lyapunov stability
- **Lie Groups & Lie Algebras:** $SO(3)$, $SE(3)$ as smooth manifolds; exponential/logarithmic maps — the backbone of modern state estimation and EKF linearization
- **Featherstone's Spatial Vectors** (advanced, optional): 6D spatial vectors, Articulated Body Algorithm ($O(N)$ forward dynamics) — relevant if *writing* a physics engine, optional if *using* one

> **48-Hour:** Compute forward kinematics of a 2-joint planar arm using `nalgebra` in Rust. Implement a 1D Kalman filter fusing noisy position + velocity measurements.

### ⚡ Electronics — Phase 7-8: Motors + Control

- **Phase 7:** H-bridge circuits (understand shoot-through failure mode), motor drivers (L298N → DRV8833/DRV8825), flyback diodes — always protect your MCU from inductive spikes
- DC/servo/stepper motors — characteristics, PWM vs step/dir, torque vs speed tradeoffs
- Buck/boost converters for battery-powered robots; battery & power budgeting (LiPo, 18650; calculate peak draw for all actuators; add 30% headroom)
- **Phase 7.5 — Mechanical Integration:** Learn OnShape (browser-based, free); prefer off-the-shelf aluminum extrusion/laser-cut acrylic/3D printing services early; cable management & strain relief (the #1 field failure mode in hobby robots); graduate to custom CAD when projects demand it
- **Phase 8:** PID control on a real motor (not just simulation!), IMU sensor fusion (complementary filter)
- Quadrature encoders via interrupts for closed-loop control; ROS 2 basics

> [!TIP]
> **Couple Phase 7 and 8 tightly.** Every control-theory concept in Phase 8 should be proven on hardware from Phase 7. Build a motor + encoder setup, then close the loop with PID. Interleave, don't serialize.

> **48-Hour:** Build a PID-controlled DC motor with encoder feedback. Tune by hand (Ziegler-Nichols). See overshoot, oscillation, and steady-state error in real life.

### 🦀 Rust — Track C: Robotics

- `nalgebra` for linear algebra, transforms (SE3), quaternions — the de facto Rust robotics math library
- Typestate patterns for compile-time state transition enforcement
- Deterministic control loops with fixed-rate timing guarantees (`Instant::now()` + busy-wait vs OS timer)
- `r2r` or `rclrs` for ROS 2 integration; pub/sub patterns
- Implement a Kalman filter in Rust with iterator pipelines
- `rapier` for rigid-body physics simulation and collision detection
- **Rerun** for time-series visualization of point clouds, 3D transforms, sensor streams — debugging robotics in the terminal is impossible

> **48-Hour:** Implement a PID controller in Rust. Run it on ESP32 controlling the same motor from Electronics Phase 7. Visualize sensor data and control response with Rerun.

### 🔗 Convergence Point

This is the **mega-convergence**: you're implementing **PID control** (Math Track B) on a **real motor** (Electronics Phase 7-8) using **Rust firmware** (Track C). The Kalman filter you derived mathematically runs on hardware you built, written in a language whose type system prevents the data races that would crash your control loop. Your HPC knowledge from Month 7–9 means your control loop runs efficiently.

> **Milestone project:** Self-balancing robot — IMU (I2C, Rust driver) + PID controller (Math) + DC motors (Electronics H-bridge) + ESP32 firmware (Rust Embassy). This is the canonical intermediate robotics project and it uses ALL THREE roadmaps.

---

## Month 14–18: FPGA + DSP + AI Hardware

**Goal:** Design custom hardware, master DSP implementation, and deploy ML on the edge. Math Track C provides the implementation-level signal processing you need for hardware filter design.

> [!WARNING]
> **This block is broad.** Treat it as "pick 1–2 capstones first, defer others." If your primary interest is robotics + embedded ML, prioritize PCB design + TinyML deployment. If it's HPC, prioritize FPGA + CUDA. You can't master all of Phase 11–13 simultaneously — and you don't need to.

### 🧮 Math — Track C: DSP Implementation + Phase 4: Convergence Zone

- **DSP:** FFT (Cooley-Tukey radix-2 butterfly, $O(N \log N)$), Z-Transform for FIR/IIR filter design, windowing functions (Hann, Hamming — reduce spectral leakage)
- **Computer Arithmetic:** IEEE 754 deep dive (denormals, NaN, ±∞, rounding modes), fixed-point Q-format (Q15, Q8.8), overflow detection, saturation arithmetic, unit analysis + scaling discipline through fixed-point pipelines
- **DMA Math:** Ring buffer modulo indexing $(idx + 1) \bmod N$, power-of-two bitmask optimization $(idx + 1)\ \&\ (N-1)$, alignment constraints, buffer sizing ($N \geq f_s \times t_{\text{proc}} \times \texttt{sizeof(sample)}$)
- **Discrete PID:** Tustin (bilinear) discretization, anti-windup integrator clamping, fixed-point gain scaling to prevent overflow
- **Phase 4 Convergence:** TinyML (quantization + fixed-point + DMA pipelines), Neural ODEs & PINNs, differentiable simulation (AD + rigid body + GPU), **Reinforcement Learning for Robotics** (MDPs + MPC + Featherstone dynamics + GPU-parallel simulation — requires all tracks simultaneously), sparse matrix methods unifying all tracks

> **48-Hour:** Implement Cooley-Tukey FFT in Rust. Design a fixed-point FIR filter in Q15 format. Quantize a PyTorch model to INT8 and deploy via TFLite Micro on ESP32.

### ⚡ Electronics — Phase 11-13: PCB + FPGA + HPC/AI Hardware

**Phase 11 — PCB Design** (KiCad): Schematic → layout → Gerber → fabrication (JLCPCB, ~₹500–800 for 5 boards)

- Signal/power integrity: trace impedance, decoupling capacitor placement, ground planes
- **EMI/EMC fundamentals** (critical for motor-driven robots):
  - EMI sources: brush arcing, PWM switching transients, inductive kickback
  - Grounding strategy: star grounding, ground plane partitioning (motor currents away from analog traces), via stitching
  - Ferrite beads on motor power lines (rated by impedance at frequency, not resistance)
  - Common-mode chokes on signal lines leaving your PCB
  - Decoupling rules: 100nF ceramic at every IC power pin, 10µF bulk at board entry, as close to pins as possible
  - Shielding: when to use shielded enclosures, cables, or copper pour stitched with vias

**Phase 12 — FPGA** (Verilog/SystemVerilog):

- Clocking: clock domains, synchronizers (2-flop for CDC/metastability), PLLs
- FSMs in hardware: Mealy vs Moore machines
- Pipelining in hardware; AXI bus protocol
- **Exit criteria:** UART transceiver passes simulation + hardware; can explain CDC and why 2-flop prevents metastability; pipeline meets timing constraints
- Projects (in order): LED blink with clock divider → VGA signal generator → UART transceiver → **Custom RISC CPU** (capstone of Phase 4 through 12)
- **Board guidance:** Digilent Basys 3 (Artix-7, ~₹9,000–12,000) or Terasic DE10-Nano (Cyclone V, has hard ARM cores)

**Phase 13 — HPC/AI Hardware:**

- SoCs (Zynq/MPSoC): ARM + FPGA on one chip
- Hardware acceleration: FFT, matrix multiply on FPGA via AXI
- **HLS (High-Level Synthesis)** — write C/C++ that compiles to FPGA hardware (Vitis HLS, Intel HLS Compiler); faster iteration than raw Verilog for algorithm-heavy accelerators
- PCIe & high-speed interfaces; CUDA programming (warps, blocks, grids, shared memory, occupancy, warp divergence)
- Systolic arrays (TPU/Tensor Core architecture); neural network accelerator concepts (weight-stationary, output-stationary, row-stationary dataflows)
- TFLite Micro deployment on STM32/ESP32

> **48-Hour:** Design your first PCB in KiCad for a motor-driven robot. Implement a UART transceiver in Verilog. Build a hardware FFT accelerator on FPGA.

### 🦀 Rust — Track D: AI/ML

- **Choose your target:** Inference (deploy trained models) vs training (build loops); Rust ML is usually about integrating systems
- `PyO3` for Rust ↔ Python interop, `maturin` for building Python packages backed by Rust
- Inference: `candle` (Hugging Face) or `ort` (ONNX Runtime bindings)
- Training: **Burn** — comprehensive DL framework (WGPU, LibTorch, ndarray backends)
- `polars` for dataframe operations, `ndarray` for tensors, `serde` + `csv`/`parquet` for serialization
- Performance measurement: benchmark with `criterion`, profile memory, compare against Python baseline

> **48-Hour:** Load a pre-trained ONNX model in Rust. Run batch inference on a dataset. Profile with `criterion`. Compare latency against Python baseline.

### 🔗 Convergence Point

**Everything converges here.** The **FFT** you implement in Math Track C runs on the **FPGA** you program in Electronics Phase 12. The **quantization math** (Track A, now applied) maps to **INT8 multiply-accumulate units** on hardware. The **fixed-point arithmetic** from Track C is how your Verilog hardware actually computes. And the Rust inference pipeline ties it all together from the software side.

> **Milestone project:** FPGA-accelerated signal processing pipeline — sensor input → FPGA edge detection/FFT → results sent to ESP32 running a quantized ML model → actuator output.

---

## Month 19–24: Capstones & Convergence

**Goal:** Build portfolio-grade projects that prove mastery across all three domains. Pick at least one.

### 🏆 Capstone 1: Autonomous Sensor-to-Actuator Robot

Combines: Math (Kalman filter, PID, kinematics) + Electronics (motors, sensors, custom PCB) + Rust (Embassy, `nalgebra`, state machines)

- Custom PCB with ESP32 + IMU + motor drivers (your own KiCad design, fabricated)
- Rust firmware: async sensor reading → Kalman filter → PID controller → motor output
- ROS 2 integration for high-level planning

### 🏆 Capstone 2: FPGA-Accelerated Vision Pipeline

Combines: Math (convolution, FFT, edge detection) + Electronics (FPGA, AXI, camera interface) + Rust (host-side control, data pipeline)

- Camera → FPGA edge detection → coordinates to robot arm via AXI/UART
- ARM CPU runs ROS 2; FPGA handles real-time vision

### 🏆 Capstone 3: Edge ML Inference System

Combines: Math (quantization, INT8 math) + Electronics (TFLite Micro on MCU) + Rust (inference service, benchmarking)

- Quantized model deployed on ESP32 via TFLite Micro
- Sensor → DMA → preprocessing → inference → actuator
- Latency budgeted for real-time (e.g., keyword spotting < 100ms)

### Rust Domain Capstones (from Rust Roadmap)

| Track | Capstone | Skills Forced |
|---|---|---|
| **Embedded** | ESP32 sensor driver + async task graph via Embassy | Driver design, async embedded, interrupt handling, `defmt` |
| **HPC** | Matrix/tensor operation kernel with Rayon + `criterion` + cache-conscious layout | Rayon, benchmarking, memory layout, SIMD |
| **Robotics** | Sensor → filter → controller pipeline with clear stage boundaries | `nalgebra`, state machines, control loops, messaging |
| **AI/ML** | ML inference service: load ONNX model, batch inference, report accuracy + latency | Model loading, data pipelines, benchmarking, `PyO3` |

---

## Weekly Rhythm Template

| Day | Focus | Time |
|---|---|---|
| **Monday** | 🧮 Math — new concept + derivation | 3 hrs |
| **Tuesday** | 🦀 Rust — implement yesterday's math concept in code | 3 hrs |
| **Wednesday** | ⚡ Electronics — theory + LTSpice simulation | 3 hrs |
| **Thursday** | ⚡ Electronics — build on breadboard + measure | 3 hrs |
| **Friday** | 🦀 Rust — Rustlings/Book chapter + exercises | 3 hrs |
| **Saturday** | 🔗 Convergence project — combine all three lanes | 4 hrs |
| **Sunday** | Review + Light reading + Plan next week | 1 hr |

**Total:** ~20 hrs/week

> [!NOTE]
> This is a template, not a prescription. Some weeks you'll spend 80% on electronics because you're debugging a circuit. Other weeks it's all Rust because the borrow checker has you in a chokehold. That's fine — the weekly rhythm self-corrects over months.

---

## Progress Tracking

After each study session, write one line:

```
2026-03-01 | Math  | Phase 0 | De Morgan's laws, bitwise ops | Wrote hex converter in Rust ✅
2026-03-02 | Rust  | Phase 1 | Variables, mutability, types   | Rustlings variables complete ✅
2026-03-03 | Elec  | Phase 0 | Safety rules, multimeter setup | Measured battery voltage ✅
```

If you can't write the last column, you didn't follow the 48-hour rule.

### 📝 Documentation Habit (Start Month 5)

Every 48-hour project from Month 5 onward should produce:

- [ ] Schematic or block diagram
- [ ] Bill of materials (BOM) for hardware projects
- [ ] Test procedure (what you measured, expected vs actual)
- [ ] Known failure modes and limitations
- [ ] Git commit with passing tests

This discipline builds the portfolio that your Month 19–24 capstones depend on.

### 🔄 Spaced Repetition Architecture

The 48-hour rule ensures first contact, but concepts like Fourier transforms, ownership semantics, and KVL **will** fade without deliberate revisiting. This system has two layers:

#### Layer 1: Micro-SR — Per-Concept Active Recall

After learning any significant concept (a math theorem, a circuit behavior, a Rust pattern), follow this schedule:

| Day | Action | Time | Example (Fourier Transform) |
|---|---|---|---|
| **Day 0** | Learn + 48-hour project | — | Derive DFT, implement in Rust |
| **Day 1** | **Recall quiz** — explain it without notes, from memory | 5 min | "What does the DFT matrix look like? Why $O(N^2)$?" |
| **Day 3** | **Active test** — re-derive the key equation or re-explain the circuit | 10 min | Write the DFT equation from scratch, identify where Cooley-Tukey saves work |
| **Day 7** | **Apply differently** — use the concept in a new context | 15 min | Use your DFT to analyze ADC samples from your thermistor logger |
| **Day 14** | **Teach it** — write a brief explanation as if for someone else | 10 min | Write a README section: "How DFT works and when to use FFT" |
| **Day 30** | **Connect it** — link to 2+ other concepts across lanes | 5 min | "DFT → anti-alias filter (Elec) → windowing (DSP) → positional encodings (ML)" |

**How to track:** Add a `review_queue.md` file. Each concept entry has 5 checkboxes (D1/D3/D7/D14/D30). Cross them off as you go. If you fail a recall, reset the schedule for that concept.

```
## Review Queue
- [x] [x] [x] [ ] [ ] Fourier Transform (learned 2026-03-15)
- [x] [x] [ ] [ ] [ ] Rust ownership rules (learned 2026-03-08)
- [x] [ ] [ ] [ ] [ ] KVL/KCL (learned 2026-03-03)
```

> [!TIP]
> You don't need Anki. A plain markdown file + discipline works. The act of writing the recall answer (not just thinking it) is what cements it. Keep a "recall journal" notebook — one handwritten page per concept.

#### Layer 2: Macro-SR — Project Rebuilds at Milestones

These are "rebuild earlier work with new tools" exercises — proof that your skills compounded:

| When | Revisit | What You Rebuild |
|---|---|---|
| **End of Month 2** | Month 1 converter | Rewrite your binary/hex converter using structs, `impl` blocks, and proper error handling from Phase 3 |
| **End of Month 4** | Month 2 matrix code | Rewrite your matrix multiply using traits and generics — make it generic over element type `T: Num` |
| **End of Month 4** | Month 1 RC filter | Re-simulate your RC filter in LTSpice, but now calculate the Bode plot and verify against your Phase 2 Laplace/Z-transform math |
| **End of Month 6** | Month 3 sensor simulator | Rewrite your threaded sensor simulator as an `async` Embassy-style task graph running on ESP32 |
| **End of Month 9** | Month 2 matrix multiply | Re-profile with `criterion`, tile for cache, parallelize with Rayon — apply everything from Math Track D and Rust Track B |
| **End of Month 13** | Month 4 traffic-light FSM | Rebuild the FSM as a typestate-pattern state machine in Rust, controlling a real motor + LED via ESP32 |
| **End of Month 18** | Month 6 I2C sensor driver | Redesign onto a custom PCB (KiCad), add EMI protection, implement the driver in fixed-point if applicable |

Each macro-revisit takes 2–4 hours. You'll be shocked at how much cleaner your Month 1 code becomes with Month 6 knowledge — and **that delta is the proof that you learned.**

---

## The Sensei's Rules

1. **Never move to the next phase in any lane until you can debug the current one.** In Math: derive it without notes. In Electronics: measure it with a probe. In Rust: explain the compiler error to an imaginary junior dev.

2. **The compiler is your co-sensei.** `rustc` and `clippy` teach Rust. LTSpice teaches circuits. Your multimeter teaches reality. Listen to all of them.

3. **Build ugly things fast, then rebuild them well.** Your first PID controller will overshoot wildly. Your first PCB will have a grounding mistake. Your first Rust driver will fight lifetimes. That's the curriculum.

4. **Cross-pollinate constantly.** Every math concept gets a Rust implementation. Every Electronics project eventually gets Rust firmware. Every Rust program touches hardware or math. No isolated knowledge.

5. **When stuck for more than 2 hours on one lane, switch lanes.** Your subconscious will solve the problem while you work on something else. This is not procrastination — it's parallel processing.

6. **Analysis paralysis on ordering is a trap.** The roadmap is modular by design. If you reach Month 7 and feel like motors before architecture, swap them — it takes 30 seconds. The plan adapts to you. **Start Month 1.**

---

## Master Resource Table

| Phase/Track | Math | Electronics | Rust |
|---|---|---|---|
| Foundation | Strang's *Intro to LA*; 3B1B videos | *Practical Electronics for Inventors* | The Rust Book + Rustlings |
| Bridge | *Mathematics for ML* (Deisenroth); Boyd's *Convex Optimization* Ch. 1–3 | *Nand to Tetris* | The Async Book |
| Embedded | — | *Making Embedded Systems* (White); ESP-IDF docs; STM32 Reference Manual | Embedded Rust Book; esp-rs docs; Embassy Book |
| Control/Robotics | *Modern Robotics* (Lynch & Park); *Probabilistic Robotics* (Thrun); Solà "micro Lie theory" (arXiv) | *Mastering FreeRTOS* (free PDF) | `nalgebra` docs; Rerun; Rapier |
| HPC | *Numerical LA* (Trefethen & Bau); Kirk & Hwu *Parallel Processors* | *Computer Org & Design* (Patterson & Hennessy); *Computer Architecture: A Quantitative Approach* (Hennessy & Patterson) | Rust Perf Book; Rayon docs |
| FPGA/Hardware | — | *FPGA Prototyping by Verilog Examples* (Pong Chu); Phil's Lab YouTube | — |
| AI/ML | Bishop's *Pattern Recognition*; *TinyML* (Warden); Baydin et al. AD survey | — | candle; Burn; PyO3 guide |
| DSP | *Digital Signal Processing* (Proakis & Manolakis); Brian McFee *Digital Signals Theory* (free) | *Linux Device Drivers* (Corbet et al., free) | — |

---

## Appendix A: Advanced Math Theory (Optional)

For research-track depth — not core engineering requirements:

- **Measure Theory** — rigorous probability, σ-algebras, Lebesgue integration; needed for kernel methods (RKHS) and theoretical ML proofs
- **Functional Analysis** — Hilbert/Banach spaces, operator theory; foundation of kernel SVMs and PINNs convergence guarantees
- **Stochastic Calculus (Itô)** — SDEs, Brownian motion, Itô's lemma; continuous-time Kalman filtering and RL policy gradients

---

## Appendix B: Rust Testing & Correctness Checklist

Accumulate these testing techniques as you progress:

| Phase | Technique | Tool |
|---|---|---|
| Phase 3+ | Unit tests, integration tests, doc-tests | `#[test]`, `cargo test` |
| Phase 4+ | `#[should_panic]`, `Result`-returning tests | Built-in |
| Phase 5+ | Property-based testing (random input generation) | `proptest` or `quickcheck` |
| Phase 6+ | Concurrency stress testing | `proptest` + `loom` |
| Phase 8+ | Hardware trait mocking (desktop testing) | `embedded-hal-mock` |
| Track B+ | Statistical benchmarking | `criterion` |
| Track B+ | Profiling + assembly inspection | `flamegraph`, `cargo-show-asm` |

**Rule:** Every Rust project must have tests. `cargo test` should be as reflexive as `cargo check`.

---

## Start Date: Today

> Phase 0 of all three lanes starts now. Open three tabs: The Rust Book Chapter 1, LTSpice download page, and 3Blue1Brown's "Essence of Linear Algebra" playlist. Install `rustup`. Unbox your breadboard. Grab a notebook for math derivations. Go.
