//! cargo run --release --example dudect
use ch67_consttime::{dudect::measure, mask};
use core::hint::black_box;

// 타이머 해상도(수십 ns)보다 길게: 한 측정에 64번 호출
const REPS: usize = 64;

fn main() {
    let secret = [0u8; 32];
    let n = 300_000;
    let leaky = measure(n, 42, |x| {
        let mut r = false;
        for _ in 0..REPS {
            r ^= mask::leaky_eq_bytes(black_box(x), &secret);
        }
        r
    });
    let ct = measure(n, 42, |x| {
        let mut r = 0;
        for _ in 0..REPS {
            r ^= mask::ct_eq_bytes(black_box(x), &secret);
        }
        r == 1
    });
    for (name, r) in [("leaky_eq", leaky), ("ct_eq", ct)] {
        println!(
            "{name:<9} n={} |t|={:>7.2} cropped |t|={:>7.2}",
            r.samples,
            r.t_raw.abs(),
            r.t_cropped.abs()
        );
    }
}
