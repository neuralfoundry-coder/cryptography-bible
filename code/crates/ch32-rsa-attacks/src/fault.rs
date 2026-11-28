//! 벨코어 결함 공격: CRT 서명 한쪽이 틀리면 gcd 로 p 가 나온다
use crate::keys::{modinv, Key};
use num_bigint::BigUint;
use num_integer::Integer;

/// CRT 서명. `glitch` 가 참이면 mod q 쪽 결과가 1 비트 틀린다.
pub fn sign_crt(k: &Key, m: &BigUint, glitch: bool) -> BigUint {
    let dp = &k.d % (&k.p - 1u32);
    let dq = &k.d % (&k.q - 1u32);
    let sp = m.modpow(&dp, &k.p);
    let mut sq = m.modpow(&dq, &k.q);
    if glitch {
        sq ^= BigUint::from(1u32); // 전압 글리치 흉내
    }
    let qinv = modinv(&k.q, &k.p).unwrap();
    let h = (&qinv * (&sp + &k.p - &sq % &k.p)) % &k.p;
    sq + h * &k.q
}

/// s' 는 mod p 로는 맞고 mod q 로는 틀리다 → gcd(s'^e - m, n) = p
pub fn recover_p(
    n: &BigUint,
    e: &BigUint,
    m: &BigUint,
    faulty: &BigUint,
) -> BigUint {
    let se = faulty.modpow(e, n);
    let diff = (se + n - m % n) % n;
    diff.gcd(n)
}
