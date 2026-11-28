//! 학습용 디피-헬먼 (64비트 소수, 안전하지 않음).

/// 2^64 - 59 는 64비트 최대 소수다.
pub const P: u64 = 0xffff_ffff_ffff_ffc5;
pub const G: u64 = 5;

pub fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// 제곱-곱셈(square-and-multiply) 거듭제곱.
pub fn pow_mod(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

/// 비밀 a 로 공개값 g^a mod p 를 만든다.
pub fn public(a: u64) -> u64 {
    pow_mod(G, a, P)
}

/// 상대 공개값 B 와 내 비밀 a 로 공유 비밀 B^a.
pub fn shared(their_pub: u64, mine: u64) -> u64 {
    pow_mod(their_pub, mine, P)
}

/// 무차별 이산로그: 작은 지수만 가능.
pub fn brute_dlog(y: u64, g: u64, p: u64, limit: u64) -> Option<u64> {
    let mut x = 1u64;
    for e in 0..limit {
        if x == y {
            return Some(e);
        }
        x = mul_mod(x, g, p);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alice_and_bob_agree() {
        let (a, b) = (0x1234_5678_9abc, 0x0fed_cba9_8765);
        let (ga, gb) = (public(a), public(b));
        assert_eq!(shared(gb, a), shared(ga, b));
        assert_ne!(ga, gb);
    }

    #[test]
    fn fermat_holds() {
        assert_eq!(pow_mod(G, P - 1, P), 1);
    }

    #[test]
    fn small_secret_is_found() {
        // 비밀이 작으면 이산로그를 바로 찾는다
        let y = public(77_777);
        assert_eq!(brute_dlog(y, G, P, 100_000), Some(77_777));
    }

    #[test]
    fn mitm_breaks_unauthenticated_dh() {
        // 맬로리가 양쪽에 자기 공개값을 끼워 넣는다
        let (a, b, m) = (1111, 2222, 3333);
        let gm = public(m);
        let k_alice = shared(gm, a);
        let k_bob = shared(gm, b);
        assert_eq!(k_alice, shared(public(a), m));
        assert_eq!(k_bob, shared(public(b), m));
        assert_ne!(k_alice, k_bob);
    }
}
