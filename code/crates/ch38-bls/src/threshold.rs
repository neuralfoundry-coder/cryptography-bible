//! 2-of-3 문턱 BLS: 샤미르 분산 + 라그랑주 결합.
use crate::bls::sign;
use bls12_381::{G2Affine, G2Projective, Scalar};
use ff::Field;
use group::Curve;

/// f(x) = s + a1·x 를 x = 1, 2, 3 에서 평가한 몫
pub fn share(secret: &Scalar, a1: &Scalar) -> Vec<(u64, Scalar)> {
    (1..=3u64)
        .map(|i| (i, *secret + *a1 * Scalar::from(i)))
        .collect()
}

/// x = 0 에서의 라그랑주 계수 λ_i = Π x_j / (x_j - x_i)
fn lagrange(ids: &[u64], i: u64) -> Scalar {
    ids.iter()
        .filter(|&&j| j != i)
        .fold(Scalar::ONE, |acc, &j| {
            let num = Scalar::from(j);
            let den = Scalar::from(j) - Scalar::from(i);
            acc * num * den.invert().unwrap()
        })
}

/// 부분 서명 σ_i = sk_i · H(m) 들을 결합한다.
pub fn combine(parts: &[(u64, G2Affine)]) -> G2Affine {
    let ids: Vec<u64> = parts.iter().map(|p| p.0).collect();
    parts
        .iter()
        .fold(G2Projective::identity(), |acc, (i, s)| {
            acc + *s * lagrange(&ids, *i)
        })
        .to_affine()
}

pub fn partial(
    shares: &[(u64, Scalar)],
    i: u64,
    m: &[u8],
) -> (u64, G2Affine) {
    let sk_i = shares.iter().find(|s| s.0 == i).unwrap().1;
    (i, sign(&sk_i, m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bls::{public_key, verify};

    #[test]
    fn any_two_of_three() {
        let sk = Scalar::from(2024u64);
        let pk = public_key(&sk);
        let shares = share(&sk, &Scalar::from(77u64));
        let m = b"drand round 1";
        let a = combine(&[partial(&shares, 1, m), partial(&shares, 2, m)]);
        let b = combine(&[partial(&shares, 2, m), partial(&shares, 3, m)]);
        assert!(verify(&pk, m, &a));
        // 누가 참여했든 같은 서명: 유일성
        assert_eq!(a, b);
        assert_eq!(a, sign(&sk, m));
    }
}
