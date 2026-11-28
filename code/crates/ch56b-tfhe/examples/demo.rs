//! PBS 한 번의 시간과 잡음 크기를 출력한다.
use ch56b_tfhe::pbs::{ClientKey, TOY};
use ch56b_tfhe::torus::signed;
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::time::Instant;

fn log2(e: i64) -> f64 {
    (e.unsigned_abs().max(1) as f64).log2() - 32.0
}

fn main() {
    let mut rng = StdRng::seed_from_u64(7);
    let ck = ClientKey::new(&mut rng, TOY);
    let t = Instant::now();
    let sk = ck.server_key(&mut rng);
    println!("평가 키 생성: {:?}", t.elapsed());
    let c = ck.encrypt(&mut rng, 3, 8);
    let z = ck.encrypt(&mut rng, 0, 8);
    let mut big = c.clone();
    for _ in 0..255 {
        big = big.add(&z); // 값은 3 그대로, 잡음만 커진다
    }
    let mu = ch56b_tfhe::torus::encode(3, 8);
    let e0 = signed(ck.lwe.phase(&big).wrapping_sub(mu));
    println!("0을 255번 더한 뒤 잡음: 2^{:.1}", log2(e0));
    let t = Instant::now();
    let r = sk.apply(&big, 8, |x| (x * x) % 8);
    println!("PBS 1회: {:?}", t.elapsed());
    let ph = ck.lwe.phase(&r);
    let mu = ch56b_tfhe::torus::encode(ck.decrypt(&r, 8), 8);
    let e1 = signed(ph.wrapping_sub(mu));
    println!(
        "결과 {} , PBS 후 잡음: 2^{:.1}",
        ck.decrypt(&r, 8),
        log2(e1)
    );
}
