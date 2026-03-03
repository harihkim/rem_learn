# The Definitive Electronics Roadmap
## Robotics · Embedded Systems · ML/AI Hardware · HPC

---

## Phase 0: Prerequisites (Week 1)

Before touching a component, get these in place.

- **Math**: Algebra, basic trigonometry, and an intro to complex numbers (for AC circuits later)
- **Tools to acquire**: Breadboard, resistor/capacitor kit, LEDs, jumper wires, a decent multimeter, and a ~₹1500 logic analyzer (before Phase 2)
- **Simulator**: Install LTSpice (free, industry standard) — simulate every circuit before building it physically
- **Mindset**: Every component you learn in Phase 1 reappears inside your ESP32, inside an FPGA, and inside a supercomputer node. Nothing is "just basics."

### Safety & "Don't Kill Parts"

> [!CAUTION]
> Learn these habits *before* you power anything on. A reversed LiPo polarity can cause a fire. A static discharge you can't feel can silently kill a MOSFET. These are not edge cases — they are the default failure modes for beginners.

- **Current-limited bench supply** — set a current limit *before* powering your circuit; if you don't have a bench supply, a USB charger + inline fuse (500mA) prevents catastrophic shorts on breadboard prototypes
- **Fuse habits** — always have a fuse or polyfuse in your power path; learn to calculate the right fuse rating for your circuit's expected peak current
- **LiPo handling** — never charge unattended, never discharge below 3.0V/cell, never puncture or short; use a LiPo-safe bag for storage; understand C-rating (a 1000mAh 20C cell can deliver 20A — enough to weld a wire)
- **ESD basics** — touch a grounded metal surface before handling ICs; use an anti-static mat and wrist strap when working with MOSFETs, ICs, and PCBs; never touch IC pins directly
- **Safe probing** — always connect oscilloscope/multimeter ground *before* signal probe; if using a mains-powered scope with a non-isolated circuit, understand ground loop risks (scope ground = mains earth); a differential probe or isolation transformer prevents this
- **Avoid mains voltage** — as a beginner, stick to low-voltage battery or isolated USB supplies exclusively; never probe live mains circuits without proper isolation, training, and rated equipment

---

## Phase 1: Electrical Foundations (Months 1–2)

**Goal:** Understand what electricity physically is and how to control it.

**Exit criterion:** You can calculate current through any branch of a multi-loop circuit using KVL/KCL, predict and *measure* the time constant of an RC circuit on a scope (or in LTSpice), and explain why RMS voltage matters for power calculations in AC circuits.

- **Voltage, Current, Resistance** — water pressure analogy: voltage = pressure, current = flow rate, resistance = pipe width
- **Ohm's Law** $V = IR$ and **Power** $P = VI$ — you will use these forever
- **Kirchhoff's Laws (KVL & KCL)** — energy and charge conservation in circuits
- **Series vs Parallel** resistor/capacitor networks
- **RC and RL circuits** — time constants; directly relevant to signal filtering and decoupling in PCBs
- **AC fundamentals** — frequency, RMS, sine waves; do not skip this, it is needed for power electronics and signal integrity later

### 🛠️ Projects (simulate first in LTSpice, then build)

1. LED + resistor circuit (learn current limiting)
2. Voltage divider (you will use this for every analog sensor)
3. RC low-pass filter — observe it on a simulated oscilloscope in LTSpice

> 📚 *Practical Electronics for Inventors* (Scherz & Monk) — use as a chapter-pick reference, not a cover-to-cover read

---

## Phase 2: Components & Devices (Months 2–3)

**Goal:** Understand the physical building blocks of all electronics.

**Exit criterion:** You can switch a 12V load safely from a 3.3V GPIO using a MOSFET (with correct gate drive and flyback diode), explain why an LDO wastes power as heat while a buck converter doesn't, and read component markings (resistor color codes, capacitor codes) without looking them up.

