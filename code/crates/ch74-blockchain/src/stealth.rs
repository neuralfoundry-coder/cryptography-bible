//! 이중 키 스텔스 주소(ERC-5564 / 모네로 방식의 단순화).
use k256::elliptic_curve::ops::Reduce;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::{ProjectivePoint, Scalar, U256};
use rand_core::OsRng;
use sha3::{Digest, Keccak256};

/// 수신자의 메타 주소: 지출 공개키 S, 열람 공개키 V.
pub struct MetaAddress {
    pub spend: ProjectivePoint,
    pub view: ProjectivePoint,
}

pub struct Recipient {
    spend: Scalar,
    view: Scalar,
}

/// 공유 비밀 점을 스칼라로 해시: h = H(P) mod n.
fn hash_point(p: &ProjectivePoint) -> Scalar {
    let e = p.to_affine().to_encoded_point(true);
    let h = Keccak256::digest(e.as_bytes());
    <Scalar as Reduce<U256>>::reduce_bytes(&h)
}

impl Recipient {
    pub fn new() -> Self {
        Recipient {
            spend: Scalar::generate_vartime(&mut OsRng),
            view: Scalar::generate_vartime(&mut OsRng),
        }
    }
    pub fn meta(&self) -> MetaAddress {
        MetaAddress {
            spend: ProjectivePoint::GENERATOR * self.spend,
            view: ProjectivePoint::GENERATOR * self.view,
        }
    }
    /// 열람 키만으로 내 것인지 판별(지출 키 불필요).
    pub fn scan(&self, eph: &ProjectivePoint, p: &ProjectivePoint) -> bool {
        let h = hash_point(&(*eph * self.view));
        self.meta().spend + ProjectivePoint::GENERATOR * h == *p
    }
    /// 스텔스 주소의 개인키 p = s + H(v R).
    pub fn derive_key(&self, eph: &ProjectivePoint) -> Scalar {
        self.spend + hash_point(&(*eph * self.view))
    }
}

impl Default for Recipient {
    fn default() -> Self {
        Self::new()
    }
}

/// 송신자: 임시 키 r 로 (R = rG, P = S + H(rV)G) 를 만든다.
pub fn send(m: &MetaAddress) -> (ProjectivePoint, ProjectivePoint) {
    let r = Scalar::generate_vartime(&mut OsRng);
    let eph = ProjectivePoint::GENERATOR * r;
    let h = hash_point(&(m.view * r));
    (eph, m.spend + ProjectivePoint::GENERATOR * h)
}
