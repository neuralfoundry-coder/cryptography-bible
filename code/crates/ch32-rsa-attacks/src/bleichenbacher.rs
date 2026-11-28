//! 블라이헨바허(1998) 백만 메시지 공격: PKCS#1 v1.5 패딩 오라클
use crate::keys::Key;
use num_bigint::BigUint;
use num_traits::One;
use rand::Rng;

pub fn k_bytes(n: &BigUint) -> usize {
    ((n.bits() + 7) / 8) as usize
}

/// EM = 00 02 PS(0 아닌 무작위 ≥ 8바이트) 00 M
pub fn pkcs1_v15_pad<R: Rng>(m: &[u8], k: usize, rng: &mut R) -> Vec<u8> {
    assert!(m.len() + 11 <= k);
    let mut em = vec![0x00, 0x02];
    for _ in 0..k - 3 - m.len() {
        em.push(rng.gen_range(1..=255u8));
    }
    em.push(0x00);
    em.extend_from_slice(m);
    em
}

/// 서버: 복호 결과가 00 02 로 시작하는지만 알려 준다.
pub struct Oracle {
    key: Key,
    pub queries: u64,
}

impl Oracle {
    pub fn new(key: Key) -> Self {
        Oracle { key, queries: 0 }
    }
    pub fn conforming(&mut self, c: &BigUint) -> bool {
        self.queries += 1;
        let m = c.modpow(&self.key.d, &self.key.n);
        let k = k_bytes(&self.key.n);
        // 00 02 xx... ⇔ 2B ≤ m < 3B
        let b = BigUint::one() << (8 * (k - 2));
        m >= &b * 2u32 && m < &b * 3u32
    }
}

fn ceil_div(a: &BigUint, b: &BigUint) -> BigUint {
    (a + b - 1u32) / b
}

fn merge(mut v: Vec<(BigUint, BigUint)>) -> Vec<(BigUint, BigUint)> {
    v.sort();
    let mut out: Vec<(BigUint, BigUint)> = Vec::new();
    for (a, b) in v {
        match out.last_mut() {
            Some(last) if a <= last.1 => {
                if b > last.1 {
                    last.1 = b;
                }
            }
            _ => out.push((a, b)),
        }
    }
    out
}

/// c0 는 이미 PKCS 형식에 맞는 암호문(s0 = 1). 평문 정수 m 을 돌려준다.
pub fn attack(
    n: &BigUint,
    e: &BigUint,
    c0: &BigUint,
    oracle: &mut Oracle,
) -> BigUint {
    let k = k_bytes(n);
    let b = BigUint::one() << (8 * (k - 2));
    let (b2, b3) = (&b * 2u32, &b * 3u32);
    let mut try_s = |s: &BigUint| {
        let c = c0 * s.modpow(e, n) % n;
        oracle.conforming(&c)
    };
    let mut m = vec![(b2.clone(), &b3 - 1u32)];
    // 2a단계: s1 ≥ n/3B 중 첫 형식 일치 값
    let mut s = ceil_div(n, &b3);
    while !try_s(&s) {
        s += 1u32;
    }
    loop {
        // 3단계: 구간 좁히기
        let mut next = Vec::new();
        for (a, bb) in &m {
            let mut r = ceil_div(&(a * &s + 1u32 - &b3), n);
            let r_hi = (bb * &s - &b2) / n;
            while r <= r_hi {
                let lo = ceil_div(&(&b2 + &r * n), &s).max(a.clone());
                let hi = ((&b3 - 1u32 + &r * n) / &s).min(bb.clone());
                if lo <= hi {
                    next.push((lo, hi));
                }
                r += 1u32;
            }
        }
        m = merge(next);
        // 4단계: 구간이 한 점이 되면 끝
        if m.len() == 1 && m[0].0 == m[0].1 {
            return m[0].0.clone();
        }
        if m.len() > 1 {
            // 2b단계: 구간이 여럿이면 s 를 하나씩 키운다
            s += 1u32;
            while !try_s(&s) {
                s += 1u32;
            }
        } else {
            // 2c단계: 구간 하나 — r, s 를 영리하게 고른다
            let (a, bb) = m[0].clone();
            let mut r = ceil_div(&((&bb * &s - &b2) * 2u32), n);
            'search: loop {
                let mut si = ceil_div(&(&b2 + &r * n), &bb);
                let s_hi = ceil_div(&(&b3 + &r * n), &a);
                while si < s_hi {
                    if try_s(&si) {
                        s = si;
                        break 'search;
                    }
                    si += 1u32;
                }
                r += 1u32;
            }
        }
    }
}
