# The Definitive Math Roadmap
## For Robotics, ML/DL/AI, Embedded Systems & High-Performance Computing

---

## Phase 0: Absolute Prerequisites

**Exit criterion:** You're ready to leave Phase 0 when you can — convert fluently between hex/binary/signed integers, apply De Morgan's laws to simplify a multi-variable expression, draw the unit circle from memory, compute a 2D cross product, and perform basic complex arithmetic ($e^{i\theta} = \cos\theta + i\sin\theta$).

- **Boolean Algebra & Bitwise Math** — AND/OR/XOR/NOT, De Morgan's laws, two's complement (`~x + 1`), bit masking, shift-as-multiply/divide; set bit n: `reg |= (1 << n)`, clear: `reg &= ~(1 << n)`
- **Number Systems** — binary, hexadecimal, signed/unsigned integers, overflow/underflow, IEEE 754 intuition (sign/exponent/mantissa)
- **Complex Numbers** — $z = a + bi$, polar form $re^{i\theta}$, Euler's formula $e^{i\theta} = \cos\theta + i\sin\theta$, complex conjugate, modulus; prerequisite for Fourier, Laplace, Z-transform, and quaternion intuition
- **Discrete Mathematics** — sets, logic, proof techniques, Finite State Machines (FSMs), combinatorics
- **Trigonometry & Coordinate Geometry** — sine, cosine, tan, unit circle, dot/cross products in 2D/3D
- **Graph Fundamentals** — graph representations (adjacency list/matrix), BFS, DFS, Dijkstra, A\*, minimum spanning trees, topological sort

---

## Phase 1: The Universal Foundation

**Exit criterion:** You're ready to leave Phase 1 when you can — implement PCA from scratch using SVD, solve a least-squares problem via QR and explain why normal equations can be numerically unstable, write a backpropagation pass using the chain rule on paper, derive the Gaussian MLE from first principles, and sketch the Fourier transform of a rectangular pulse.

Learn in this order — each depends on the previous.

### 1. Linear Algebra *(everything else depends on this)*

- Vectors, matrices, dot/cross products, linear transformations
- Coordinate transforms as a math habit — frames, basis changes, Jacobians as "change of variables," small-angle approximations; reduces friction when entering SE(3), EKF linearization, and kinematics
- Rank, determinant, null space, column space
- Eigenvalues and eigenvectors — core of PCA, stability analysis, graph Laplacians
- Matrix decompositions: **LU**, **QR**, **Cholesky**, **SVD** — $A = U\Sigma V^T$ underpins PCA, pseudo-inverses, singularity detection, data compression
- **Linear systems and least squares**: solving $Ax = b$ via LU; least squares via QR and SVD; normal equations $A^TAx = A^Tb$ can be numerically unstable because $\kappa(A^TA) = \kappa(A)^2$ — prefer QR/SVD for ill-conditioned problems
- **Condition number** $\kappa(A) = \sigma_{\max}/\sigma_{\min}$ — introduce here; ill-conditioned systems appear everywhere before you reach Track D
- Sparse matrix representations (CSR, CSC)

### 2. Multivariable Calculus *(needs vectors from LA)*

- Limits, derivatives, chain rule, product rule
- Partial derivatives, gradients $\nabla f$, directional derivatives
- **Jacobian matrix** $J$ — maps input changes to output changes; backbone of backprop and robot kinematics
- **Hessian matrix** $H$ — second-order curvature; Newton's method and loss landscape analysis
- Multiple integrals, change of variables, line integrals

### 3. Probability & Statistics *(uses LA for covariance, calculus for continuous distributions)*

- Probability distributions: Gaussian, Bernoulli, Binomial, Poisson, Categorical
- Bayes' theorem, conditional probability, joint/marginal distributions
- Expected value, variance, covariance matrices, correlation
- MLE and MAP estimation
- Hypothesis testing, confidence intervals, p-values

### 4. Fourier Analysis *(foundational across all four domains)*

- Continuous Fourier Transform: $\hat{f}(\xi) = \int_{-\infty}^{\infty} f(x)\, e^{-2\pi i \xi x}\, dx$
- Discrete Fourier Transform (DFT) — intuition and matrix form
- Convolution theorem: convolution in time ↔ multiplication in frequency
- Why it belongs in Phase 1 — cross-domain reach:
  - **ML/DL**: Positional encodings in Transformers, spectral graph convolutions, frequency-domain augmentation
  - **Robotics**: Vibration analysis, frequency-domain control design
  - **HPC**: Spectral PDE methods, FFT-based convolution at $O(N \log N)$
  - **Embedded**: ADC signal analysis, filter intuition before implementation
