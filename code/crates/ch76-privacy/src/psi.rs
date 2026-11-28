//! DH 기반 사설 집합 교집합(PSI), 반정직 모형.
//! 군: p = 2^61 - 1 의 제곱잉여 부분군(장난감 크기!).
//! 실전은 Ristretto255 / P-256 위 hash-to-curve.
use sha2::{Digest, Sha256};

pub const P: u64 = (1 << 61) - 1;

fn mul(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

pub fn pow(mut b: u64, mut e: u64) -> u64 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = mul(r, b);
        }
        b = mul(b, b);
        e >>= 1;
    }
    r
}

/// 원소를 군으로 해시: H(x)^2 mod p (제곱잉여).
pub fn hash_to_group(x: &str) -> u64 {
    let d = Sha256::digest(x.as_bytes());
    let mut v = u64::from_le_bytes(d[..8].try_into().unwrap());
    v = v % (P - 2) + 2;
    mul(v, v)
}

/// 한 당사자: 비밀 지수 k 를 가진다.
pub struct Party {
    k: u64,
}

impl Party {
    pub fn new(k: u64) -> Self {
        Party { k: k % (P - 1) | 1 }
    }
    /// 1라운드: 자기 원소를 H(x)^k 로 가린다.
    pub fn blind(&self, set: &[&str]) -> Vec<u64> {
        set.iter().map(|x| pow(hash_to_group(x), self.k)).collect()
    }
    /// 2라운드: 상대가 가린 값에 자기 지수를 한 번 더.
    pub fn reblind(&self, vals: &[u64]) -> Vec<u64> {
        vals.iter().map(|&v| pow(v, self.k)).collect()
    }
}

/// 앨리스 관점의 프로토콜 전체. 교집합 원소를 돌려준다.
pub fn psi<'a>(
    alice: &Party,
    a_set: &[&'a str],
    bob: &Party,
    b_set: &[&str],
) -> Vec<&'a str> {
    // A -> B : H(a)^alpha
    let a1 = alice.blind(a_set);
    // B -> A : (H(a)^alpha)^beta (순서 유지), H(b)^beta
    let a2 = bob.reblind(&a1);
    let b1 = bob.blind(b_set);
    // A : (H(b)^beta)^alpha 를 계산해 비교
    let b2 = alice.reblind(&b1);
    a_set
        .iter()
        .zip(a2)
        .filter(|(_, v)| b2.contains(v))
        .map(|(x, _)| *x)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exponents_commute() {
        let h = hash_to_group("alice@example.com");
        let (a, b) = (123_456_789, 987_654_321);
        assert_eq!(pow(pow(h, a), b), pow(pow(h, b), a));
    }

    #[test]
    fn intersection() {
        let a = ["kim", "lee", "park", "choi"];
        let b = ["park", "jung", "kim", "kang"];
        let r = psi(&Party::new(0xA1CE), &a, &Party::new(0xB0B), &b);
        assert_eq!(r, vec!["kim", "park"]);
    }

    #[test]
    fn blinded_values_hide_items() {
        let a = Party::new(77);
        let b = Party::new(91);
        // 같은 원소라도 지수가 다르면 다른 값
        assert_ne!(a.blind(&["x"]), b.blind(&["x"]));
    }
}
