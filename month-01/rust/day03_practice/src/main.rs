// Day 3 Practice — Variables, Types, Functions
// Study these, then try writing your own versions from scratch.

/// Returns true if n is even, false if odd.
///
/// Uses bitwise AND — bit 0 is 0 for even numbers, 1 for odd.
/// This connects back to Day 2's bit manipulation!
fn is_even(n: u32) -> bool {
    // TODO: implement this yourself first, then check the solution below
    //
    // Hint 1: even numbers have bit 0 = 0
    // Hint 2: you learned how to check a bit on Day 2: (reg >> n) & 1
    //
    // Solution (delete and try yourself first):
    n & 1 == 0
}

/// Converts Celsius to Fahrenheit.
///
/// Formula: F = C × 9/5 + 32
/// This is a simple linear transformation — you'll see these everywhere
/// when reading sensor datasheets (ADC counts → voltage → temperature).
fn celsius_to_fahrenheit(c: f64) -> f64 {
    // TODO: implement this yourself first
    //
    // Solution (delete and try yourself first):
    c * 9.0 / 5.0 + 32.0
}

// === BONUS: Try writing these yourself after finishing the main two ===

/// Returns the absolute value of an integer.
/// Practice: if/else as an expression (no ternary in Rust!)
fn abs_val(n: i32) -> i32 {
    if n < 0 { -n } else { n }
}

/// Counts how many even numbers are in a slice.
/// Practice: for loops, references, function calls.
fn count_evens(numbers: &[u32]) -> usize {
    let mut count = 0;
    for &n in numbers {
        if is_even(n) {
            count += 1;
        }
    }
    count
}

fn main() {
    // --- Variables & Mutability ---
    let x = 42; // immutable
    let mut y = 10; // mutable
    println!("before: x = {x}, y = {y}");
    y = x + 1; // allowed because y is mut
    println!("after:  x = {x}, y = {y}");

    // --- Shadowing (new binding, can change type) ---
    let val = 100;
    let val = val as f64 / 3.0; // shadow: i32 → f64
    println!("val = {val:.2}");

    // --- Scalar types ---
    let byte: u8 = 0xFF; // 8-bit unsigned (register-sized)
    let sensor: u16 = 4095; // 12-bit ADC in 16-bit container
    let temp: f64 = 36.6; // body temperature
    let active: bool = true;
    let emoji: char = '🦀';
    println!("byte={byte}, sensor={sensor}, temp={temp}, active={active}, emoji={emoji}");

    // --- String vs &str ---
    let greeting: &str = "hello"; // borrowed, static
    let mut name = String::from("Hari"); // owned, heap
    name.push_str(" K");
    println!("{greeting}, {name}!");

    // --- Compound types ---
    let point: (f64, f64) = (3.0, 4.0);
    let (px, py) = point; // destructuring
    println!("point = ({px}, {py})");

    let readings: [u16; 4] = [100, 200, 300, 400];
    for r in &readings {
        print!("{r} ");
    }
    println!();

    // --- Functions ---
    println!("is_even(42) = {}", is_even(42));
    println!("is_even(7)  = {}", is_even(7));
    println!("0°C = {}°F", celsius_to_fahrenheit(0.0));
    println!("100°C = {}°F", celsius_to_fahrenheit(100.0));
    println!("37°C = {:.1}°F", celsius_to_fahrenheit(37.0));

    // --- Bonus ---
    println!("abs(-5) = {}", abs_val(-5));
    let nums = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    println!("evens in 1..10: {}", count_evens(&nums));
}

// ============================================================
// TESTS — run with `cargo test`
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_even_with_even() {
        assert!(is_even(0));
        assert!(is_even(2));
        assert!(is_even(42));
        assert!(is_even(1_000_000));
    }

    #[test]
    fn test_is_even_with_odd() {
        assert!(!is_even(1));
        assert!(!is_even(3));
        assert!(!is_even(99));
    }

    #[test]
    fn test_celsius_to_fahrenheit_freezing() {
        let f = celsius_to_fahrenheit(0.0);
        assert!((f - 32.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_celsius_to_fahrenheit_boiling() {
        let f = celsius_to_fahrenheit(100.0);
        assert!((f - 212.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_celsius_to_fahrenheit_body() {
        let f = celsius_to_fahrenheit(37.0);
        assert!((f - 98.6).abs() < 0.01);
    }

    #[test]
    fn test_celsius_to_fahrenheit_negative() {
        let f = celsius_to_fahrenheit(-40.0);
        assert!((f - (-40.0)).abs() < f64::EPSILON); // -40 is the same in both scales!
    }

    #[test]
    fn test_abs_val() {
        assert_eq!(abs_val(-5), 5);
        assert_eq!(abs_val(5), 5);
        assert_eq!(abs_val(0), 0);
    }

    #[test]
    fn test_count_evens() {
        assert_eq!(count_evens(&[1, 2, 3, 4, 5]), 2);
        assert_eq!(count_evens(&[2, 4, 6]), 3);
        assert_eq!(count_evens(&[1, 3, 5]), 0);
        assert_eq!(count_evens(&[]), 0);
    }
}