- *Implementation details* (Cooley-Tukey butterfly, FIR/IIR design) remain in Track C to avoid Phase 1 bloat

---

## Phase 2: The Bridge

**Exit criterion:** You're ready for Phase 3 when you can — solve a second-order ODE using Laplace transforms, implement RK4 to simulate a spring-mass-damper system, explain why aliasing occurs when $f_s < 2f_{\max}$, compute the transfer function of a simple RC filter, derive a timer prescaler value for a target interrupt frequency from a given clock source, and frame least squares as an optimization problem.

### Differential Equations

- First/second-order linear ODEs — math of anything that evolves over time
- **Laplace Transform** — converts ODEs to algebra; transfer functions, poles/zeros, Bode plots

### Discrete-Time Fundamentals *(the continuous → discrete bridge)*

- Sampling, aliasing, and the **Nyquist–Shannon condition** $f_s \geq 2f_{\max}$ — the conceptual bridge from continuous Fourier/Laplace to discrete-time DSP and control
- Difference equations — discrete counterpart of ODEs; the basic language of digital filters and discrete controllers
- Discretization mindset — understanding *what changes* when you move from $s$-domain to $z$-domain; prepares you for Tustin (bilinear), zero-order hold, and digital control design
- **Z-Transform** — discrete-time counterpart to Laplace; models digital filters and sampled-data systems on MCUs

### Numerical ODE Solvers

- Euler, Runge-Kutta (RK4) — how you simulate dynamics on real hardware
- Stability regions — why explicit Euler blows up on stiff systems

### Optimization Vocabulary *(micro-bridge — not full optimization theory)*

- Objective/loss function, constraints, feasibility
- Gradient descent as "follow $-\nabla f$" — connects Phase 1 calculus to all tracks
- Step size / learning rate — the single parameter that governs convergence vs divergence
- Conditioning as optimization difficulty — ties $\kappa(A)$ from Phase 1 to convergence speed
- Least squares as minimization: $\min_x \|Ax - b\|^2$ — unifies LA, calculus, and optimization vocabulary
- Full treatment (convexity, KKT, Adam, convergence proofs) remains in Track A

### Timer & Clock Math

- $f_{\text{timer}} = \frac{f_{\text{clock}}}{(\text{Prescaler}+1)(\text{Period}+1)}$ — computing interrupt frequencies from crystal oscillators
- PWM duty cycle: $\text{Duty\%} = \frac{\text{Compare}}{\text{Period}} \times 100$
- UART baud rate error: $\text{Err\%} = \frac{|\text{Actual} - \text{Target}|}{\text{Target}} \times 100$ — errors >2–3% cause framing failures
- GCD-based integer divisor arithmetic for frequency synthesis

---

## Phase 3: Domain Specializations

### Track A — AI / ML / DL

**Optimization Theory**

- Convexity, convex sets, convex functions
- Gradient descent, SGD, momentum, Adam — convergence conditions
- Lagrange multipliers, KKT conditions for constrained optimization
- *Convex Optimization* (Boyd & Vandenberghe) — formal framework for all ML loss minimization

**Information Theory**

- Shannon entropy: $H(X) = -\sum p(x) \log p(x)$
- Cross-entropy loss, KL divergence: $D_{KL}(P \| Q) = \sum P(x) \log \frac{P(x)}{Q(x)}$
- Mutual information — feature selection and representation learning

**Automatic Differentiation**

- Computational graphs — representing $f$ as a DAG of primitive operations
- **Forward-mode AD** — propagates tangent vectors (Jacobian-vector products, JVPs); efficient when inputs $\ll$ outputs
- **Reverse-mode AD** — propagates adjoints (vector-Jacobian products, VJPs); efficient when outputs $\ll$ inputs; *this is backpropagation*
- Dual numbers: $\epsilon^2 = 0$, so $f(a + b\epsilon) = f(a) + f'(a)b\epsilon$ — algebraic foundation of forward-mode AD
- Cross-domain reach: differentiable robotics simulators (MuJoCo MJX, Brax), adjoint methods in HPC, differentiable MPC

**Advanced Probability & Graphical Models**

- Markov chains, Hidden Markov Models (HMMs)
- Bayesian networks, factor graphs, belief propagation
- Variational inference, ELBO — math behind VAEs

**Graph Laplacians & GNN Math**

- Graph Laplacian: $L = D - A$ — eigenvalues encode connectivity; used in spectral clustering
- Spectral graph convolution — eigenvectors of $L$ as graph Fourier basis
- GNN message passing — aggregation operators, graph convolution, readout functions

