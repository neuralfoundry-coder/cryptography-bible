//! Feldman VSS: 계수 커밋 C_j = g^(a_j) mod p 로 몫을 검증.
use crate::field::{mul_mod, pow_mod, G, P, Q};
use crate::shamir::{split_with_poly, Share};
use crate::Rng;

/// 딜러가 공개 게시판에 올리는 커밋 벡터.
pub fn commit(coeffs: &[u64]) -> Vec<u64> {
    coeffs.iter().map(|&a| pow_mod(G, a, P)).collect()
}

/// 분산 + 커밋.
pub fn deal(
    secret: u64,
    t: usize,
    n: usize,
    rng: &mut Rng,
) -> (Vec<Share>, Vec<u64>) {
    let (shares, coeffs) = split_with_poly(secret, t, n, rng);
    (shares, commit(&coeffs))
}

/// 검증식: g^y == prod_j C_j^(x^j).  지수는 mod q.
pub fn verify(share: &Share, comms: &[u64]) -> bool {
    let lhs = pow_mod(G, share.y, P);
    let mut rhs = 1;
    let mut xj = 1u64; // x^j mod q
    for &c in comms {
        rhs = mul_mod(rhs, pow_mod(c, xj, P), P);
        xj = mul_mod(xj, share.x, Q);
    }
    lhs == rhs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shamir::combine;

    #[test]
    fn honest_shares_verify() {
        let mut rng = Rng(2024);
        let (sh, cm) = deal(777, 3, 5, &mut rng);
        assert!(sh.iter().all(|s| verify(s, &cm)));
        assert_eq!(combine(&sh[2..5]), 777);
        // C_0 = g^s : 비밀의 '지수 형태'가 공개된다.
        assert_eq!(cm[0], pow_mod(G, 777, P));
    }

    #[test]
    fn cheating_dealer_is_caught() {
        let mut rng = Rng(9);
        let (mut sh, cm) = deal(5, 2, 4, &mut rng);
        sh[1].y = (sh[1].y + 1) % Q; // 몫 하나를 조작
        assert!(verify(&sh[0], &cm));
        assert!(!verify(&sh[1], &cm));
    }

    #[test]
    fn generator_has_order_q() {
        assert_eq!(pow_mod(G, Q, P), 1);
        assert_ne!(pow_mod(G, 2, P), 1);
    }
}
