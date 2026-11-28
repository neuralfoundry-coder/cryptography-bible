//! 학습용 ECDSA(P-256). 논스 k 를 밖에서 받는다.
//! 실전에서는 절대 이렇게 하지 않는다(RFC 6979).
use p256::elliptic_curve::ops::Reduce;
use p256::elliptic_curve::point::AffineCoordinates;
use p256::elliptic_curve::Field;
use p256::{FieldBytes, ProjectivePoint, Scalar, U256};
use sha2::{Digest, Sha256};

/// 메시지 해시 z = H(m) mod n
pub fn hash_to_scalar(msg: &[u8]) -> Scalar {
    let h = Sha256::digest(msg);
    <Scalar as Reduce<U256>>::reduce_bytes(&h)
}

/// 점의 x 좌표를 mod n 으로 줄인 값
pub fn x_mod_n(p: &ProjectivePoint) -> Scalar {
    let x: FieldBytes = p.to_affine().x();
    <Scalar as Reduce<U256>>::reduce_bytes(&x)
}

/// (r, s) = (x(kG) mod n, k^-1 (z + r d) mod n)
pub fn sign_with_k(d: &Scalar, k: &Scalar, msg: &[u8]) -> (Scalar, Scalar) {
    let z = hash_to_scalar(msg);
    let r = x_mod_n(&(ProjectivePoint::GENERATOR * k));
    let k_inv = k.invert().unwrap();
    let s = k_inv * (z + r * d);
    (r, s)
}

/// 검증: x(u1 G + u2 Q) == r, u1 = z/s, u2 = r/s
pub fn verify(
    q: &ProjectivePoint,
    msg: &[u8],
    r: &Scalar,
    s: &Scalar,
) -> bool {
    if bool::from(r.is_zero()) || bool::from(s.is_zero()) {
        return false;
    }
    let z = hash_to_scalar(msg);
    let w = s.invert().unwrap();
    let pt = ProjectivePoint::GENERATOR * (z * w) + *q * (*r * w);
    x_mod_n(&pt) == *r
}
