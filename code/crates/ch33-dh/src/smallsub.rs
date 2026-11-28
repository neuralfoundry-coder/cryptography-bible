//! 림–리(Lim–Lee) 소부분군 공격 시뮬레이션
use crate::arith::{crt, is_prime, mul_mod, pow_mod};

/// 2·3·5·…·43 (43 소수 계승)
pub const SMALL: [u64; 14] =
    [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43];

/// p - 1 = k·∏SMALL 인 '나쁜' 소수를 찾는다.
pub fn weak_prime() -> u64 {
    let m: u64 = SMALL.iter().product();
    (1..).map(|k| k * m + 1).find(|&p| is_prime(p)).unwrap()
}

/// 피해자: 비밀 x 를 고정해 두고, 받은 y 로 K = y^x 를
/// 만든 뒤 K 로 '인증한' 태그를 돌려준다 (검증 없음).
pub struct Victim {
    pub p: u64,
    x: u64,
}

pub fn tag(k: u64) -> u64 {
    // 장난감 MAC: K 에 의존하는 결정적 값이면 충분하다.
    k.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(17)
}

impl Victim {
    pub fn new(p: u64, x: u64) -> Self {
        Victim { p, x }
    }
    pub fn respond(&self, y: u64) -> u64 {
        tag(pow_mod(y, self.x, self.p))
    }
}

/// 위수 r 인 원소를 하나 만든다.
pub fn element_of_order(p: u64, r: u64) -> u64 {
    (2..)
        .map(|a| pow_mod(a, (p - 1) / r, p))
        .find(|&h| h != 1)
        .unwrap()
}

/// 각 소인수 r 마다 x mod r 을 알아내고 CRT 로 합친다.
/// 반환: (x mod M, M, 질의 수)
pub fn attack(v: &Victim) -> (u64, u64, usize) {
    let p = v.p;
    let (mut rs, mut queries) = (Vec::new(), 0);
    for &r in &SMALL {
        let h = element_of_order(p, r);
        let t = v.respond(h);
        queries += 1;
        // h^i 를 i = 0..r 로 오프라인 대입
        let mut k = 1;
        let mut found = None;
        for i in 0..r {
            if tag(k) == t {
                found = Some(i);
                break;
            }
            k = mul_mod(k, h, p);
        }
        rs.push(found.unwrap());
    }
    let (x, m) = crt(&rs, &SMALL);
    (x, m, queries)
}
