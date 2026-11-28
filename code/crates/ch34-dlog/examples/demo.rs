use ch34_dlog::arith::*;
use ch34_dlog::{bsgs::bsgs, index_calculus, pohlig::*, rho::rho};
use std::time::Instant;

fn main() {
    for bits in [32u32, 36, 40] {
        let (p, q) = next_safe_prime(1 << bits);
        let x = 0x9E37_79B9_7F4A_7C15 % q;
        let h = pow_mod(4, x, p);
        let t = Instant::now();
        let x1 = bsgs(4, h, q, p).unwrap();
        let tb = t.elapsed();
        let t = Instant::now();
        let (x2, s) = rho(4, h, q, p).unwrap();
        let tr = t.elapsed();
        assert_eq!(x1, x2);
        println!(
            "{bits}비트 q: BSGS {tb:.2?}, rho {tr:.2?} ({s}걸음, √q={})",
            (q as f64).sqrt() as u64
        );
    }
    let p = (1u64 << 61) - 1;
    println!("p-1 = {:?}", factor(p - 1));
    let g = (2..).find(|&g| is_generator(g, p)).unwrap();
    let h = pow_mod(g, 0x1234_5678_9ABC_DEF, p);
    let t = Instant::now();
    let x = pohlig_hellman(g, h, p - 1, p);
    println!("g={g}, PH: x={x:#x} ({:.2?})", t.elapsed());
    let (p, _) = next_safe_prime(10_000_000);
    let g = (2..).find(|&g| is_generator(g, p)).unwrap();
    let (fb, _l, tried) = index_calculus::precompute(g, p, 60);
    println!("IC p={p} g={g} 기저 {}개, 시도 {tried}", fb.len());
}
