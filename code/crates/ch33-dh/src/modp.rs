//! RFC 3526 그룹 14 (2048비트 MODP) DH, num-bigint 사용
use num_bigint::BigUint;
use num_traits::One;

const P14: &str = concat!(
    "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD1",
    "29024E088A67CC74020BBEA63B139B22514A08798E3404DD",
    "EF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245",
    "E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7ED",
    "EE386BFB5A899FA5AE9F24117C4B1FE649286651ECE45B3D",
    "C2007CB8A163BF0598DA48361C55D39A69163FA8FD24CF5F",
    "83655D23DCA3AD961C62F356208552BB9ED529077096966D",
    "670C354E4ABC9804F1746C08CA18217C32905E462E36CE3B",
    "E39E772C180E86039B2783A2EC07A28FB5C55DF06F4C52C9",
    "DE2BCBF6955817183995497CEA956AE515D2261898FA0510",
    "15728E5A8AACAA68FFFFFFFFFFFFFFFF",
);

pub fn p14() -> BigUint {
    BigUint::parse_bytes(P14.as_bytes(), 16).unwrap()
}

pub fn public(x: &BigUint) -> BigUint {
    BigUint::from(2u32).modpow(x, &p14())
}

pub fn shared(x: &BigUint, peer: &BigUint) -> Option<BigUint> {
    let p = p14();
    let one = BigUint::one();
    // 1 < y < p-1 범위 검사 (안전 소수라 이것으로
    // 위수 1, 2 원소가 걸러진다)
    if peer <= &one || peer >= &(&p - &one) {
        return None;
    }
    Some(peer.modpow(x, &p))
}

/// 페르마 검사 몇 번 (교육용)
pub fn probably_prime(n: &BigUint, bases: &[u32]) -> bool {
    let e = n - BigUint::one();
    bases
        .iter()
        .all(|&a| BigUint::from(a).modpow(&e, n).is_one())
}
