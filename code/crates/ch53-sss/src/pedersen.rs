//! Pedersen VSS: 두 다항식 f, r 로 E_j = g^(a_j) h^(b_j).
//! 커밋이 비밀에 대해 정보 이론적으로 감춘다.
use crate::field::{mul_mod, pow_mod, G, P, Q};
use crate::shamir::{split_with_poly, Share};
use crate::Rng;

/// 두 번째 생성원. 실전에서는 해시-투-그룹으로 만들어
/// log_g(h) 를 아무도 모르게 해야 한다. 여기서는 9 = 3^2.
pub const H: u64 = 9;

pub struct PedersenShare {
    pub s: Share,
    pub r: u64, // 은닉 다항식 r(x) 의 값
}

pub fn deal(
    secret: u64,
    t: usize,
    n: usize,
    rng: &mut Rng,
) -> (Vec<PedersenShare>, Vec<u64>) {
    let blind = rng.next_u64() % Q;
    let (fs, a) = split_with_poly(secret, t, n, rng);
    let (rs, b) = split_with_poly(blind, t, n, rng);
    let comms = a
        .iter()
        .zip(&b)
        .map(|(&aj, &bj)| mul_mod(pow_mod(G, aj, P), pow_mod(H, bj, P), P))
        .collect();
    let shares = fs
        .into_iter()
        .zip(rs)
        .map(|(s, r)| PedersenShare { s, r: r.y })
        .collect();
    (shares, comms)
}

/// g^y h^r == prod_j E_j^(x^j)
pub fn verify(ps: &PedersenShare, comms: &[u64]) -> bool {
    let lhs = mul_mod(pow_mod(G, ps.s.y, P), pow_mod(H, ps.r, P), P);
    let mut rhs = 1;
    let mut xj = 1u64;
    for &e in comms {
        rhs = mul_mod(rhs, pow_mod(e, xj, P), P);
        xj = mul_mod(xj, ps.s.x, Q);
    }
    lhs == rhs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shamir::combine;

    #[test]
    fn pedersen_roundtrip() {
        let mut rng = Rng(11);
        let (sh, cm) = deal(31337, 3, 5, &mut rng);
        assert!(sh.iter().all(|s| verify(s, &cm)));
        let fs: Vec<Share> = sh.iter().map(|p| p.s).collect();
        assert_eq!(combine(&fs[..3]), 31337);
        let mut bad = PedersenShare {
            s: sh[0].s,
            r: sh[0].r,
        };
        bad.r = (bad.r + 1) % Q;
        assert!(!verify(&bad, &cm));
    }
}
