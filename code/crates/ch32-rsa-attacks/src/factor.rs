//! 잘못 만든 소수로 인한 인수분해: 페르마 방법과 공유 소수 GCD
use crate::keys::exact_sqrt;
use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::One;

/// p, q 가 가까우면 a = ceil(sqrt(n)) 부근에서 a^2 - n 이 제곱수
pub fn fermat(n: &BigUint, max_steps: u64) -> Option<(BigUint, BigUint)> {
    let n_i = BigInt::from(n.clone());
    let mut a = n_i.sqrt();
    if &a * &a < n_i {
        a += 1;
    }
    for _ in 0..max_steps {
        if let Some(b) = exact_sqrt(&(&a * &a - &n_i)) {
            let p = (&a + &b).to_biguint()?;
            let q = (&a - &b).to_biguint()?;
            return Some((p, q));
        }
        a += 1;
    }
    None
}

/// 모든 쌍의 gcd: 하나라도 1 이 아니면 두 키 모두 깨진다.
pub fn shared_primes(ns: &[BigUint]) -> Vec<(usize, usize, BigUint)> {
    let mut hits = Vec::new();
    for i in 0..ns.len() {
        for j in i + 1..ns.len() {
            let g = ns[i].gcd(&ns[j]);
            if !g.is_one() {
                hits.push((i, j, g));
            }
        }
    }
    hits
}
