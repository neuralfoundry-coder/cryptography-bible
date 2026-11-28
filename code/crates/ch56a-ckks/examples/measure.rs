//! 레벨마다 오차(비트 정밀도)를 출력한다.
use ch56a_ckks::ckks::{Ckks, Params};
use ch56a_ckks::encoding::C;

fn bits(e: f64) -> f64 {
    -e.log2()
}

fn main() {
    let mut h = Ckks::new(Params::new(32, 55, 40, 6, 61), 7);
    let k = h.keygen(&[]);
    println!("q = {:?}\nP = {}", h.par.q, h.par.p);
    let z: Vec<C> = (0..16)
        .map(|j| C::new(1.0 - 0.003 * j as f64, 0.0))
        .collect();
    let mut c = h.encrypt(&k, &z);
    let mut w = z.clone();
    for d in 0..=6 {
        let got = h.decrypt(&k, &c);
        let e = got
            .iter()
            .zip(&w)
            .map(|(a, b)| (*a - *b).abs())
            .fold(0.0, f64::max);
        println!(
            "depth {d} level {} err {:.2e} ({:.1} bits)",
            c.level,
            e,
            bits(e)
        );
        if d < 6 {
            c = h.rescale(&h.mul(&c, &c, &k));
            w = w.iter().map(|x| *x * *x).collect();
        }
    }
}
