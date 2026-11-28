//! Rivest–Shamir–Wagner(1996) 타임락 퍼즐
use num_bigint::BigUint;
use num_traits::One;
use sha2::{Digest, Sha256};

pub struct Puzzle {
    pub n: BigUint,
    pub x: BigUint,
    pub t: u64,
    /// 메시지 XOR 키스트림(해답에서 유도)
    pub ct: Vec<u8>,
}

fn keystream(y: &BigUint, len: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut ctr = 0u32;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(y.to_bytes_be());
        h.update(ctr.to_be_bytes());
        out.extend_from_slice(&h.finalize());
        ctr += 1;
    }
    out.truncate(len);
    out
}

/// 출제자: φ(N) 을 알므로 e = 2^t mod φ 로 지름길 계산
pub fn create(
    p: &BigUint,
    q: &BigUint,
    x: &BigUint,
    t: u64,
    msg: &[u8],
) -> (Puzzle, BigUint) {
    let one = BigUint::one();
    let n = p * q;
    let phi = (p - &one) * (q - &one);
    let e = BigUint::from(2u32).modpow(&BigUint::from(t), &phi);
    let y = x.modpow(&e, &n);
    let ks = keystream(&y, msg.len());
    let ct = msg.iter().zip(ks).map(|(a, b)| a ^ b).collect();
    let pz = Puzzle {
        n,
        x: x.clone(),
        t,
        ct,
    };
    (pz, y)
}

/// 풀이자: 제곱을 t 번 순차적으로 반복할 수밖에 없다
pub fn solve(pz: &Puzzle) -> Vec<u8> {
    let mut y = pz.x.clone();
    for _ in 0..pz.t {
        y = &y * &y % &pz.n;
    }
    let ks = keystream(&y, pz.ct.len());
    pz.ct.iter().zip(ks).map(|(a, b)| a ^ b).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn primes() -> (BigUint, BigUint) {
        // 메르센 소수 2^127-1, 2^89-1 (학습용: 실전은 1024비트 이상)
        let one = BigUint::one();
        ((&one << 127usize) - &one, (&one << 89usize) - &one)
    }

    #[test]
    fn shortcut_equals_sequential() {
        let (p, q) = primes();
        let x = BigUint::from(5u32);
        let (pz, _) = create(&p, &q, &x, 20_000, b"open at 2030");
        assert_eq!(solve(&pz), b"open at 2030");
    }
}