**Tensor Calculus**

- Tensor rank, contraction, broadcasting semantics
- Einstein summation notation — how every DL framework expresses operations

**Quantization Math** *(critical for Embedded ML)*

- Affine mapping: $r = S \cdot (q - Z)$, where $S$ = scale, $Z$ = zero-point
- INT8 matrix multiply reformulation from FP32
- Per-layer vs per-channel scaling via Lagrange-constrained bit-budget optimization
- QAT vs PTQ — up to 60% compute reduction at INT4 with minimal accuracy loss

---

### Track B — Robotics

**3D Geometry & Rigid Body Kinematics**

- Rotation matrices $SO(3)$, homogeneous transforms $SE(3)$
- Euler angles and gimbal lock, axis-angle representation
- **Quaternions** — $q = w + xi + yj + zk$, SLERP interpolation
- **Dual Quaternions** — unify rotation + translation; 30–40% more efficient than SE(3) matrices
- Denavit-Hartenberg (DH) parameters for systematic forward kinematics

**Jacobians & Kinematic Singularities**

- Geometric Jacobian $J(q)$: maps $\dot{q} \to \dot{x}$
- Singularity detection via SVD: $\sigma_{\min}(J) \approx 0$ → rank-deficient
- Condition number: $\kappa(J) = \sigma_{\max}/\sigma_{\min}$
- **Damped Least Squares (DLS)**: $J^\dagger_\lambda = J^T(JJ^T + \lambda^2 I)^{-1}$ — prevents joint velocity blowup near singularities

**Control Theory**

- PID control, Ziegler-Nichols tuning, steady-state error
- State-space: $\dot{x} = Ax + Bu$, $y = Cx + Du$
- Controllability and observability (Gramian matrices)
- Root locus, Bode plots, Nyquist criterion

**Model Predictive Control (MPC)**

$$\min_{u} \sum_{k=0}^{N-1} (x_k^T Q x_k + u_k^T R u_k) + x_N^T P x_N$$

- Discrete dynamics: $x_{k+1} = Ax_k + Bu_k$
- Terminal cost $P$ via **Discrete Algebraic Riccati Equation (DARE)**
- Active Set / Interior Point solvers for real-time QP at 100–1000 Hz
- Lyapunov stability analysis

**State Estimation**

- Linear Kalman Filter, EKF, UKF
- Particle filters for non-Gaussian noise
- SLAM: factor graphs, pose graph optimization

**Lie Groups & Lie Algebras**

- $SO(3)$, $SE(3)$ as smooth manifolds; exponential/logarithmic maps
- Geometric Algebra (Clifford Algebra) — unifies quaternions, Lie groups, and screw theory

**Featherstone's Spatial Vector Algebra** *(Advanced — Simulator-Level)*

- Spatial 6D vectors: $\mathbf{v} = [\boldsymbol{\omega};\ \mathbf{v}_{\text{lin}}] \in \mathbb{R}^6$
- Articulated Body Algorithm (ABA): $O(N)$ forward dynamics vs $O(N^2)$ naive Newton-Euler
- Underlies MuJoCo, Bullet, Drake — relevant if **writing** a physics engine, optional if **using** one

---

### Track C — Embedded Systems

**Digital Signal Processing (DSP)** *(implementation layer — intuition already in Phase 1 Fourier)*

- FFT: Cooley-Tukey radix-2 butterfly, $O(N \log N)$
- Nyquist: $f_s \geq 2 f_{\max}$ to prevent aliasing
- Z-Transform for FIR and IIR filter design
- Windowing functions (Hann, Hamming) — reduce spectral leakage

**Computer Arithmetic**

- **IEEE 754** — sign, exponent, mantissa; denormals, NaN, ±∞, rounding modes
- **Fixed-point arithmetic** — Q-format (Q15, Q8.8); fractions without FPU
- Overflow detection, saturation arithmetic — critical for audio DSP and motor control
- **Unit analysis + scaling discipline** — tracking physical units through fixed-point pipelines, overflow budgeting per stage, and Q-format scaling validation; turns many firmware math bugs into compile-time non-bugs
- Modular arithmetic, GCD, prime factorization

**DMA Math**

- Ring buffer modulo indexing: $\text{idx}_{\text{next}} = (\text{idx} + 1) \bmod N$
- Power-of-two optimization: $\text{idx}_{\text{next}} = (\text{idx} + 1)\ \&\ (N-1)$ — works because $2^k - 1$ is an all-ones bitmask; replaces expensive integer division
- Alignment constraint: $\text{base\_addr} \bmod N = 0$ — violation silently corrupts DMA transfers
- Buffer sizing: $N_{\text{buffer}} \geq f_s \times t_{\text{proc}} \times \texttt{sizeof(sample)}$

