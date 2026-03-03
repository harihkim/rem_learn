# Rust Language Roadmap

> **Target domains:** Robotics · Embedded Systems (ESP32) · HPC · AI/ML/DL  
> **Timeline:** Phases 1–8: 9–10 weeks full-time · 13–15 weeks part-time · Phase 9+: ongoing, domain-driven  
> **Rating:** 10/10

> [!NOTE]
> **Timeline depends on background.** If you have C/C++ or systems programming experience, 9–10 weeks is achievable. If your background is primarily Python, JavaScript, or Java, budget 12–15 weeks — Phases 2 (ownership), 4 (lifetimes/traits), and 7 (async) will likely take longer than scheduled. Give yourself grace if the borrow checker wall takes 3–4 weeks to fully internalize.

---

## Phase 1: Tooling & The Absolute Basics — Week 1

Master the environment before anything else — Cargo is one of the best build systems in any language and will save you hours.

### Toolchain

- **`rustup`** — manages toolchain versions; use `rustup update stable` and `rustup target add` (you'll add bare-metal targets like `riscv32imc-unknown-none-elf` for ESP32 later)
- **`cargo`** — learn `build`, `run`, `check`, `test`, `clippy`, `fmt`; use `cargo check` constantly, it's faster than full builds
- **`clippy` from day 1** — it teaches idiomatic Rust passively by explaining *why* something is wrong, not just *that* it is

### Concepts

- **Variables & mutability** — immutable by default (`let`); explicit opt-in with `let mut`; this is foundational to safe concurrency later
- **Data types** — scalars: `i8`/`i16`/`i32`/`i64`, `u8`/`u16`/`u32`/`u64`, `f32`/`f64`, `bool`, `char`; know the exact bit-widths — when you write memory-mapped register code for ESP32, `u8` vs `u32` is the difference between correct and silently broken firmware
- **Functions & control flow** — functions, `if`/`else` as expressions (they return values), `loop`, `while`, `for`; Rust is expression-based — almost everything evaluates to a value
- **`String` vs `&str`** — `String` is heap-owned; `&str` is a borrowed slice; this trips everyone up early and appears everywhere

### Resources

| Resource | Role |
|---|---|
| The Book Chapters 1–3 | Primary structured text |
| Rustlings: `variables`, `functions`, `if`, `primitive_types` | Chapter-synced exercises |

---

## Phase 2: Ownership & Borrowing — Weeks 2–3

> **This is the wall. Take the full two weeks — do not rush it.** Everything downstream depends on *internalizing* this, not just memorizing it.

### Ownership Rules (The Three Laws)

1. Every value has exactly **one owner**
2. There can only be **one owner at a time**
3. When the owner goes out of scope, the value is **dropped** (memory freed automatically — no `free()`)

### The Mental Shift from C

In C you track ownership manually and hope. In Rust the compiler enforces it statically — undefined behavior becomes a compile error.

### Core Concepts

- **Move semantics** — assigning or passing a value transfers ownership; the original binding becomes invalid
- **Copy types** — scalars (`i32`, `bool`, etc.) are implicitly copied; heap types (`String`, `Vec`) are moved
- **Borrowing** — `&T` gives shared read-only access; `&mut T` gives exclusive write access; you can have one `&mut T` OR any number of `&T`, never both simultaneously — this eliminates data races at compile time
- **Slices** — `&[T]` and `&str` are borrowed views into contiguous memory; zero-cost, no copying; you will use these constantly in embedded buffers and HPC hot paths

### Key Practice

**Read compiler errors actively** — the borrow checker's errors are some of the best in any language; treat them as documentation, not obstacles.

### Resources

| Resource | Role |
|---|---|
| The Book Chapters 4–5 | Primary structured text |
| Rustlings: `move_semantics`, `references`, `slices` | Chapter-synced exercises |

---

## Phase 3: Structs, Enums, Modules & Error Handling — Weeks 3–4

Rust has no null, no exceptions. It replaces both with types that force you to handle every case — critical in embedded and robotics where silent crashes are unacceptable.

### Structs & Methods

- **Structs + `impl` blocks** — group related data; define methods with `impl`; no inheritance, but composition works cleanly

### Enums & Pattern Matching

- **Enums as algebraic data types** — Rust enums carry data, unlike C enums; `enum State { Idle, Moving(f32), Error(String) }` is a valid robotics state machine definition
- **`match`** — exhaustive pattern matching over enums; the compiler forces you to handle every variant; pairs with enums to make state machines bulletproof

### Module System & Project Organization

- **`mod`, `pub`, visibility rules** — how Rust organizes code; understand `mod.rs` vs file-per-module layout
- **Splitting code into multiple files and modules** — essential before you structure `no_std` libraries in Phase 8
- **Workspace organization** with `Cargo.toml` workspaces — manage multi-crate projects (e.g., a shared types crate + a driver crate + a binary crate)

### Error Handling

- **`Option<T>`** — replaces null; `Some(value)` or `None`; the compiler won't let you use the value without checking which variant you have
- **`Result<T, E>`** — replaces error codes and exceptions; `Ok(value)` or `Err(e)`; the `?` operator propagates errors up the call stack cleanly — one character that replaces 5 lines of C error-checking boilerplate
- **`thiserror`** (crate) — define clean custom error types for your own libraries; start using it once you're comfortable with `Result`

### Testing (Start Here, Practice Always)

- **Unit tests** with `#[cfg(test)]` modules — write tests alongside your structs and enums from day one
- **`#[test]`, `assert!`, `assert_eq!`, `assert_ne!`** — the core testing macros
- **`cargo test`** — run constantly; make it a reflex like `cargo check`

### Resources

| Resource | Role |
|---|---|
| The Book Chapters 5–9 (including **Chapter 7: modules**) | Primary structured text |
| Rustlings: `structs`, `enums`, `error_handling`, `modules` | Chapter-synced exercises |

---

## Phase 4: Traits, Generics & The Type System — Weeks 4–5

Every crate you will eventually use — `embedded-hal`, `nalgebra`, `candle`, `embassy` — is built entirely on traits and generics. You cannot read library documentation without this phase.

### Core Concepts

- **Traits** — Rust's interface system; define shared behavior: `trait Sensor { fn read(&self) -> f32; }`; implement for your own types with `impl Sensor for MyIMU`
- **Trait bounds** — constrain generics: `fn process<T: Sensor + Clone>(s: T)`; this is how Hardware Abstraction Layers work — `embedded-hal` defines traits like `I2c` and `SpiDevice`, and your driver works on any hardware that implements them
- **Generics** — write one function or struct that works for many types; zero runtime cost (monomorphized at compile time)
- **Associated types** — `type Output;` inside a trait definition; different from generic parameters because each implementor picks the type once (not the caller); heavily used in `Iterator` (`type Item`), `embedded-hal` (`type Error`), and `Future` (`type Output`); understand when to use associated types vs generic parameters

### Standard Traits to Know Cold

`Debug`, `Display`, `Clone`, `Copy`, `Iterator`, `From`/`Into`, `Default`

### Lifetimes

- Annotate how long borrows are valid: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`
- The compiler infers most lifetimes via elision rules, but you must understand them to write data structures and read library source
- **`'static`** is especially important in embedded (static buffers) and HPC (shared read-only state)

### Testing (Formalized)

- **Integration tests** in `tests/` directory — test your public API from the outside
- **Test organization** — unit tests in the same file, integration tests in `tests/`, doc-tests in `///` comments
- **`#[should_panic]`** and `Result<(), E>` return types in tests

### Resources

| Resource | Role |
|---|---|
| The Book Chapters 10–11 | Primary structured text |
| Rustlings: `generics`, `traits`, `lifetimes` | Chapter-synced exercises |

---

## Phase 5: Collections, Iterators & Closures — Weeks 5–6

Iterators are not just convenience — they compile to the same assembly as hand-written loops with zero overhead, and Rayon (HPC parallelism) is literally just `par_iter()` swapped onto regular iterator chains.

### Collections to Know

| Collection | Purpose | Domain Use |
|---|---|---|
| `Vec<T>` | Primary dynamic array, heap-allocated, growable | Everywhere |
| `HashMap<K, V>` | Key-value store | Sensor maps, config tables |
| `VecDeque<T>` | Double-ended queue | FIFO buffers in robotics pipelines |

### Iterator Model

- **Iterators are lazy** — `vec.iter().map(...).filter(...)` does no work until consumed
- **`.collect()`** materializes results; **`.fold()`** reduces; **`.zip()`** pairs two sequences
- **Implement the `Iterator` trait** on your own types to make them composable with the entire ecosystem

### Closures

- Anonymous functions that capture their environment
- **`move` closures** transfer ownership into the closure (needed for threads)

### Why This Matters for Your Domains

Rayon parallelism is `par_iter()` instead of `iter()` — everything else stays the same. You need fluent iterator thinking before that clicks.

### Resources

| Resource | Role |
|---|---|
| The Book Chapters 8, 13 | Primary structured text |
| Rustlings: `iterators`, `closures`, `vecs`, `hashmaps` | Chapter-synced exercises |

---

## Phase 6: Smart Pointers & Concurrency — Weeks 6–7

### Smart Pointers (Know What Each Solves)

| Type | Purpose | Your Domain Use |
|---|---|---|
| `Box<T>` | Heap allocation, single owner | Trait objects, recursive types |
| `Arc<T>` | Shared ownership across threads | HPC shared read-only data |
| `Arc<Mutex<T>>` | Shared mutable state across threads | Sensor data shared between threads |
| `Rc<T>` / `RefCell<T>` | Single-threaded shared mutability | Rarely needed; know it exists |
| `Cow<'a, T>` | Clone on Write — optionally owned | Zero-copy patterns in HPC & embedded buffers |

### Concurrency (Threads — HPC Path)

- **`std::thread::spawn`** + `move` closures
- **Message passing** via `std::sync::mpsc` channels — prefer this over shared state when possible
- **`Arc<Mutex<T>>`** for shared mutable state — Rust's type system makes data races a compile error, not a runtime surprise

### Testing: Property-Based

- **`proptest`** or **`quickcheck`** — generate randomized inputs to stress-test invariants; excellent for HPC numerical correctness ("does this function always return finite values?")

### Resources

| Resource | Role |
|---|---|
| The Book Chapters 15–16 | Primary structured text |
| Rustlings: `smart_pointers`, `threads` | Chapter-synced exercises |

---

## Phase 7: Async/Await — Weeks 7–8

> This phase is absent in most generic Rust roadmaps but is **non-negotiable** for your targets — Embassy (embedded async on ESP32) and modern robotics pipelines are fully async.

### Core Concepts

- **`async fn` and `.await`** — the compiler transforms async functions into state machines; zero runtime allocation per await point
- **`Future` trait** — understand what `async fn` desugars to; this demystifies Embassy's executor model
- **Executors** — the runtime that polls Futures; `tokio` for desktop/server; `embassy-executor` for bare-metal

### Async vs Threads

- **Async** is for I/O-bound concurrency (waiting on sensors, peripherals, network)
- **Threads** are for CPU-bound parallelism (HPC computation)

### Macros (Read Fluency)

- **Declarative macros** (`macro_rules!`) — understand the syntax enough to read them
- **Derive macros** — know that `#[derive(Debug, Clone, Serialize)]` generates trait implementations at compile time
- **Attribute macros** — `#[embassy_executor::main]`, `#[tokio::main]` — know they transform your function; you'll use these constantly

### Key Pitfall

Blocking inside async code (`std::thread::sleep` inside an `async fn`) stalls the executor. Use `tokio::time::sleep` or `embassy_time::Timer` instead.

### Resources

| Resource | Role |
|---|---|
| The Async Book (rust-lang.github.io/async-book) | Primary structured text |
| Embassy examples | Once moving to embedded |

---

## Phase 8: `no_std`, `unsafe` & Bare-Metal Bridge — Weeks 8–9

> **This is your gateway phase into embedded Rust** — complete this and you're ready to start the domain roadmap.

### `no_std` Fundamentals

- **`#![no_std]`** — strips the standard library; you keep the core language, lose file I/O, threads, heap allocation by default; essential for microcontrollers with no OS
- **`core` vs `std`** — `core` is the `no_std`-compatible subset; `alloc` crate adds heap structures back if you have an allocator
- **Feature flags** — embedded crates use `features = ["no_std"]` in `Cargo.toml` to toggle between environments; you'll configure these constantly

### `unsafe` Rust

- **`unsafe` blocks** — required for raw pointer manipulation, hardware register access, and FFI with C libraries
- **The rule:** minimize the `unsafe` surface, audit it carefully, and document *why* it's needed
- **Raw pointers** (`*const T`, `*mut T`) — only usable inside `unsafe`; map directly to C pointers; how you eventually read/write memory-mapped peripheral registers

### `embedded-hal` Trait Awareness

- **Read the `embedded-hal` trait definitions** — `I2c`, `Spi`, `Gpio`, `Delay`, `Pwm`
- **Connect Phase 4 knowledge to hardware** — the traits you learned to write and implement are the exact abstraction layer that makes embedded Rust portable across chips
- **Write a mock driver** — implement a driver struct that is generic over `embedded-hal` traits; test it with mock implementations on your desktop before any hardware

### Testing: Mocking Hardware Traits

- **Mock `embedded-hal` traits** for desktop testing — implement `I2c`, `Spi` etc. with fake data to test driver logic without hardware
- **`embedded-hal-mock`** crate — pre-built mock implementations for common traits

### Resources

| Resource | Role |
|---|---|
| The Book Chapters 19 (unsafe) | Primary structured text |
| `embedded-hal` docs | Trait definitions to study |
| Discovery Book (rust-embedded) | Guided embedded Rust intro |

---

## Milestone Projects

Build these in pure Rust before touching any domain library. Each project gates the skills from its preceding phases.

| After Phase | Project | Skills Exercised |
|---|---|---|
| **Phase 3** | **CLI state machine** — model a traffic light or robot arm state with enums + `match` + module organization | Enums, pattern matching, modules, error handling |
| **Phase 4** | **Generic sensor trait library** — define a `trait Sensor<T>` with associated types, implement for 2–3 mock sensor structs, write comprehensive tests | Traits, generics, lifetimes, testing, trait design |
| **Phase 5** | **Word/token frequency analyzer** — `HashMap` + iterators + file I/O + `Result` error handling | Collections, iterators, closures, error propagation |
| **Phase 6** | **Multi-threaded sensor simulator** — N threads produce `f32` readings into a shared `Arc<Mutex<Vec<f32>>>`, one thread consumes and prints stats | Smart pointers, concurrency, channels |
| **Phase 7** | **Async task scheduler** — two async tasks that "poll" fake sensors at different rates using `tokio`; use `tokio::select!` to handle whichever sensor responds first | Async/await, executors, `select!` pattern |
| **Phase 8** | **A `#![no_std]` library crate** that compiles cleanly for a bare-metal target — this is your green light to start the embedded + domain roadmap | `no_std`, feature flags, `embedded-hal` traits |

---

## Full Resource Stack

| Resource | Role | When |
|---|---|---|
| [The Rust Programming Language (The Book)](https://doc.rust-lang.org/book/) | Primary structured text | Phases 1–8 |
| [Rustlings](https://github.com/rust-lang/rustlings) | Chapter-synced exercises — do immediately after each Book chapter | Phases 1–6 |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | Code-first reference when The Book feels dense | Any phase |
| [The Async Book](https://rust-lang.github.io/async-book/) | Async/await deep dive | Phase 7 |
| [Comprehensive Rust (Google)](https://google.github.io/comprehensive-rust/) | Alternative angle on ownership & traits; great visual explanations | Phases 2–4 |
| [Programming Rust (O'Reilly)](https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/) | Deep reference for lifetimes, type system internals | Phase 4+ |
| [Rust Playground](https://play.rust-lang.org/) | Quick experiments without a project | Any phase |
| `cargo clippy` + `cargo fmt` | Passive idiom learning — run on every save | Day 1 onward |
| `cargo test` | Run constantly — make it a reflex | Phase 3 onward |

---

## Phase 9+: Domain Tracks — Ongoing

> Phases 1–8 give you **language mastery**. Phase 9+ branches into **domain-specific tooling, libraries, and workflows**. Pick your primary track and work through it; the others can follow in parallel or later.

---

### Track A: Embedded Systems (ESP32)

**Goal:** Ship firmware that runs on real hardware with real peripherals.

- [ ] **Choose your workflow** — ESP-IDF (`std`-like, uses `esp-idf-hal` + `esp-idf-svc`) vs pure `no_std` HAL (`esp-hal`); each has different trade-offs in ecosystem maturity, binary size, and available APIs
- [ ] **Flashing, debugging & logging** — `espflash`, `probe-rs`, `defmt` (deferred formatting for `no_std` logging); get a reliable flash → log → iterate cycle before writing driver code
- [ ] **Peripheral patterns** — GPIO, I2C, SPI, UART, ADC, PWM using `embedded-hal` traits; understand ownership of peripherals (singletons via PAC/HAL)
- [ ] **Interrupts & DMA** — hardware interrupt handlers, shared state with `critical-section` or `embassy` primitives; DMA for zero-CPU-cost data transfer
- [ ] **Embassy mini-phase (if async path)** — `embassy-executor` model, `#[embassy_executor::task]`, `embassy-time` timers, IRQ-driven async I/O; Embassy is purpose-built for embedded async and replaces RTOS-style task management
- [ ] **Platform-agnostic driver structure** — write drivers generic over `embedded-hal` traits so they work on ESP32, STM32, nRF, or any conforming HAL
- [ ] **Know RTIC exists** — [RTIC](https://rtic.rs/) (Real-Time Interrupt-driven Concurrency) is the other major embedded concurrency framework alongside Embassy; it provides mathematically provable deadlock-free concurrency for hard real-time systems; choose Embassy for async ergonomics or RTIC for formal real-time guarantees

| Resource | Role |
|---|---|
| [The Embedded Rust Book](https://docs.rust-embedded.org/book/) | Official embedded Rust guide |
| [esp-rs ecosystem docs](https://docs.esp-rs.org/) | ESP32-specific HAL + tooling |
| [Embassy Book](https://embassy.dev/book/) | Async embedded framework |
| [defmt docs](https://defmt.ferrous-systems.com/) | Efficient embedded logging |
| [Wokwi Simulator](https://wokwi.com/) | Browser-based ESP32 simulator — test `esp-hal` code without hardware |

---

### Track B: HPC (High-Performance Computing)

**Goal:** Write compute kernels that are competitive with C/Fortran and provably correct.

- [ ] **Rayon basics** — `par_iter()`, `into_par_iter()`, parallel `fold`/`reduce`; this is your primary entry point for shared-memory parallelism
- [ ] **Benchmarking** — `criterion` crate for statistically rigorous microbenchmarks; never optimize without measurement
- [ ] **Profiling** — `flamegraph`, `perf` (Linux), `cargo-instruments` (macOS); identify actual bottlenecks vs perceived ones
- [ ] **Cache & memory layout** — struct-of-arrays vs array-of-structs; `#[repr(C)]` for predictable layout; understand cache lines and false sharing in threaded code
- [ ] **SIMD / vectorization** — `std::simd` (nightly) or `packed_simd2`; auto-vectorization via compiler hints; inspect assembly with `cargo-show-asm`
- [ ] **FFI to C/Fortran numeric libraries** — link to BLAS/LAPACK/MKL via `cblas`/`lapack` crates; write an FFI wrapper exercise to bridge Rust and a C numeric routine
- [ ] **MPI (if distributed)** — `mpi` crate for multi-node parallelism; understand `Send`/`Sync` implications across process boundaries
- [ ] **GPU compute** — `wgpu` for cross-platform compute shaders (Vulkan, Metal, DX12) without locking into NVIDIA's CUDA ecosystem; write a simple parallel reduction or matrix multiply as a compute shader; for CUDA-specific work, explore `cuda-sys` / `cudarc`

| Resource | Role |
|---|---|
| [Criterion.rs](https://bheisler.github.io/criterion.rs/book/) | Benchmarking guide |
| [The Rust Performance Book](https://nnethercote.github.io/perf-book/) | Optimization patterns |
| [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph) | Profiling tool |
| [Rayon docs](https://docs.rs/rayon/latest/rayon/) | Parallel iterator API |
| [wgpu docs](https://docs.rs/wgpu/latest/wgpu/) | Cross-platform GPU compute |

---

### Track C: Robotics

**Goal:** Build deterministic, real-time-safe pipelines from sensor to actuator.

- [ ] **Math stack** — `nalgebra` for linear algebra, transforms (SE3), quaternions; `nalgebra` is the de facto Rust robotics math library
- [ ] **State machines (formalized)** — go beyond Phase 3's `enum` + `match`; use typestate patterns for compile-time state transition enforcement
- [ ] **Deterministic control loops** — fixed-rate loops with timing guarantees; understand `Instant::now()` + busy-wait vs OS timer patterns
- [ ] **Middleware & messaging** — ROS 2 integration via `r2r` or `rclrs`; pub/sub patterns; or custom channels for non-ROS systems
- [ ] **Sensor fusion & filtering** — implement a Kalman filter or complementary filter; combine with iterator pipelines from Phase 5
- [ ] **Physics simulation** — `rapier` for rigid-body dynamics and collision detection (often paired with `nalgebra`); essential for kinematics simulation, motion planning, and validating control algorithms offline
- [ ] **Visualization & debugging** — [Rerun](https://rerun.io/) for time-series visualization of point clouds, 3D transforms, and sensor streams; debugging robotics data in the terminal is impossible — Rerun is a Rust-native tool taking over this space

| Resource | Role |
|---|---|
| [nalgebra docs](https://docs.rs/nalgebra/latest/nalgebra/) | Linear algebra + transforms |
| [r2r (ROS 2 for Rust)](https://github.com/sequenceplanner/r2r) | ROS 2 client library |
| [Rapier](https://rapier.rs/) | Pure-Rust physics engine |
| [Rerun](https://rerun.io/) | Time-series data visualization |
| [Robotics with Rust](https://robotics.rs/) | Community resource list |

---

### Track D: AI/ML/DL

**Goal:** Build inference pipelines and ML systems in Rust, integrating with the Python ecosystem where needed.

- [ ] **Choose your target** — inference (deploy trained models) vs training (build training loops); Rust ML work is usually about integrating systems, not replacing Python notebooks
- [ ] **Rust ↔ Python interop** — `PyO3` for calling Python from Rust and vice versa; `maturin` for building Python packages backed by Rust
- [ ] **Inference runtime** — `candle` (Hugging Face) or `ort` (ONNX Runtime bindings); load a pre-trained model and run inference from Rust
- [ ] **Training framework** — [Burn](https://burn.dev/) is the most promising comprehensive DL framework written entirely in Rust, supporting both training and inference with multiple backends (WGPU, LibTorch, ndarray); explore once comfortable with inference-only workflows
- [ ] **Data pipeline ergonomics** — `polars` for dataframe operations; `serde` + `csv`/`parquet` for serialization; build a batch processing pipeline with proper error handling
- [ ] **Tensor operations** — `ndarray` for N-dimensional arrays; understand how it maps to NumPy mental models
- [ ] **Performance measurement** — benchmark your inference pipeline with `criterion`; profile memory usage; compare against Python baseline

| Resource | Role |
|---|---|
| [candle](https://github.com/huggingface/candle) | Minimalist inference framework |
| [Burn](https://burn.dev/) | Full training + inference DL framework |
| [PyO3 guide](https://pyo3.rs/) | Rust ↔ Python FFI |
| [Polars](https://docs.pola.rs/) | Fast dataframes |
| [Are We Learning Yet?](https://www.arewelearningyet.com/) | ML ecosystem tracker |

---

## Capstone Projects

> One per domain track. These force the domain-specific skills to appear and serve as portfolio pieces.

| Track | Capstone | Skills Forced |
|---|---|---|
| **Embedded** | **ESP32 sensor driver + async task graph** — I2C/SPI sensor driver (platform-agnostic via `embedded-hal`) + timer task + `defmt` logging, orchestrated by Embassy | Driver design, async embedded, interrupt handling, logging |
| **HPC** | **Matrix/tensor operation kernel** — custom GEMM or tensor op with Rayon parallelism + `criterion` benchmarks + cache-conscious memory layout | Rayon, benchmarking, memory layout, SIMD awareness |
| **Robotics** | **Sensor → filter → controller pipeline** — read IMU data (real or simulated), apply Kalman filter, output control commands; clear state machine + messaging boundary between stages | `nalgebra`, state machines, control loops, messaging |
| **AI/ML** | **ML inference service or CLI** — load a pre-trained model (ONNX or `candle`), run batch inference on a dataset, report accuracy + latency; proper error handling + `criterion` performance measurement | Model loading, data pipelines, benchmarking, `PyO3` (optional) |
