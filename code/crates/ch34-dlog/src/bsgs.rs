//! 아기걸음-거인걸음 (Shanks, 1971)
use crate::arith::{inv_mod, mul_mod, pow_mod};
use std::collections::HashMap;

/// g^x = h (mod p), 0 ≤ x < n 인 x 를 찾는다.
/// n 은 g 의 위수(또는 x 의 상한).
pub fn bsgs(g: u64, h: u64, n: u64, p: u64) -> Option<u64> {
    let m = (n as f64).sqrt().ceil() as u64;
    // 아기걸음: g^j → j
    let mut table = HashMap::with_capacity(m as usize);
    let mut e = 1;
    for j in 0..m {
        table.entry(e).or_insert(j);
        e = mul_mod(e, g, p);
    }
    // 거인걸음: h·g^(-m·i)
    let giant = pow_mod(inv_mod(g, p)?, m, p);
    let mut gamma = h % p;
    for i in 0..m {
        if let Some(&j) = table.get(&gamma) {
            return Some(i * m + j);
        }
        gamma = mul_mod(gamma, giant, p);
    }
    None
}