**Discrete PID Implementation**

- Tustin (bilinear) discretization of continuous controllers
- Anti-windup integrator clamping — arithmetic saturation
- Fixed-point gain scaling to prevent 16/32-bit integer overflow

---

### Track D — High-Performance Computing (HPC)

**Memory Access Math & Strides**

- Stride: $\Delta = N \times \texttt{sizeof(T)}$ for column-access of a row-major array
- Cache line utilization: 64-byte lines; stride-1 = 1 miss per 16 floats; stride-$N$ = 1 miss per access
- **Blocked algorithms** (e.g., blocked GEMM) — loop tiling as *linear algebra structure* (block matrix multiplication) combined with cache behavior; choose tile size $T$ such that $3T^2 \times 4 \leq L1_{\text{cache}}$

**SIMD / Vectorization Math**

- Throughput: $\text{Speedup} = \frac{\text{Register width (bits)}}{\text{Element width (bits)}}$ — AVX-512 on FP32 → 16×
- Vectorizability: no loop-carried dependencies, unit-stride, aligned base pointers
- **Roofline Model**: $\text{Perf} = \min(\text{Peak FLOPS},\ \text{AI} \times \text{Mem BW})$
  - Compute-bound → optimize SIMD, fused multiply-add (FMA)
  - Memory-bound → optimize strides, tiling, prefetching

**Numerical Analysis**

- Floating-point error propagation, catastrophic cancellation
- Condition numbers — deepened from Phase 1 introduction
- Root-finding: Newton-Raphson, bisection, convergence rates
- Forward vs backward stability of algorithms

**Iterative & Sparse Solvers**

- Conjugate Gradient (CG) for symmetric positive-definite systems
- Krylov subspace methods (GMRES) for general sparse systems
- Preconditioning — transforms ill-conditioned to well-conditioned systems
- LU factorization with partial pivoting

**Graph Partitioning**

- Partitioning sparse graphs across parallel nodes to balance workload and minimize communication
- Spectral partitioning via Fiedler vector (second eigenvector of $L$)
- METIS-style multilevel partitioning — used in MPI-parallel PDE solvers

**Advanced HPC Methods**

- **Multigrid methods** — hierarchical coarse-to-fine solvers; $O(N)$ convergence for elliptic PDEs vs $O(N^{3/2})$ for direct solvers
- **Domain decomposition** — Schwarz methods, FETI; partitioning PDEs across parallel nodes
- **GPU occupancy math** — warps, thread blocks, shared memory banks; occupancy = active warps / max warps per SM; bank conflict analysis
- **Communication-avoiding algorithms** — $s$-step Krylov methods; latency-bandwidth model $T = \alpha + \beta n$

**Parallel Computing Math**

- **Amdahl's Law**: $S = \frac{1}{(1-p) + p/n}$
- **Gustafson's Law**: $S = n - \alpha(n-1)$
- Work-span model: parallelism = $T_1 / T_\infty$
- Communication complexity: bisection bandwidth

---

## Phase 4: The Convergence Zone

**TinyML / Edge AI**
Quantization math (A) + Fixed-point arithmetic (C) + DMA ring buffers (C) + Memory strides (D). Deploying INT8 neural nets on ESP32-class hardware with DMA-fed inference pipelines.

**Neural ODEs & PINNs**

- **Neural ODEs**: $\frac{dh(t)}{dt} = f_\theta(h(t), t)$, solved by RK4 or adaptive solvers; backprop via adjoint sensitivity method (Pontryagin + Lagrange multipliers), $O(1)$ memory cost in depth
- **PINNs**: $\mathcal{L} = \mathcal{L}_{\text{data}} + \mathcal{L}_{\text{PDE}} + \mathcal{L}_{\text{BC}}$ — embeds known physical laws as loss terms; solves PDEs without a mesh
- Prerequisites: Phase 2 ODEs + Track A optimization + Automatic Differentiation

**Differentiable Simulation**
Automatic Differentiation (A) + Rigid body dynamics (B) + Spatial vectors (B) + GPU math (D). The math bridge from sim-to-real in MuJoCo MJX, Brax, and Isaac Lab.

**Reinforcement Learning for Robotics**
MDPs (A) + MPC (B) + Featherstone dynamics (B) + GPU-parallel simulation (D). Requires all tracks simultaneously.

