# Day 3 — Rust: Setup + Variables + Types
> 🦀 March 3, 2026 | Time: 3 hours | Rust Book Ch. 1–3

---

## 1. Cargo Commands (Your Daily Drivers)

| Command | What it does | When to use |
|---------|-------------|-------------|
| `cargo new project_name` | Creates a new project (binary) | Starting a new project |
| `cargo build` | Compiles (debug mode) | When you need the binary |
| `cargo run` | Build + execute | Most common — use this |
| `cargo check` | Type-checks without building | Fast feedback loop |
| `cargo clippy` | Linter — catches common mistakes | After every change |
| `cargo fmt` | Auto-formats your code | Before every commit |
| `cargo test` | Runs `#[test]` functions | Verifying correctness |

> **Workflow:** Write code → `cargo check` (fast) → `cargo clippy` (lint) → `cargo test` (verify) → `cargo fmt` (clean up) → `cargo run` (execute if needed)

---

## 2. Variables & Mutability

```rust
let x = 5;           // immutable — cannot reassign
let mut y = 10;       // mutable — can reassign
y = 20;               // ✅ ok
// x = 10;            // ❌ error: cannot assign twice to immutable variable

let x = "hello";      // shadowing — new binding, can even change type
```

**Key insight:** Rust defaults to immutable. This isn't a restriction — it's a **guarantee** that makes concurrent code safe. You opt INTO mutation, not out of it.

### Constants vs `let`
```rust
const MAX_RETRIES: u32 = 5;    // must have type annotation, evaluated at compile time
let timeout = 1000;             // type inferred, evaluated at runtime
```

---

## 3. Scalar Types

These are single-value types. **Every one maps to a real hardware concept.**

### Integers
| Signed | Unsigned | Size | Range (signed) | Range (unsigned) |
|--------|----------|------|----------------|------------------|
| `i8`   | `u8`     | 1 byte | -128 to 127 | 0 to 255 |
| `i16`  | `u16`    | 2 bytes | -32,768 to 32,767 | 0 to 65,535 |
| `i32`  | `u32`    | 4 bytes | -2,147,483,648 to 2,147,483,647 | 0 to 4,294,967,295 |
| `i64`  | `u64`    | 8 bytes | ±9.2×10¹⁸ | 0 to 1.8×10¹⁹ |
| `i128` | `u128`   | 16 bytes | huge | huge |
| `isize`| `usize`  | ptr size | platform-dependent | indexing, lengths |

**Default integer type is `i32`** — good general-purpose choice on 32/64-bit CPUs.

**Why widths matter (firmware reality):**
```rust
// On an 8-bit MCU, a GPIO register is 8 bits wide
let port_b: u8 = 0xFF;      // ✅ fits one register
let wrong: u32 = 0xFF;       // wastes 3 bytes on an 8-bit chip

// Sensor reading might be 16-bit ADC
let adc_value: u16 = 4095;   // 12-bit ADC max value in a 16-bit container
```

### Integer Literals & Suffixes (Crucial for Firmware)
You can append the exact type to the end of a number. If you don't, Rust defaults to `i32`.

```rust
let decimal = 255u8;          // explicitly an 8-bit unsigned integer
let hex = 0xFFu8;             // hex literal, explicitly u8
let binary = 0b1111_0000u8;   // binary literal (underscores for readability)

// Why this matters for your Day 2 bitwise math:
// let bad_mask = 1 << 5;     // Rust infers i32! Will fail if applied to a u8 register
let good_mask = 1u8 << 5;     // Explicitly u8 — use this for 8-bit hardware registers!
```

### Floating Point
```rust
let x: f64 = 3.14159;    // 64-bit (default) — double precision, ~15 digits
let y: f32 = 3.14;       // 32-bit — single precision, ~7 digits
// Use f64 unless memory-constrained (embedded) or GPU (which prefers f32)
```

### Bool & Char
```rust
let active: bool = true;     // 1 byte (not 1 bit!)
let c: char = '🦀';           // 4 bytes — full Unicode scalar value (not just ASCII)
```

---

## 4. String vs &str

This is the **#1 source of confusion** for Rust beginners. Settle it now.

```rust
// &str — a borrowed view into string data (usually a string literal)
let greeting: &str = "hello";       // lives in binary's read-only memory
                                     // you DO NOT own this data

// String — an owned, growable, heap-allocated string
let mut name = String::from("Hari"); // you OWN this data
name.push_str(" K");                 // can modify because owned + mut
```

| | `&str` | `String` |
|---|--------|---------|
| Ownership | Borrowed | Owned |
| Where | Stack pointer + length | Heap-allocated buffer |
| Mutable | No | Yes (if `mut`) |
| Use when | Reading string data | Building/modifying strings |

> **Rule of thumb:** Functions that just *read* strings should take `&str`. Functions that need to *own* a string should take `String`.

---

## 5. Compound Types

### Tuples — fixed-size, mixed types
```rust
let point: (f64, f64) = (3.0, 4.0);
let (x, y) = point;              // destructuring
let first = point.0;             // index access
```

### Arrays — fixed-size, same type
```rust
let sensors: [u16; 4] = [0, 1023, 512, 768];  // [type; length]
let reading = sensors[2];                       // 512 — bounds-checked at runtime!
// sensors[10];                                 // ❌ panic: index out of bounds
```

### Vec<T> — growable array (preview)
```rust
let mut readings: Vec<f64> = Vec::new();
readings.push(3.14);
readings.push(2.71);
println!("Got {} readings", readings.len());  // 2
```

---

## 6. Control Flow — Everything is an Expression

### if/else as expression
```rust
let speed = 42;
let status = if speed > 100 { "fast" } else { "normal" };
// No ternary operator in Rust — this IS the ternary
```

### Loops
```rust
// loop — infinite until break (can return values!)
let result = loop {
    // ... some work ...
    if done { break 42; }  // loop evaluates to 42
};

// while
while condition {
    // ...
}

// for — the one you'll use 90% of the time
for i in 0..10 {          // 0 to 9 (exclusive end)
    println!("{}", i);
}

for val in &sensors {     // iterate by reference (borrowing)
    println!("{}", val);
}
```

---

## 7. Functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b    // no semicolon = expression = return value
}

fn greet(name: &str) {
    println!("Hello, {}!", name);  // no return type = returns ()
}
```

**Expression vs Statement:**
```rust
let y = {
    let x = 3;
    x + 1        // expression — no semicolon → this block evaluates to 4
};
// y = 4

let z = {
    let x = 3;
    x + 1;       // statement (semicolon!) → block evaluates to ()
};
// z = ()  ← probably not what you wanted
```

> **The semicolon rule:** No semicolon on the last line = return that value. Semicolon = throw away the value, return `()`.

---

## ✅ Day 3 Checklist

- [ ] Read Rust Book Ch. 1–3 (skim what you already know, slow down on new parts)
- [ ] Know all 7 cargo commands and when to use each
- [ ] Understand `let` vs `let mut` vs `const`
- [ ] List all scalar types from memory (ints, floats, bool, char)
- [ ] Explain `String` vs `&str` in one sentence each
- [ ] Know tuples, arrays, Vec preview
- [ ] Understand `if` as expression, all 3 loops, `for` iteration
- [ ] Understand expression vs statement (semicolon rule)
- [ ] Rustlings: complete `variables`, `functions`, `if` sections
- [ ] Write `fn is_even(n: u32) -> bool` and `fn celsius_to_fahrenheit(c: f64) -> f64`
- [ ] Run `cargo clippy` — zero warnings
- [ ] Add SR entry to `review_queue.md`
