//! cargo run --release --example dudect
use ch67_consttime::{dudect::measure, mask};

fn main() {
    let secret = [0u8; 32];
    let n = 500_000;
    let leaky = measure(n, 42, |x| mask::leaky_eq_bytes(x, &secret));
    let ct = measure(n, 42, |x| mask::ct_eq_bytes(x, &secret) == 1);
    for (name, r) in [("leaky_eq", leaky), ("ct_eq", ct)] {
        println!(
            "{name:<9} n={} |t|={:>7.2} cropped |t|={:>7.2}",
            r.samples,
            r.t_raw.abs(),
            r.t_cropped.abs()
        );
    }
}
