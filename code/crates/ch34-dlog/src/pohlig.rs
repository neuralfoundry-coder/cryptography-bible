//! 폴리그–헬먼: 군의 위수가 매끄러우면 이산로그가 쉽다
use crate::arith::{crt, inv_mod, mul_mod, pow_mod};
use crate::bsgs::bsgs;

/// 시행 나눗셈 소인수분해: [(q, e)]
pub fn factor(mut n: u64) -> Vec<(u64, u32)> {
    let mut out = Vec::new();
    let mut d = 2;
    while d * d <= n {
        let mut e = 0;
        while n % d == 0 {
            n /= d;
            e += 1;
        }
        if e > 0 {
            out.push((d, e));
        }
        d += if d == 2 { 1 } else { 2 };
    }
    if n > 1 {
        out.push((n, 1));
    }
    out
}

/// 위수 q^e 부분군에서 q진 자릿수를 하나씩 구한다.
fn dlog_prime_power(g: u64, h: u64, q: u64, e: u32, p: u64) -> u64 {
    let gamma = pow_mod(g, q.pow(e - 1), p); // 위수 q
    let g_inv = inv_mod(g, p).unwrap();
    let mut x = 0u64;
    for k in 0..e {
        // h_k = (g^(-x) h)^(q^(e-1-k))
        let t = mul_mod(pow_mod(g_inv, x, p), h, p);
        let hk = pow_mod(t, q.pow(e - 1 - k), p);
        let d = bsgs(gamma, hk, q, p).unwrap();
        x += d * q.pow(k);
    }
    x
}

/// n = g 의 위수. log_g h 를 구한다.
pub fn pohlig_hellman(g: u64, h: u64, n: u64, p: u64) -> u64 {
    let (mut rs, mut ms) = (Vec::new(), Vec::new());
    for (q, e) in factor(n) {
        let qe = q.pow(e);
        let gi = pow_mod(g, n / qe, p);
        let hi = pow_mod(h, n / qe, p);
        rs.push(dlog_prime_power(gi, hi, q, e, p));
        ms.push(qe);
    }
    crt(&rs, &ms).0
}

/// 위수 p-1 의 소인수로 원시근(생성원)인지 판정
pub fn is_generator(g: u64, p: u64) -> bool {
    factor(p - 1)
        .iter()
        .all(|&(q, _)| pow_mod(g, (p - 1) / q, p) != 1)
}