- **Passive**: Resistors, Capacitors, Inductors — behavior, markings, real-world tolerances
- **Diodes** — rectification, flyback protection (critical: always use flyback diodes across motor coils)
- **BJT Transistor** — as a switch and as an amplifier
- **MOSFET** — the most important component in this entire roadmap; it is the switch inside every CPU, GPU, and FPGA; learn it deeply
- **Op-Amps** — inverting/non-inverting amplifier, comparator, voltage follower; used in every sensor interface circuit
- **Voltage Regulators** — linear (LDO) and switching (buck); powering MCUs cleanly is non-trivial
- **555 Timer** — optional but builds strong intuition for timing circuits

### 🛠️ Projects

1. Dark sensor (LDR + BJT transistor)
2. MOSFET-switched load (control a 12V device from a 3.3V MCU pin — directly relevant to your ESP32 work)
3. Op-amp comparator circuit

---

## Phase 2.5: Analog Signal Chain & Sensor Interfaces (Month 3)

**Goal:** Get clean, reliable analog data from the physical world into your MCU — garbage sensor data going into an ML pipeline means garbage predictions, and no amount of model tuning fixes it.

**Exit criterion:** You can design a sensor front-end (e.g., thermistor voltage divider → anti-alias RC filter → ADC) and calculate the signal-to-noise ratio at the ADC input, explain why aliasing occurs when $f_s < 2f_{\max}$, and identify when an op-amp's output is railing due to common-mode or supply limitations.

- **ADC sampling fundamentals** — resolution (10-bit = 1024 steps), reference voltage, quantization noise floor; Nyquist condition $f_s \geq 2f_{\max}$ where $f_{\max}$ is the highest frequency content *actually present* in the signal (including noise, not just the dominant frequency) — if anything above half your sample rate reaches the ADC, you get aliased readings that *look* valid but are wrong; this is why the anti-alias filter comes *before* the ADC
- **Anti-alias filters** — a simple RC low-pass filter before the ADC pin; calculate the cutoff frequency $f_c = \frac{1}{2\pi RC}$ to reject frequencies above Nyquist; this is your Phase 1 RC filter applied to a real problem
- **Op-amp stability** — output swing limits (rail-to-rail vs non-R2R), input common-mode range, gain-bandwidth product; an op-amp that works perfectly in LTSpice can oscillate on a breadboard if you ignore these
- **Sensor front-ends** — voltage dividers for resistive sensors (thermistors, LDRs, FSRs), Wheatstone bridges for strain gauges and load cells, transimpedance amplifiers for photodiodes
- **Noise budgeting** — thermal noise, quantization noise, supply noise; the difference between a sensor that reads ±2°C and one that reads ±0.1°C is mostly circuit design, not the sensor itself
- **Signal conditioning chain** — sensor → amplification (op-amp) → filtering (anti-alias) → ADC; understand the gain and noise contribution of each stage

### 🛠️ Projects

1. Thermistor temperature logger — voltage divider → RC anti-alias filter → ESP32 ADC; compare readings with and without the filter
2. Op-amp instrumentation amplifier for a load cell — amplify a millivolt bridge signal to the ADC's full-scale range

---

## Phase 3: Test Equipment & Lab Discipline (Month 3–4, ongoing)

**Goal:** You cannot fix what you cannot measure. Learn this before writing a single line of firmware.

**Exit criterion:** You can measure voltage, current, and resistance with a multimeter without blowing a fuse, trigger an oscilloscope on a PWM waveform and read its duty cycle and frequency, decode an I2C transaction with a logic analyzer and identify the address/data bytes, and produce a solder joint that passes a tug test and visual inspection.

- **Multimeter** — voltage, current (series), resistance, continuity, diode test
- **Oscilloscope** — waveform visualization, trigger setup, measuring PWM duty cycle; access one early (college lab, makerspace, or budget DSO like Rigol DS1054Z)
- **Logic Analyzer** — decode UART, I2C, SPI packets; a ₹1500 unit handles this perfectly; non-negotiable before Phase 4
- **Breadboarding → Soldering** — learn to solder properly; cold joints are the #1 hardware bug source

