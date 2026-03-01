# Day 2 — Boolean Algebra & Bitwise Operations
> 🧮 March 2, 2026 | Time: 3 hours

---

## 1. Boolean Algebra Truth Tables

Write these out **by hand** in your notebook.

### AND (`∧` / `·` / `&`)
| A | B | A ∧ B |
|---|---|-------|
| 0 | 0 |   0   |
| 0 | 1 |   0   |
| 1 | 0 |   0   |
| 1 | 1 |   1   |

> Only true when **both** inputs are true.

### OR (`∨` / `+` / `|`)
| A | B | A ∨ B |
|---|---|-------|
| 0 | 0 |   0   |
| 0 | 1 |   1   |
| 1 | 0 |   1   |
| 1 | 1 |   1   |

> True when **at least one** input is true.

### XOR (`⊕` / `^`)
| A | B | A ⊕ B |
|---|---|-------|
| 0 | 0 |   0   |
| 0 | 1 |   1   |
| 1 | 0 |   1   |
| 1 | 1 |   0   |

> True when inputs are **different**. Critical in crypto (one-time pad), error detection (CRC), and toggle logic.

### NOT (`¬` / `~` / `'`)
| A | ¬A |
|---|-----|
| 0 |  1  |
| 1 |  0  |

---

## 2. De Morgan's Laws

The two laws that connect AND, OR, and NOT:

```
Law 1:  ¬(A · B) = ¬A + ¬B       "NOT of AND = OR of NOTs"
Law 2:  ¬(A + B) = ¬A · ¬B       "NOT of AND = AND of NOTs"
```

### Prove by truth table (DO THIS BY HAND):

**Law 1: ¬(A · B) = ¬A + ¬B**

| A | B | A·B | ¬(A·B) | ¬A | ¬B | ¬A+¬B |
|---|---|-----|--------|----|----|-------|
| 0 | 0 |  0  |   1    |  1 |  1 |   1   |
| 0 | 1 |  0  |   1    |  1 |  0 |   1   |
| 1 | 0 |  0  |   1    |  0 |  1 |   1   |
| 1 | 1 |  1  |   0    |  0 |  0 |   0   |

✅ Columns ¬(A·B) and ¬A+¬B match — Law 1 proven.

**Law 2: ¬(A + B) = ¬A · ¬B** — prove this one yourself!

### Why De Morgan's matters:
- **Digital logic:** NAND gates are universal — any circuit can be built from NANDs alone. De Morgan's is how you transform between gate types.
- **Programming:** `!(a && b)` is the same as `(!a || !b)` — compiler optimizations rely on this.
- **Set theory:** complement of union = intersection of complements — same structure.

---

## 3. Bitwise Operations

These operate on individual bits. In Rust (and C), they work on integer types.

| Operation       | Symbol | Example (8-bit)                            | Result       |
|-----------------|--------|--------------------------------------------|--------------|
| AND             | `&`    | `0b1100_1010 & 0b1111_0000`                | `0b1100_0000` |
| OR              | `\|`   | `0b1100_1010 \| 0b0000_1111`               | `0b1100_1111` |
| XOR             | `^`    | `0b1100_1010 ^ 0b1111_1111`                | `0b0011_0101` |
| NOT             | `!`    | `!0b0000_1111u8`                           | `0b1111_0000` |
| Left shift      | `<<`   | `0b0000_0001 << 5`                         | `0b0010_0000` |
| Right shift     | `>>`   | `0b1000_0000 >> 3`                         | `0b0001_0000` |

---

## 4. Bit Manipulation Idioms

These are the **bread and butter of embedded/firmware programming**. Memorize them.

```
Set bit n:     reg |=  (1 << n)       // Force bit n to 1
Clear bit n:   reg &= !(1 << n)       // Force bit n to 0  (Rust uses ! for bitwise NOT)
Toggle bit n:  reg ^=  (1 << n)       // Flip bit n
Check bit n:   (reg >> n) & 1         // Extract bit n (result is 0 or 1)
```

### Why these matter:
- **GPIO registers:** Setting pin 5 high = `PORTB |= (1 << 5)`
- **Status flags:** Checking if bit 3 is set in a status register = `(STATUS >> 3) & 1`
- **Masks:** `0xFF00` extracts the upper byte of a 16-bit value

### Quick mental model:
- Shift left = **multiply** by 2 (per position)
- Shift right = **divide** by 2 (per position, integer division)
- `1 << n` creates a number with ONLY bit n set (a "bit mask")

---

## 5. Practice Problems (Pen & Paper)

### Problem 1: De Morgan's Simplification
Simplify: $\overline{(\bar{A} + B) \cdot (A + \bar{B})}$

<details>
<summary>Solution (try first!)</summary>

Apply De Morgan's to the outer NOT:
$$\overline{(\bar{A} + B) \cdot (A + \bar{B})} = \overline{(\bar{A} + B)} + \overline{(A + \bar{B})}$$

Apply De Morgan's to each term:
$$= (A \cdot \bar{B}) + (\bar{A} \cdot B)$$

This is **A XOR B**! (true when A and B differ)

</details>

### Problem 2: Bitwise AND
What is `0b1100_1010 & 0b1111_0000`?

<details>
<summary>Solution</summary>

```
  1100 1010
& 1111 0000
-----------
  1100 0000
```
Answer: `0b1100_0000` = `0xC0` = 192

The mask `0xF0` extracts the upper nibble.
</details>

### Problem 3: Left Shift
What is `0b0000_0001 << 5`?

<details>
<summary>Solution</summary>

```
0000 0001  →  shift left 5  →  0010 0000
```
Answer: `0b0010_0000` = `0x20` = 32

This is `1 × 2⁵ = 32`. Left shift by n = multiply by 2ⁿ.
</details>

### Problem 4 (Extra): Register manipulation
You have an 8-bit register `reg = 0b1010_0110`. Write the expression to:
- (a) Set bit 0 → `reg | 0b0000_0001` = `0b1010_0111`
- (b) Clear bit 2 → `reg & !0b0000_0100` = `reg & 0b1111_1011` = `0b1010_0010`
- (c) Toggle bit 5 → `reg ^ 0b0010_0000` = `0b1000_0110`
- (d) Check if bit 7 is set → `(reg >> 7) & 1` = `1` (yes, it's set)

### Problem 5 (Extra): Multi-step
Given a GPIO port register `PORT = 0x3C` (`0011_1100`):
1. Which pins are HIGH? → Pins 2, 3, 4, 5
2. Set pin 7 HIGH → `PORT |= (1 << 7)` → `0xBC` (`1011_1100`)
3. Clear pins 2 and 3 → `PORT &= !(0b0000_1100)` → `0xB0` (`1011_0000`)

---

## ✅ Day 2 Checklist

- [ ] Write out all 4 truth tables (AND, OR, XOR, NOT) by hand
- [ ] Write De Morgan's Laws from memory
- [ ] Prove De Morgan's Law 1 by truth table
- [ ] Prove De Morgan's Law 2 by truth table (yourself!)
- [ ] Understand all 6 bitwise operations with examples
- [ ] Memorize the 4 bit manipulation idioms (set/clear/toggle/check)
- [ ] Complete all 5 practice problems on paper
- [ ] Add SR entries to `review_queue.md`