**Sparse Matrix Everything**
DL attention, GNNs (A), HPC sparse solvers (D), and graph partitioning (D) all reduce to sparse linear algebra — SVD, iterative solvers, and spectral methods converge here.

---

## Optional Appendix: Advanced Theory

For research-track readers — not core engineering requirements:

- **Measure Theory** — rigorous probability, $\sigma$-algebras, Lebesgue integration; needed for kernel methods (RKHS) and theoretical ML proofs
- **Functional Analysis** — Hilbert/Banach spaces, operator theory; foundation of kernel SVMs and PINNs convergence guarantees
- **Stochastic Calculus (Itô)** — SDEs, Brownian motion, Itô's lemma; continuous-time Kalman filtering and RL policy gradients

---

## Resource Map

| Topic | Best Resource |
|---|---|
| Linear Algebra | *Introduction to Linear Algebra* — Strang; 3Blue1Brown "Essence of Linear Algebra" |
| Calculus | 3Blue1Brown "Essence of Calculus"; *Calculus* — Stewart |
| Fourier Analysis | *The Fourier Transform and Its Applications* — Bracewell; 3Blue1Brown "But what is the Fourier Transform?" |
| Discrete-Time / DSP Fundamentals | *Digital Signals Theory* — Brian McFee *(free online)*; Oppenheim & Willsky (*Signals & Systems*) sampling chapter |
| All ML Math | [*Mathematics for Machine Learning*](https://textbooks.aimath.org/textbooks/approved-textbooks/deisenroth-faisal-ong/) — Deisenroth, Faisal & Ong *(free PDF)* |
| Optimization (intro + full) | [*Convex Optimization*](https://web.stanford.edu/~boyd/cvxbook/) — Boyd & Vandenberghe *(free PDF)*; Ch. 1–3 cover the Phase 2 vocabulary, remainder for Track A |
| Probability / Stats | *Pattern Recognition and ML* — Bishop |
| Automatic Differentiation (theory) | Baydin et al. "Automatic Differentiation in ML: a Survey" *(arXiv free)* |
| Automatic Differentiation (implementation) | Andrej Karpathy's [**micrograd**](https://github.com/karpathy/micrograd) *(GitHub, ~100 lines of Python)* |
| Neural ODEs / PINNs | Chen et al. 2018 "Neural ODEs" *(arXiv)*; Raissi et al. "PINNs" *(arXiv)* |
| Robotics Kinematics | [*Modern Robotics*](https://hades.mech.northwestern.edu/images/7/7f/MR.pdf) — Lynch & Park *(free online)* |
| Robotics Probability | *Probabilistic Robotics* — Thrun, Burgard & Fox |
| Lie Groups (accessible) | Joan Solà — "A micro Lie theory for state estimation" *(arXiv free)* |
| Spatial Vectors / Featherstone | *Rigid Body Dynamics Algorithms* — Featherstone |
| Control Theory | *Modern Control Engineering* — Ogata |
| MPC | *Model Predictive Control* — Rawlings, Mayne & Diehl *(free PDF)* |
| DSP / Embedded | *Digital Signal Processing* — Proakis & Manolakis |
| HPC Numerical Methods | *Numerical Linear Algebra* — Trefethen & Bau |
| GPU / HPC Programming | *Programming Massively Parallel Processors* — Kirk & Hwu |
| HPC General | *Numerical Recipes* — Press et al. |

---

## The 48-Hour Rule

> Every concept must produce something real within 48 hours of encountering it. Applied math sticks permanently; theoretical math fades in a week.

| Concept | 48-Hour Project |
|---|---|
| SVD | Implement PCA from scratch; compress an image using truncated SVD |
| Least Squares | Fit a line to noisy data via QR; compare condition numbers with normal equations |
| Jacobians | Compute end-effector velocity of a 2-joint planar arm in Python |
| Fourier Transform | Visualize your ESP32 ADC signal spectrum; identify dominant frequency |
| Differential Equations | Simulate a double pendulum using RK4; animate its chaotic trajectory |
| Discrete-Time / Aliasing | Sample a sine wave below Nyquist and reconstruct; observe aliasing artifacts |
| DMA Ring Buffer | Implement a lock-free circular audio buffer in C on bare metal |
| Roofline Model | Profile your own matrix multiply kernel; identify compute-bound vs memory-bound |
| Automatic Differentiation | Build a scalar-valued autograd engine from scratch (micrograd-style, ~100 lines) |
| Kalman Filter | Fuse noisy simulated GPS + accelerometer readings in Python |
| MPC | Implement a 1D cart position controller using a QP solver (OSQP) |
| Quantization | Quantize a small PyTorch model to INT8 and benchmark latency on CPU |
