# Month 1: Bootstrap Everything
## Detailed Day-by-Day Study Plan

> **Goal:** Get all three toolchains set up and working. Build basic fluency in each lane so you can start compounding.
> **Time:** ~20 hrs/week (3 hrs/day × 5 weekdays + 4 hrs Saturday + 1 hr Sunday)
> **Start Date:** Sunday, March 1, 2026

> [!IMPORTANT]
> **Exit condition:** You do NOT advance to Month 2 until the [Month 1 Integration Checkpoint](#-month-1-integration-checkpoint) at the bottom of this document is complete.

---

## Resources to Have Open

| Resource | Lane | When |
|---|---|---|
| [3Blue1Brown — Essence of Linear Algebra](https://www.youtube.com/playlist?list=PLZHQObOWTQDPD3MizzM2xVFitgF8hE_ab) | Math | Start watching Week 1 Sunday |
| *Practical Electronics for Inventors* Ch. 1–2 | Electronics | Weeks 1–4 |
| [The Rust Book](https://doc.rust-lang.org/book/) Ch. 1–5 | Rust | Weeks 1–3 |
| [Rustlings](https://github.com/rust-lang/rustlings) | Rust | Throughout |
| [LTSpice Download](https://www.analog.com/en/resources/design-tools-and-calculators/ltspice-simulator.html) | Electronics | Day 0 |

---

## Pre-Month Checklist (Day 0 — Saturday, Feb 28)

Do this tonight:

- [ ] Install `rustup` → `rustc --version` works
- [ ] Run `cargo new hello && cd hello && cargo run` → "Hello, world!"
- [ ] Install `clippy`: `rustup component add clippy`
- [ ] Install `rustfmt`: `rustup component add rustfmt`
- [ ] Install Rustlings: `cargo install rustlings`
- [ ] Download and install LTSpice
- [ ] Create your Month 1 Git repo: `git init month-01-bootstrap`
- [ ] Order components (if not owned): breadboard, resistor kit (1/4W, 10Ω–1MΩ), capacitor kit (10pF–1000µF), assorted LEDs, jumper wires, multimeter
- [ ] Get a physical notebook for math derivations (this is NOT optional)
- [ ] Read the safety checklist below — internalize before powering anything
- [ ] Create folder skeleton inside your repo (makes every "save as…" step frictionless):
  ```
  mkdir math rust electronics measurements photos notes
  ```
- [ ] Record your DMM model and range settings in `measurements/measurements.md` (e.g., "Fluke 117, DC V 20V range"). If you have a second meter, also log measured resistor values vs labeled values — this makes your artifacts reproducible later.

### ⚡ Safety Rules (Memorize)

| Rule | Why |
|---|---|
| Set current limit on supply BEFORE powering | Prevents shorts from frying components |
| Fuse in every power path | Protects your circuit AND your supply |
| Touch grounded metal before handling ICs | ESD can kill MOSFETs instantly and invisibly |
| Connect ground probe FIRST, then signal probe | Prevents accidental short through scope ground |
| NEVER work with mains voltage | Use battery or isolated USB supplies only |
| LiPo: never below 3.0V/cell, never charge unattended | LiPo fires are real and savage |

---

## Week 1: Foundations (March 1–7)

> Theme: Boolean logic, number systems, first circuits, first Rust programs.

### Day 1 (Sunday, March 1) — 🔗 Kickoff: Setup Verification + Preview
**Time:** 1–2 hours

This is your gentle start. Verify everything from Day 0, get oriented.

- [ ] Verify: `cargo check` works on a fresh project
- [ ] Verify: `cargo clippy` and `cargo fmt` run without errors
- [ ] Verify: LTSpice opens and you can create a new schematic
- [ ] Verify: Rustlings runs: `rustlings` → see the first exercise
- [ ] Watch 3Blue1Brown "Essence of Linear Algebra" Ch. 1–2 (relaxed, no notes yet)
- [ ] Skim this entire document — know what's coming this month
- [ ] Create `review_queue.md` in your repo — you'll add entries starting tomorrow

---

### Day 2 (Monday, March 2) — 🧮 Math: Boolean Algebra & Bitwise Operations
**Time:** 3 hours

**Study:**
- [ ] Boolean algebra: AND, OR, XOR, NOT truth tables — write them out by hand
- [ ] De Morgan's Laws: $\overline{A \cdot B} = \bar{A} + \bar{B}$ and $\overline{A + B} = \bar{A} \cdot \bar{B}$
- [ ] Prove De Morgan's by truth table (all 4 input combinations)
- [ ] Bitwise operations: `&`, `|`, `^`, `~`, `<<`, `>>`
- [ ] Bit manipulation idioms:
  - Set bit n: `reg |= (1 << n)`
  - Clear bit n: `reg &= ~(1 << n)`
  - Toggle bit n: `reg ^= (1 << n)`
  - Check bit n: `(reg >> n) & 1`
  - Shift left = multiply by 2, shift right = divide by 2

**Practice (pen & paper):**
- [ ] Simplify: $\overline{(\bar{A} + B) \cdot (A + \bar{B})}$ using De Morgan's
- [ ] What is `0b1100_1010 & 0b1111_0000`? (answer: `0b1100_0000`)
- [ ] What is `0b0000_0001 << 5`? (answer: `0b0010_0000` = 32)

**Spaced repetition — add to `review_queue.md`:**
```
- [ ] [ ] [ ] [ ] [ ] De Morgan's Laws (learned 2026-03-02)
- [ ] [ ] [ ] [ ] [ ] Bit manipulation idioms (learned 2026-03-02)
```

---

### Day 3 (Tuesday, March 3) — 🦀 Rust: Setup + Variables + Types
**Time:** 3 hours

**Study (Rust Book Ch. 1–3):**
- [ ] `cargo new`, `cargo build`, `cargo run`, `cargo check`, `cargo clippy`, `cargo fmt`
- [ ] Variables: `let x = 5;` (immutable), `let mut x = 5;` (mutable)
- [ ] Scalar types: `i8`/`i16`/`i32`/`i64`/`i128`, `u8`/`u16`/`u32`/`u64`/`u128`, `f32`/`f64`, `bool`, `char`
- [ ] Why scalar widths matter: `u8` = one byte = one register on 8-bit MCU. When you write `0xFF` to a GPIO register, you need `u8`, not `u32`. This is firmware reality.
- [ ] `String` (owned, heap) vs `&str` (borrowed, usually stack/static)
- [ ] Compound types: tuples, arrays, `Vec<T>` preview
- [ ] Control flow: `if`/`else` (it's an expression!), `loop`, `while`, `for`
- [ ] Functions: `fn`, return values, expression vs statement

**Practice:**
- [ ] Rustlings: complete `variables`, `functions`, `if` sections
- [ ] Write a function `fn is_even(n: u32) -> bool`
- [ ] Write a function `fn celsius_to_fahrenheit(c: f64) -> f64`
- [ ] Run `cargo clippy` on your code — read every suggestion, understand why

**Spaced repetition:**
```
- [ ] [ ] [ ] [ ] [ ] Rust let/mut + scalar types (learned 2026-03-03)
```

---

### Day 4 (Wednesday, March 4) — ⚡ Electronics: Ohm's Law + First Circuit
**Time:** 3 hours

**Study (PEfI Ch. 1):**
- [ ] Voltage (V) = electrical pressure, Current (I) = flow rate, Resistance (R) = opposition
- [ ] **Ohm's Law:** $V = IR$, therefore $I = V/R$, $R = V/I$
- [ ] **Power:** $P = VI = I^2R = V^2/R$
- [ ] Resistor color code: learn the first 5 bands (Brown=1, Red=2, Orange=3, ... Gold=5%)
- [ ] LED forward voltage ($V_f$): typically 1.8V (red), 2.0V (green), 3.0V (blue/white)
- [ ] LED current limit: 20mA typical max; calculate resistor: $R = \frac{V_{supply} - V_f}{I_{LED}}$

**Build — LED Circuit:**
- [ ] Calculate: With 5V USB supply and red LED ($V_f$ = 1.8V), what resistor for 10mA?
  - $R = (5 - 1.8) / 0.01 = 320\Omega$ → use 330Ω (nearest standard value)
- [ ] Build on breadboard: 5V → 330Ω → LED → GND
- [ ] Measure actual current with multimeter (put it in SERIES, not parallel!)
- [ ] **After measuring current:** move the probe lead back to the V/Ω port immediately — leaving it in the A port is the classic way to blow the fuse (or the meter) on your next voltage measurement
- [ ] Compare measured current vs calculated — they should be within ~10%

**Simulate:**
- [ ] Open LTSpice. Build the same circuit: V1 (5V DC) → R1 (330Ω) → D1 (LED model) → GND
- [ ] Run DC operating point analysis. Compare simulated current to measured current.
- [ ] Save `.asc` file to your Git repo as `electronics/led_circuit.asc`

**Photo:** Take a photo of your breadboard circuit. Save to repo as `electronics/led_breadboard.jpg`

**Spaced repetition:**
```
- [ ] [ ] [ ] [ ] [ ] Ohm's Law V=IR + Power P=VI (learned 2026-03-04)
```

---

### Day 5 (Thursday, March 5) — ⚡ Electronics: KVL, KCL, Series & Parallel
**Time:** 3 hours

**Study (PEfI Ch. 2):**
- [ ] **Kirchhoff's Voltage Law (KVL):** Sum of voltages around any closed loop = 0
- [ ] **Kirchhoff's Current Law (KCL):** Sum of currents at any node = 0
- [ ] Series resistors: $R_{total} = R_1 + R_2 + ... + R_n$
- [ ] Parallel resistors: $\frac{1}{R_{total}} = \frac{1}{R_1} + \frac{1}{R_2}$; for 2 resistors: $R_t = \frac{R_1 R_2}{R_1 + R_2}$
- [ ] **Voltage divider:** $V_{out} = V_{in} \times \frac{R_2}{R_1 + R_2}$ — one of the most used circuits in all of electronics

**Practice (pen & paper first, then verify in LTSpice):**
- [ ] Three resistors in series: 100Ω + 220Ω + 470Ω across 9V. What is the current? What voltage across each?
- [ ] Two resistors in parallel: 1kΩ ∥ 2.2kΩ. What is the equivalent resistance?
- [ ] Voltage divider: 10kΩ and 4.7kΩ from 5V. What is $V_{out}$? Calculate, then simulate to verify.

**Build:**
- [ ] Build the voltage divider on breadboard. Measure $V_{out}$ with multimeter. Compare to calculation.
- [ ] **Tolerance target:** measured $V_{out}$ should match calculated value within ~5% (resistor tolerance is typically 1–5%); if you're off by >10%, suspect a wiring error before blaming components.

**Spaced repetition (Day 1 review of De Morgan's):**
- [ ] ✅ D3 recall: Can you state De Morgan's two laws without looking? Write them down. Check.

```
- [ ] [ ] [ ] [ ] [ ] KVL + KCL (learned 2026-03-05)
- [ ] [ ] [ ] [ ] [ ] Voltage divider (learned 2026-03-05)
```

---

### Day 6 (Friday, March 6) — 🦀 Rust: Ownership Begins
**Time:** 3 hours

**Study (Rust Book Ch. 4):**
- [ ] **The Three Laws of Ownership:**
  1. Each value has exactly one owner
  2. When the owner goes out of scope, the value is dropped
  3. There can be either one `&mut T` OR any number of `&T`, never both
- [ ] Move semantics: `let s2 = s1;` → `s1` is no longer valid (for non-Copy types)
- [ ] Copy types: all scalars (`i32`, `f64`, `bool`, `char`), tuples of Copy types
- [ ] References & borrowing: `&T` (shared, read-only) vs `&mut T` (exclusive, read-write)
- [ ] String slices: `&str` is a `&[u8]` that is guaranteed valid UTF-8
- [ ] Slices in general: `&[T]` — a view into a contiguous sequence

**Practice:**
- [ ] Rustlings: complete `move_semantics` and `primitive_types` sections
- [ ] Write code that INTENTIONALLY triggers these compiler errors, then fix them:
  - "value used after move"
  - "cannot borrow as mutable because it is also borrowed as immutable"
  - "cannot borrow as mutable more than once at a time"
- [ ] Write a function that takes `&str` and returns `String` — understand why

**Spaced repetition (Day 1 review of Rust types):**
- [ ] ✅ D3 recall: List all Rust scalar types from memory. What's the default integer type? (`i32`)

```
- [ ] [ ] [ ] [ ] [ ] Rust ownership — Three Laws (learned 2026-03-06)
```

---

### Day 7 (Saturday, March 7) — 🔗 Convergence: Number Systems + Hex Converter
**Time:** 4 hours

**Study — Math: Number Systems:**
- [ ] Binary → decimal conversion: $1011_2 = 1 \times 2^3 + 0 \times 2^2 + 1 \times 2^1 + 1 \times 2^0 = 11_{10}$
- [ ] Decimal → binary: repeated division by 2
- [ ] Hexadecimal: each hex digit = 4 bits. `0xAF` = `1010_1111` = 175
- [ ] Two's complement (signed integers):
  - Positive: same as unsigned
  - Negative: invert all bits, add 1. Example: $-5$ in 8-bit = `1111_1011`
  - Range for 8-bit: -128 to +127
  - Why: addition works without special cases for sign
- [ ] Overflow: `255u8 + 1` in Rust → panic in debug, wraps in release
- [ ] IEEE 754 intuition: `f32` = 1 sign bit + 8 exponent + 23 mantissa; rough range ±3.4×10³⁸; precision ~7 decimal digits

**Build — The Convergence Project: Binary/Hex/Decimal Converter in Rust:**
- [ ] Create `src/main.rs` with a CLI that:
  - Takes input like `0b1010`, `0xFF`, or `42`
  - Detects the base from prefix
  - Prints the number in all three bases
  - Example: input `0xFF` → output `bin: 0b11111111 | dec: 255 | hex: 0xFF`
- [ ] Use `match` for base detection
- [ ] Handle invalid input with `Result<T, E>` (even if basic)
- [ ] Run `cargo clippy` and fix all warnings
- [ ] Run `cargo fmt`
- [ ] Write at least 3 unit tests:
  - `#[test] fn test_binary_input()`
  - `#[test] fn test_hex_input()`
  - `#[test] fn test_decimal_input()`

**Why this project matters:**
- Uses **Math** (number systems, two's complement)
- Written in **Rust** (ownership, string parsing, error handling)
- Directly applicable to **Electronics** (reading register values: `0x3F` means bits 0–5 are set)

```
- [ ] [ ] [ ] [ ] [ ] Two's complement (learned 2026-03-07)
- [ ] [ ] [ ] [ ] [ ] IEEE 754 structure (learned 2026-03-07)
```

---

## Week 2: Deeper Math + Rust Ownership Wall (March 8–14)

> Theme: Complex numbers, trig, RC circuits, AC, Rust ownership mastery.

### Day 8 (Sunday, March 8) — Review + Plan
**Time:** 1 hour

- [ ] Review all SR items due today
- [ ] ✅ D7 review of De Morgan's: apply De Morgan's to simplify a new Boolean expression you haven't seen before
- [ ] Review your Git repo — is everything committed? Do tests pass?
- [ ] Scan and save all handwritten notes as `math/notes_week1.jpg`
- [ ] Plan Week 2 (look ahead below)

---

### Day 9 (Monday, March 9) — 🧮 Math: Complex Numbers & Euler's Formula
**Time:** 3 hours

- [ ] Complex number: $z = a + bi$ where $i^2 = -1$
- [ ] Arithmetic: addition, multiplication $(a+bi)(c+di) = (ac-bd) + (ad+bc)i$
- [ ] Conjugate: $\bar{z} = a - bi$; modulus: $|z| = \sqrt{a^2 + b^2}$
- [ ] Polar form: $z = r e^{i\theta}$ where $r = |z|$, $\theta = \text{atan2}(b, a)$
- [ ] **Euler's Formula:** $e^{i\theta} = \cos\theta + i\sin\theta$ — the most beautiful equation in math
  - At $\theta = \pi$: $e^{i\pi} + 1 = 0$ (Euler's identity)
- [ ] Multiplication in polar form: multiply magnitudes, add angles → rotation!
- [ ] **Why this matters:** Complex exponentials are the basis of Fourier transforms, Laplace transforms, Z-transforms, and quaternion rotations. This is the most reused prerequisite.

**Practice (pen & paper):**
- [ ] Compute $(3 + 4i)(1 - 2i)$ and verify $|z|$
- [ ] Convert $z = 1 + i$ to polar form
- [ ] Plot $e^{i\theta}$ for $\theta = 0, \pi/4, \pi/2, \pi, 3\pi/2$ on the unit circle (draw this!)

```
- [ ] [ ] [ ] [ ] [ ] Complex numbers + Euler's formula (learned 2026-03-09)
```

---

### Day 10 (Tuesday, March 10) — 🦀 Rust: Deep Ownership + Strings
**Time:** 3 hours

- [ ] Re-read Rust Book Ch. 4 — **this time, type every example manually**
- [ ] `String::from()`, `.push_str()`, `.clone()`, string concatenation pitfalls
- [ ] `fn first_word(s: &str) -> &str` — implement using slices
- [ ] Understand why `fn dangle() -> &String` doesn't compile (dangling reference)
- [ ] Practice: write functions that take `&String`, `&str`, `String` — understand when to use each
- [ ] Rustlings: `strings`, `vecs` sections

**Mini-project:** Extend your hex converter:
- [ ] Add two's complement display for negative numbers
- [ ] Parse `"-5"` → show 8-bit two's complement: `0b11111011`

---

### Day 11 (Wednesday, March 11) — ⚡ Electronics: RC Circuits Introduction
**Time:** 3 hours

- [ ] Capacitors: store charge ($Q = CV$), block DC, pass AC
- [ ] **RC time constant:** $\tau = RC$ — the time for voltage to reach 63.2% of final value
- [ ] Charging: $V(t) = V_{max}(1 - e^{-t/\tau})$
- [ ] Discharging: $V(t) = V_0 \cdot e^{-t/\tau}$
- [ ] After $5\tau$, capacitor is >99% charged/discharged (rule of thumb)
- [ ] This is a **low-pass filter**: high frequencies get attenuated, low frequencies pass through
- [ ] Cutoff frequency: $f_c = \frac{1}{2\pi RC}$

**Simulate (LTSpice):**
- [ ] Build RC circuit: V1 (5V step) → R1 (10kΩ) → C1 (100nF) → GND
- [ ] Run transient simulation. Measure the time constant from the curve.
- [ ] Calculate: $\tau = 10k \times 100n = 1ms$. Does the simulation match?
- [ ] Try different R and C values. See the time constant change.

**Build (if you have an oscilloscope or DSO):**
- [ ] Build on breadboard, apply 5V step (connect/disconnect), observe on scope
- [ ] If no scope: use a slow RC (1MΩ + 100µF → $\tau$ = 100s), watch LED brightness fade with your eyes
- [ ] **Acceptable portfolio evidence (no scope):** record a phone slow-mo video of the LED fading and save to `photos/rc_fade.mp4` — this becomes artifact proof of the time constant
- [ ] **Tolerance target:** measured $\tau$ should be within 10–20% of $RC$ calculation — electrolytic capacitors can be ±20% tolerance, so don't over-interpret small discrepancies

```
- [ ] [ ] [ ] [ ] [ ] RC time constant + exponential decay (learned 2026-03-11)
```

---

### Day 12 (Thursday, March 12) — ⚡ Electronics: AC Basics + Sine Waves
**Time:** 3 hours

- [ ] Sine wave: $v(t) = V_p \sin(2\pi f t + \phi)$ — peak voltage, frequency, phase
- [ ] Frequency $f$ (Hz) vs Period $T = 1/f$ (seconds)
- [ ] **RMS voltage:** $V_{RMS} = V_p / \sqrt{2} \approx 0.707 V_p$ — what multimeters read for AC
- [ ] Why RMS: same heating effect as equivalent DC voltage
- [ ] Angular frequency: $\omega = 2\pi f$ (rad/s) — used in every formula going forward

**Simulate (LTSpice):**
- [ ] Create a 1kHz, 5Vpp sine wave source: `SINE(0 2.5 1000)`
- [ ] Add your RC filter from Day 11. Run AC analysis.
- [ ] See how the RC filter attenuates the sine wave above $f_c$

**Spaced repetition due:**
- [ ] ✅ D7 review of Ohm's Law: calculate current through three circuits from memory
- [ ] ✅ D7 review of KVL/KCL: solve a new loop/node problem without notes

```
- [ ] [ ] [ ] [ ] [ ] AC fundamentals (f, T, RMS, omega) (learned 2026-03-12)
```

---

### Day 13 (Friday, March 13) — 🦀 Rust: Functions, Control Flow, Rustlings Marathon
**Time:** 3 hours

- [ ] Rust Book Ch. 5 preview: Structs (you'll go deep in Month 2)
- [ ] Practice writing small functions that exercise ownership:
  - `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` — first taste of lifetimes (awareness only)
  - `fn word_count(text: &str) -> HashMap<&str, usize>` — combines iterators + borrowing
- [ ] Rustlings marathon: aim to complete ALL of `variables`, `functions`, `if`, `primitive_types`, `vecs`, `move_semantics`, `strings`
- [ ] For every Rustlings exercise you get stuck on: **read the compiler error first**, then think, then try

---

### Day 14 (Saturday, March 14) — 🧮 Math: Trigonometry & Unit Circle + Graph Intro
**Time:** 4 hours

**Trigonometry (first 2 hours):**
- [ ] Unit circle — draw it large on paper with all standard angles (0°, 30°, 45°, 60°, 90°, ..., 360°)
- [ ] Know from memory: sin/cos/tan for 0°, 30°, 45°, 60°, 90°
- [ ] Pythagorean identity: $\sin^2\theta + \cos^2\theta = 1$
- [ ] Angle sum formulas: $\sin(A+B)$, $\cos(A+B)$
- [ ] Dot product: $\vec{a} \cdot \vec{b} = |\vec{a}||\vec{b}|\cos\theta$ — measures alignment
- [ ] Cross product (3D): $\vec{a} \times \vec{b}$ — produces vector perpendicular to both; magnitude = $|\vec{a}||\vec{b}|\sin\theta$
- [ ] Why this matters: dot product → projections → PCA; cross product → torque → robotics

**Graph Fundamentals (next 2 hours):**
- [ ] Represent a graph: adjacency list (space-efficient for sparse) vs adjacency matrix (fast lookup)
- [ ] **BFS** — level-by-level exploration; use queue; finds shortest path in unweighted graphs
- [ ] **DFS** — go deep first; use stack (or recursion); finds connected components, detects cycles
- [ ] **Dijkstra's** — shortest path in weighted graphs; priority queue; greedy
- [ ] Draw a 6-node graph on paper. Trace BFS and DFS by hand showing the visit order.

```
- [ ] [ ] [ ] [ ] [ ] Unit circle + trig identities (learned 2026-03-14)
- [ ] [ ] [ ] [ ] [ ] BFS/DFS (learned 2026-03-14)
```

---

## Week 3: Discrete Math + Ownership Mastery (March 15–21)

### Day 15 (Sunday, March 15) — Review + Plan
**Time:** 1 hour

- [ ] All SR reviews due today
- [ ] ✅ D14 review of De Morgan's: teach it — write a paragraph explaining De Morgan's as if to a friend
- [ ] Scan Week 2 handwritten notes as `math/notes_week2.jpg`
- [ ] Git commit all work. Run `cargo test`. Run `cargo clippy`.
- [ ] Watch 3B1B Linear Algebra Ch. 3–4 (relaxed)

---

### Day 16 (Monday, March 16) — 🧮 Math: Sets, Logic, Proof Techniques
**Time:** 3 hours

- [ ] Sets: union, intersection, complement, power set, Cartesian product
- [ ] Propositional logic: AND (∧), OR (∨), NOT (¬), implies (→), iff (↔)
- [ ] Truth tables for implications — $P \to Q$ is false ONLY when P is true and Q is false
- [ ] Proof techniques: direct proof, proof by contradiction, proof by induction
- [ ] Practice: prove by induction that $\sum_{i=1}^{n} i = \frac{n(n+1)}{2}$
- [ ] Combinatorics basics: permutations $P(n,k) = \frac{n!}{(n-k)!}$, combinations $C(n,k) = \frac{n!}{k!(n-k)!}$

```
- [ ] [ ] [ ] [ ] [ ] Proof by induction (learned 2026-03-16)
```

---

### Day 17 (Tuesday, March 17) — 🦀 Rust: String Manipulation Project (Ownership Drill)
**Time:** 3 hours

- [ ] Build a small text processing tool that forces ownership decisions:
  - Read a string, split into words, count frequency, sort by frequency
  - Must use `HashMap<String, usize>` — practice `.entry().or_insert()`
  - Use iterators: `.split_whitespace()`, `.collect()`, `.iter()`
- [ ] Every function signature is an ownership decision: `String` vs `&str` vs `&String`
- [ ] Goal: get the borrow checker to stop fighting you — if this happens, you're ready for Month 2

---

### Day 18 (Wednesday, March 18) — ⚡ Electronics: Inductors + RL Circuits
**Time:** 3 hours

- [ ] Inductors: store energy in magnetic field ($E = \frac{1}{2}LI^2$), oppose changes in current
- [ ] RL time constant: $\tau = L/R$
- [ ] $V_L = L \frac{dI}{dt}$ — voltage across inductor proportional to rate of current change
- [ ] **Flyback voltage:** when you cut current through an inductor, it generates a voltage spike. This is why motors destroy circuits without flyback diodes. CRITICAL for Phase 7.
- [ ] Simulate in LTSpice: RL circuit with step input. Compare to RC behavior.

```
- [ ] [ ] [ ] [ ] [ ] Inductors + flyback danger (learned 2026-03-18)
```

---

### Day 19 (Thursday, March 19) — 🧮 Math: Finite State Machines
**Time:** 3 hours

- [ ] FSM = (States, Inputs, Outputs, Transition function, Initial state)
- [ ] Draw a state diagram for a vending machine: idle → coin inserted → item selected → dispensing → idle
- [ ] Distinguish Mealy (output depends on state + input) vs Moore (output depends only on state)
- [ ] **Why FSMs are foundational:** they appear in digital logic (Phase 4), Rust `enum` + `match` (Phase 3), `Future` trait (Phase 7), and hardware Verilog (Phase 12). One concept, four domains.
- [ ] Convert your vending machine to a transition table

```
- [ ] [ ] [ ] [ ] [ ] FSMs — Mealy vs Moore (learned 2026-03-19)
```

---

### Day 20 (Friday, March 20) — 🦀 Rust: Ownership Deep Practice + Matrix Struct
**Time:** 3 hours

- [ ] Rustlings: complete ALL remaining sections through `move_semantics`
- [ ] Write a struct `struct Matrix { data: Vec<Vec<f64>>, rows: usize, cols: usize }`
  - Implement `fn new(rows: usize, cols: usize) -> Self`
  - Implement `fn get(&self, r: usize, c: usize) -> f64`
  - Implement `fn set(&mut self, r: usize, c: usize, val: f64)`
  - Write tests for each method
- [ ] This struct is a preview — you'll implement matrix multiplication in Month 2

---

### Day 21 (Saturday, March 21) — 🔗 Convergence: BFS/DFS in Rust + Unit Circle
**Time:** 4 hours

**48-Hour Projects (finish these today):**

1. **Graph BFS/DFS (2 hours):**
   - [ ] Implement `fn bfs(graph: &[Vec<usize>], start: usize) -> Vec<usize>` — returns visit order
   - [ ] Implement `fn dfs(graph: &[Vec<usize>], start: usize) -> Vec<usize>` — returns visit order
   - [ ] Write tests that verify on a known graph
   - [ ] Save to `src/graphs.rs` in your month-01 repo

2. **Unit Circle Visualization (2 hours):**
   - [ ] Create a Rust program that prints labeled coordinates for standard angles
   - [ ] Or: draw the unit circle by hand with all 16 standard angles labeled as (cos θ, sin θ)
   - [ ] Photograph and save to `math/unit_circle.jpg`

---

## Week 4: Consolidation + Integration Checkpoint (March 22–28)

### Day 22 (Sunday, March 22) — Review
**Time:** 1 hour

- [ ] SR reviews. Git commit. `cargo test`. `cargo clippy`.
- [ ] Scan Week 3 handwritten notes as `math/notes_week3.jpg`
- [ ] Reflect: which lane feels hardest? Spend extra time there this week.

---

### Day 23 (Monday, March 23) — 🧮 Math: A\*, Topological Sort, MST
**Time:** 3 hours

- [ ] **A\* algorithm:** Dijkstra + heuristic. $f(n) = g(n) + h(n)$. Admissible heuristic = never overestimates.
- [ ] **Topological sort:** ordering of DAG vertices such that every edge goes from earlier to later. Use modified DFS.
- [ ] **Minimum Spanning Tree:** Kruskal's (sort edges, union-find) or Prim's (grow from node)
- [ ] Review all Week 1-3 math — can you do De Morgan's, two's complement, complex arithmetic, and BFS/DFS without notes?

---

### Day 24 (Tuesday, March 24) — 🦀 Rust: Polish Converter + Add Tests
**Time:** 3 hours

- [ ] Revisit your binary/hex converter from Day 7
- [ ] Add edge cases: negative numbers (two's complement display), large numbers, invalid input
- [ ] Add at least 5 more tests covering edge cases
- [ ] Run `cargo clippy` — zero warnings
- [ ] Run `cargo fmt`
- [ ] Write a `README.md` explaining what the tool does and how to run it

---

### Day 25 (Wednesday, March 25) — ⚡ Electronics: Multi-Resistor Circuits
**Time:** 3 hours

- [ ] Build a circuit with 4+ resistors (mix of series and parallel)
- [ ] Calculate expected voltages at 3 nodes using KVL/KCL
- [ ] Simulate in LTSpice — does theory match?
- [ ] Build on breadboard — does reality match?
- [ ] Document any discrepancy (component tolerance, measurement error)

---

### Day 26 (Thursday, March 26) — ⚡ Electronics: RC Filter + Frequency Response
**Time:** 3 hours

- [ ] Build an RC low-pass filter: R = 10kΩ, C = 100nF → $f_c = \frac{1}{2\pi \times 10000 \times 0.0000001} \approx 159$ Hz
- [ ] Apply different frequency sine waves (100Hz, 500Hz, 1kHz, 5kHz) using LTSpice AC analysis
- [ ] Plot gain vs frequency — this is your first Bode plot! (by hand or in LTSpice)
- [ ] Observe: below $f_c$ the signal passes; above $f_c$ it's attenuated

---

### Day 27 (Friday, March 27) — 🦀 Rust: Final Rustlings Push + Ownership FAQ
**Time:** 3 hours

- [ ] Complete any remaining Rustlings exercises
- [ ] Review every ownership error you encountered this month — write a "FAQ" in your repo:
  - "Why does `let s2 = s1; println!("{}", s1);` fail?"
  - "When do I use `&str` vs `String`?"
  - "What does the borrow checker actually prevent?"
- [ ] This FAQ is your D14 "teach it" exercise for ownership

---

### Day 28 (Saturday, March 28) — 🔗 Integration Checkpoint Assembly
**Time:** 4 hours

Assemble your Month 1 Integration Checkpoint (see below). Fill every gap.

---

### Day 29 (Sunday, March 29) — Final Review + Month 2 Preview
**Time:** 1–2 hours

- [ ] All SR reviews
- [ ] Read Month 2 from `unified_roadmap.md` — linear algebra, RC circuits, structs + traits
- [ ] Make sure your Git repo is clean, all tests pass, all files committed
- [ ] Commit: `month-01: integration checkpoint complete ✅`
- [ ] Celebrate: you've bootstrapped three toolchains in one month 🎉

> [!NOTE]
> March 30–31 are buffer days. Use them to catch up if anything slipped, or do light reading (3B1B, skim Strang's LA textbook). Don't start Month 2 content early — use the breathing room.

---

## ✅ Month 1 Integration Checkpoint

> [!IMPORTANT]
> **You do NOT advance to Month 2 until every box below is checked.**

```
📁 month-01-bootstrap/
├── rust/
│   ├── src/
│   │   ├── main.rs         — binary/hex/decimal converter
│   │   └── graphs.rs       — BFS + DFS implementations
│   ├── tests/              — at least 8 passing tests total
│   ├── Cargo.toml
│   └── README.md           — describes what the tool does
├── electronics/
│   ├── led_circuit.asc     — LTSpice simulation file
│   ├── led_breadboard.jpg  — photo of working LED circuit
│   ├── rc_filter.asc       — LTSpice RC filter simulation
│   └── measurements.md     — measured vs calculated values
├── math/
│   ├── unit_circle.jpg     — handwritten unit circle with all angles
│   ├── notes_week1.jpg     — Boolean algebra + number systems notes
│   ├── notes_week2.jpg     — Complex numbers + trig notes
│   └── notes_week3.jpg     — Discrete math + FSM notes
├── review_queue.md         — SR tracking (at least 10 concepts)
└── README.md               — one paragraph connecting all three lanes
```

**Checklist:**
- [ ] `cargo test` passes with 0 failures
- [ ] `cargo clippy` passes with 0 warnings
- [ ] LED circuit: measured current matches calculated within 10%
- [ ] Voltage divider: measured $V_{out}$ matches calculated within 5%
- [ ] RC filter: simulated time constant matches $\tau = RC$ calculation within 10–20% (capacitor tolerance)
- [ ] Unit circle: all 16 standard angles labeled correctly from memory
- [ ] BFS/DFS: correct visit order on test graph
- [ ] Two's complement: can convert -42 to 8-bit binary by hand
- [ ] Complex numbers: can multiply two complex numbers in polar form
- [ ] De Morgan's: can simplify a Boolean expression on demand
- [ ] Review queue has at least 10 concepts, each with D1+ checks completed

> When this checkpoint is complete:
> 1. Commit with message: `month-01: integration checkpoint complete ✅`
> 2. Tag the commit: `git tag -a month-01-complete -m "Month 1 bootstrap finished"` (or create a GitHub release) — this gives you a clean, immutable portfolio snapshot you can link to.
> 3. Move to Month 2.
