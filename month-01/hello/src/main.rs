use std::f64::consts;

fn main() {
    let x: f64 = consts::PI;
    if (x - consts::PI).abs() < f64::EPSILON {
        // ⚠️ Clippy warns: comparing floats with == is dangerous
        println!("pi-ish");
    }
}