---

## Phase 4: Digital Electronics (Months 4–5)

**Goal:** Bridge analog hardware to programmable logic.

**Exit criterion:** You can design a 4-bit binary counter using flip-flops, simplify a 4-variable Boolean expression using a Karnaugh map, and draw the state diagram for a vending machine FSM with correct transitions and outputs.

- **Number systems** — binary, hexadecimal, two's complement (you manipulate these directly in registers)
- **Logic gates** — AND, OR, NOT, NAND, XOR; understand how NAND alone can build everything (NAND universality)
- **Combinational circuits** — multiplexers, decoders, adders, comparators
- **Sequential circuits** — flip-flops (D, JK), registers, counters
- **Finite State Machines (FSMs)** — the mental model behind all firmware and hardware design; master this concept
- **Boolean algebra and simplification** (Karnaugh maps)

> 📚 *Nand to Tetris* (free course, [nand2tetris.org](https://nand2tetris.org)) — covers Phase 4 and Phase 9 interactively; do this before buying Morris Mano or Patterson & Hennessy

---

## Phase 5: Microcontrollers & Bare-Metal C (Months 6–9)

**Goal:** Control hardware with software at the register level — no magic libraries.

**Exit criterion:** You can configure a GPIO pin, timer, and UART peripheral by writing directly to registers (no HAL), explain the difference between `.bss`, `.data`, and `.text` sections in your ELF binary, and step through a HardFault in GDB to find the faulting instruction.

Start with your **ESP32** since you already own it and have debugging experience with it.

- **GPIO, PWM, ADC, DAC** — read the datasheet, configure via registers directly
- **Interrupts & Timers** — non-blocking code; essential for real-time robot behavior
- **Memory model** — stack vs heap, `.bss`/`.data`/`.text` sections, linker scripts
- **Bitwise operations** — `|=`, `&=`, `~`, `<<` for register manipulation; the core skill of embedded C
- **DMA** — move data without CPU involvement; critical for HPC-adjacent high-throughput systems
- **Bootloader basics** — what happens between power-on and `main()`
- **Debugging** — GDB + OpenOCD + JTAG/SWD; you've already used OpenOCD, now go deeper

Then move to **STM32 (ARM Cortex-M)** — the industry standard for serious embedded work; use STM32CubeIDE with HAL disabled in favor of LL (low-layer) or direct register access.

### 🛠️ Projects

1. Traffic light FSM in bare-metal C (no `delay()`)
2. UART terminal without `printf` library
3. Read an I2C IMU sensor manually (write your own I2C driver)

> 📚 *Making Embedded Systems* (Elecia White), ESP-IDF docs, STM32 Reference Manual (the actual datasheet)

---

## Phase 6: Communication Protocols (Month 9, ongoing)

**Goal:** Make chips talk to each other reliably — everything in robotics is multi-chip.

**Exit criterion:** You can capture and decode I2C, SPI, and UART transactions with a logic analyzer, identify a NAK vs ACK on I2C, and explain why SPI needs a chip-select line per device while I2C uses addressing.

| Protocol | Speed | Use Case |
|---|---|---|
| **UART** | Low | Debug console, GPS, Bluetooth modules |
| **I2C** | Medium | IMUs, EEPROMs, OLED displays (multi-device bus) |
| **SPI** | High | Flash memory, high-speed sensors, displays |
| **CAN** | Medium | Multi-node robot control, automotive (reliable, differential) |
| **USB** | High | Host/device communication |
| **Ethernet / PCIe** | Very High | HPC interconnects, FPGA → CPU communication |

> Always verify protocol signals with your logic analyzer. Never trust that it works — measure it.

---

## Phase 7: Power Electronics & Actuators (Months 10–11)

**Goal:** Make things move without burning anything.

**Exit criterion:** You can run a DC motor from a MOSFET H-bridge without resetting your MCU, calculate the flyback voltage spike from $V = L \frac{di}{dt}$ and explain why the diode clamps it, and compute total power budget for a multi-motor robot with 30% headroom.

> [!TIP]
> **Couple Phase 7 and Phase 8 tightly.** Every control-theory concept in Phase 8 should be proven on hardware from Phase 7. Build a motor + encoder setup in Phase 7, then close the loop with PID in Phase 8. Interleave, don't serialize.

- **H-Bridge circuits** — bidirectional DC motor control; understand the shoot-through failure mode
- **Motor drivers** — L298N (beginner), DRV8833/DRV8825 (real products); never drive a motor directly from an MCU pin
- **Flyback diodes** — always protect your MCU from inductive spikes
- **DC, Servo, Stepper motors** — characteristics, control signals (PWM vs step/dir), torque vs speed tradeoffs
- **Buck/Boost converters** — switching regulators for battery-powered robots; understand ripple and why it matters
- **Battery & power budgeting** — LiPo, 18650 cells; calculate peak current draw for all actuators simultaneously; add 30% headroom

### 🛠️ Projects

1. H-bridge motor driver from discrete MOSFETs (understand it before using L298N)
2. Line-following robot (DC motors + IR sensors + FSM in firmware)

---

## Phase 7.5: Basic Mechanical Integration

CAD is a separate skill tree — don't let it block robotics, but add it here deliberately.

- Learn **OnShape** (browser-based, free for students, no install needed) for designing motor mounts and PCB enclosures
- For early projects: use off-the-shelf aluminum extrusion (2020 profile), laser-cut acrylic, or 3D printing services before designing custom parts
- **Cable management and strain relief** — the #1 field failure mode in hobby robots; route wires deliberately and secure them
- Graduate to custom CAD when your project's mechanical needs outgrow prefab solutions (typically at robotic arm / self-balancing robot stage)

---

## Phase 8: Control Theory & Robotics Systems (Months 11–14)

**Goal:** Make systems that move precisely and stably.

**Exit criterion:** You can tune a PID controller on a real motor (not just simulation), explain why derivative kick happens and how to fix it, read an IMU via I2C and fuse accelerometer + gyroscope data with a complementary filter, and demonstrate closed-loop position control via encoder feedback.

- **PID Control** — the algorithm that makes drones hover, robot arms move smoothly, and self-balancing robots not fall over; implement it yourself in firmware
- **IMUs** — accelerometers + gyroscopes; sensor fusion (complementary filter, Kalman filter basics)
- **Encoders** — quadrature encoder reading via interrupts for closed-loop motor control
- **Kinematics** — forward/inverse kinematics for robot arms; this is where linear algebra becomes necessary
- **ROS 2** — standard middleware for multi-sensor, multi-actuator robots; run on Raspberry Pi / Jetson Nano

### 🛠️ Projects

1. Self-balancing robot (IMU + PID + DC motors) — the canonical intermediate robotics project
2. Robotic arm with position control via inverse kinematics

> 📚 *Probabilistic Robotics* (Thrun) — for when you push into autonomous navigation

---

## Phase 9: Computer Architecture (Months 14–16)

**Goal:** Understand what is actually happening inside your MCU and CPU — the bridge to HPC.

**Exit criterion:** You can trace an instruction through a 5-stage pipeline, explain a data hazard and how forwarding resolves it, and estimate the performance impact of an L1 cache miss vs an L2 cache miss using real latency numbers.

- **CPU internals** — ALU, registers, program counter, instruction cycle
- **Pipelining** — fetch → decode → execute → writeback; hazards and stalls
- **Memory hierarchy** — registers → L1/L2/L3 cache → DRAM → storage; latency numbers every engineer should know
- **ISAs** — ARM (your MCUs), RISC-V (open, growing fast), x86 (HPC clusters)
- **Harvard vs Von Neumann** — why your ESP32's flash and RAM are separate
- **Virtual memory & MMU** — needed for embedded Linux and OS-level work

### 🛠️ Project

- Build a simple CPU in Logisim or on paper — ALU + register file + basic instruction fetch

> 📚 *Nand to Tetris* Part II first, then *Computer Organization and Design: ARM Edition* (Patterson & Hennessy) as a deep reference

---

## Phase 10: RTOS (Months 16–17)

**Goal:** Write firmware that handles multiple tasks concurrently without race conditions.

**Exit criterion:** You can create a FreeRTOS application with multiple tasks communicating via queues, reproduce and fix a priority inversion bug, and explain when bare-metal ISR-driven design beats RTOS for a given latency requirement.

- **FreeRTOS** — tasks, scheduler, semaphores, mutexes, queues, event groups
- **Interrupt latency & determinism** — why real-time guarantees matter in robotics (a motor control loop that misses its 1ms deadline causes instability)
- **Priority inversion** — a classic RTOS bug; understand it and how mutexes prevent it
- **When bare-metal beats RTOS** — for ultra-low-latency ISR-driven loops, RTOS overhead is sometimes the wrong choice

> 📚 FreeRTOS documentation + *Mastering the FreeRTOS Real Time Kernel* (free PDF from FreeRTOS.org)

---

## Phase 10.5: Embedded Linux (Months 17–19)

**Goal:** Bridge the gap between RTOS firmware and Linux-based robotics platforms. You cannot meaningfully use ROS 2 on a Jetson Nano without understanding this layer.

**Exit criterion:** You can build a minimal Linux image with Buildroot, write a character device driver that exposes a sensor to userspace, and cross-compile + deploy a binary to an ARM target from your x86 host.

- **Cross-compilation toolchains** — building ARM binaries on an x86 host; `arm-none-linux-gnueabihf-gcc` and sysroots
- **Device trees** — how Linux discovers and binds hardware; `.dts` files, overlays, `compatible` strings
- **Linux kernel drivers** — character device drivers (`open`, `read`, `write`, `ioctl`); exposing custom hardware (your SPI sensor, your FPGA peripheral) to userspace
- **Buildroot / Yocto** — building minimal custom Linux images; Buildroot for learning (simpler), Yocto for production (industry standard)
- **Userspace hardware access** — `/dev/`, `sysfs`, `mmap`, `ioctl`; when to use a driver vs userspace I/O
- **Platform**: Raspberry Pi for learning (documentation is excellent), Jetson Nano/Orin for robotics + ML inference

### 🛠️ Projects

1. Build a minimal Buildroot image for Raspberry Pi with your own "Hello World" kernel module
2. Write a character device driver that exposes an I2C sensor to userspace
3. Cross-compile and deploy a ROS 2 node that reads your custom driver

> 📚 *Linux Device Drivers* (Corbet, Rubini & Kroah-Hartman) — "LDD3", available free online; *Mastering Embedded Linux Programming* (Simmonds)

---

## Phase 11: PCB Design (Months 12–19, parallel)

Learn this in parallel with Phases 8–10.5 using **KiCad** (free, open-source, industry-respected).

- **Schematic capture → PCB layout → Gerber export → fabrication** (JLCPCB ships to India, ~₹500–800 for 5 boards)
- **Signal integrity basics** — trace impedance, decoupling capacitor placement, ground planes; start applying this from your first PCB
- **Power integrity** — separate analog and digital ground planes, bulk + bypass capacitors

### EMC/EMI Fundamentals

> [!IMPORTANT]
> Motors are electrically noisy. A brushed DC motor generates massive voltage spikes that can reset your MCU mid-operation if your PCB lacks proper protection. Learn this before building any motor-driven robot PCB.

- **EMI sources in motor-driven robots** — brush arcing, PWM switching transients, inductive kickback; understand *why* your sensor readings become garbage when a motor starts
- **Grounding strategy** — star grounding, ground plane partitioning (keep motor return currents away from analog sensor traces), via stitching
- **Ferrite beads** — placed on power supply lines to motors; rated by impedance at frequency, not resistance
- **Common-mode chokes** — on signal lines entering/leaving your PCB (UART, I2C to external boards)
- **Decoupling strategy** — 100nF ceramic at every IC power pin, 10µF bulk at board power entry; place caps as close to pins as physically possible
- **Shielding** — when to use a shielded enclosure, shielded cables, or copper pour stitched with vias

At GHz speeds: differential pairs, controlled impedance, return path continuity — this is where Phase 12 begins.

---

## Phase 12: FPGAs & Digital Design (Months 20–23)

**Goal:** Design custom hardware. This is the HPC frontier. Do not start here until Phase 5 feels natural.

**Exit criterion:** You can implement a UART transceiver in Verilog that passes simulation and works on hardware, explain clock domain crossing and why a two-flop synchronizer prevents metastability, and synthesize a simple pipelined datapath that meets timing constraints.

- **Verilog / SystemVerilog** — hardware description, not programming; everything runs in parallel
- **Clocking** — clock domains, synchronizers, PLLs; the #1 source of FPGA bugs
- **FSMs in hardware** — Mealy vs Moore machines
- **Pipelining in hardware** — the same concept as CPUs, now you implement it
- **AXI bus protocol** — how FPGA IP blocks communicate; standard in Xilinx/AMD and Intel/Altera ecosystems
- **Board to buy**: Digilent Basys 3 (Artix-7, ~₹9,000–12,000) or Terasic DE10-Nano (Cyclone V, has hard ARM cores)

### 🛠️ Projects (in order)

1. LED blink with clock divider (learn timing constraints)
2. VGA signal generator (pure hardware, no CPU)
3. UART receiver/transmitter in Verilog
4. **Custom CPU** — implement a minimal RISC processor that executes assembly; this is the capstone of everything from Phase 4 to Phase 12

> 📚 *Nand to Tetris* (already done by now), then *FPGA Prototyping by Verilog Examples* (Pong Chu)

---

## Phase 13: HPC & AI Hardware Integration (Month 24+)

**Goal:** Combine custom hardware with software for performance that software alone cannot achieve. Bridge your ML/DL background to silicon.

**Exit criterion:** You can deploy a quantized neural network on an MCU via TFLite Micro and measure its latency, write a CUDA kernel that achieves >50% of theoretical peak throughput for matrix multiplication, and implement a hardware accelerator block on FPGA that communicates with an ARM core via AXI.

### Core HPC

- **SoCs (Zynq/MPSoC)** — ARM processor + FPGA fabric on one chip; standard in high-end robotics and edge HPC
- **Hardware acceleration** — offload matrix multiplication, FFT, image convolution to FPGA; connect to your ML background
- **PCIe & high-speed interfaces** — how GPUs and FPGAs attach to a CPU in HPC clusters; understand the bandwidth math
- **SIMD & vectorization** — CPU-level parallelism (NEON on ARM, AVX on x86); cache-friendly code patterns
- **Memory bandwidth optimization** — the real bottleneck in HPC; roofline model analysis
- **HLS (High-Level Synthesis)** — write C/C++ that compiles to FPGA hardware (Vitis HLS, Intel HLS Compiler)

### TinyML & Edge AI *(bridges your ML background to embedded hardware)*

- **TensorFlow Lite Micro** — deploy quantized neural networks on STM32/ESP32; understand the runtime's memory arena, operator kernels, and interpreter loop
- **Quantization for hardware** — INT8/INT4 inference; affine quantization $r = S \cdot (q - Z)$; per-channel vs per-tensor scaling; QAT vs PTQ tradeoffs
- **On-device inference pipeline** — sensor → DMA → preprocessing → inference → actuator; latency budgeting for real-time ML (e.g., keyword spotting in <100ms)
- **Model optimization** — pruning, knowledge distillation, operator fusion; fitting a useful model in 256KB of SRAM

### GPU Architecture & CUDA *(bridges ML to HPC hardware understanding)*

- **CUDA programming model** — threads, warps (32 threads), blocks, grids; the mental model maps directly to how your PyTorch kernels execute
- **Memory hierarchy** — global memory (slow, large) → shared memory (fast, small, per-block) → registers (fastest); coalesced access patterns
- **Occupancy** — active warps / max warps per SM; balancing register usage, shared memory, and thread count
- **Warp divergence** — why `if/else` in GPU code kills performance; branch-free programming
- **Systolic arrays** — the architecture inside Google TPUs and NVIDIA Tensor Cores; understanding how matrix multiply maps to a grid of multiply-accumulate units
- **Neural network accelerator concepts** — dataflow architectures (weight-stationary, output-stationary, row-stationary); why different architectures suit different layer types

> 📚 *Programming Massively Parallel Processors* (Kirk & Hwu) for CUDA; *TinyML* (Warden & Situnayake) for edge deployment

### 🛠️ Capstone Project

**FPGA-accelerated vision pipeline** — camera input → FPGA edge detection → coordinates sent to robot arm via AXI/UART → ARM CPU runs ROS 2 for high-level planning

---

## Master Resource Table

| Phase | Best Resource |
|---|---|
| 1–2, 7 | *Practical Electronics for Inventors* (Scherz & Monk) — reference, not cover-to-cover |
| 4, 9 | *Nand to Tetris* (free, [nand2tetris.org](https://nand2tetris.org)) — do this before any textbook |
| 5–6 | *Making Embedded Systems* (Elecia White) + datasheet of your MCU |
| 8 | *Probabilistic Robotics* (Thrun) for autonomous systems |
| 9 | *Computer Organization and Design: ARM Edition* (Patterson & Hennessy) |
| 10 | *Mastering FreeRTOS* (free PDF) |
| 10.5 | *Linux Device Drivers* (Corbet et al., free online) + *Mastering Embedded Linux Programming* (Simmonds) |
| 11 | KiCad official docs + Phil's Lab YouTube (PCB design walkthroughs) |
| 12 | *FPGA Prototyping by Verilog Examples* (Pong Chu) |
| 13 | *Computer Architecture: A Quantitative Approach* (Hennessy & Patterson); *Programming Massively Parallel Processors* (Kirk & Hwu); *TinyML* (Warden & Situnayake) |

---

## The One Rule

> **Never move to the next phase until you can debug the current one.** Debugging skill — with a multimeter, logic analyzer, oscilloscope, and GDB — is what separates someone who finishes this roadmap from someone who abandons it at Phase 6.

---

## Timeline Reality Check

> [!NOTE]
> The month markers are **relative proportions**, not deadlines. For someone starting from very basics with 15–20 hours/week of consistent effort, the full roadmap realistically takes **24–30 months**. Phases 5–6 alone (bare-metal C + protocols) typically take 4–5 months to truly internalize — not because the concepts are hard, but because debugging embedded systems requires accumulated *pattern recognition* that only comes from repeatedly hitting walls and solving them.

## Structural Note: Modular, Not Linear

This roadmap reads linearly but should be executed modularly:

- **Phase 11 (PCB/EMI) starts early** — as soon as you put actuators near sensors (Phase 7), motor noise and grounding will bite you. Begin PCB fundamentals and EMI awareness alongside Phase 7, not after Phase 10.
- **Phase 7 and 8 are tightly coupled** — every control-theory concept in Phase 8 should be proven on motor/sensor hardware from Phase 7. Build a motor + encoder setup in Phase 7, then close the loop with PID in Phase 8. Interleave these phases.
- **Phase 4 can overlap with early Phase 5** — digital logic concepts become concrete when you see registers and bit manipulation in real MCU code.
