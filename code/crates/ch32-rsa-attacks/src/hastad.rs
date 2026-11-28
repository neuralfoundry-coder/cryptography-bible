//! 하스타드 방송 공격: 같은 m 을 e=3 으로 세 사람에게 보냈을 때
use crate::keys::modinv;
use num_bigint::BigUint;
use num_traits::Zero;

/// 중국인의 나머지 정리: x ≡ c_i (mod n_i)
pub fn crt(cs: &[BigUint], ns: &[BigUint]) -> BigUint {
    let big_n: BigUint = ns.iter().product();
    let mut x = BigUint::zero();
    for (c, n) in cs.iter().zip(ns) {
        let ni = &big_n / n;
        let inv = modinv(&(&ni % n), n).expect("서로소여야 한다");
        x += c * &ni * inv;
    }
    x % big_n
}

/// m^3 < n1 n2 n3 이므로 CRT 결과의 정수 세제곱근이 곧 m
pub fn broadcast_attack(cs: &[BigUint], ns: &[BigUint]) -> BigUint {
    let m_cubed = crt(cs, ns);
    let m = m_cubed.cbrt();
    assert_eq!(&m * &m * &m, m_cubed, "세제곱수가 아니다");
    m
}
