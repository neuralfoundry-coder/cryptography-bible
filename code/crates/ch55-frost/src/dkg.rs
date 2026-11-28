//! Pedersen DKG (Feldman VSS 를 n 명이 동시에) + 지식 증명.
//! 신뢰 딜러 없이 그룹 키 PK = (sum a_{i,0}) G 를 만든다.
use crate::shamir::eval;
use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT as G;
use curve25519_dalek::ristretto::RistrettoPoint;
use curve25519_dalek::scalar::Scalar;
use rand::{CryptoRng, RngCore};
use sha2::{Digest, Sha512};

/// 1라운드 방송: 계수 커밋 C_k = a_k G 와 a_0 의 슈노르 증명.
#[derive(Clone)]
pub struct Round1 {
    pub id: u64,
    pub commits: Vec<RistrettoPoint>,
    pub pok: (RistrettoPoint, Scalar),
}

/// 참가자 한 명의 비공개 상태.
pub struct Dealer {
    pub id: u64,
    coeffs: Vec<Scalar>,
}

fn pok_challenge(
    id: u64,
    a0g: &RistrettoPoint,
    r: &RistrettoPoint,
) -> Scalar {
    let mut d = Sha512::new();
    d.update(b"toy-dkg-pok");
    d.update(id.to_le_bytes());
    d.update(a0g.compress().as_bytes());
    d.update(r.compress().as_bytes());
    Scalar::from_bytes_mod_order_wide(&d.finalize().into())
}

impl Dealer {
    /// 무작위 t-1 차 다항식을 고르고 1라운드 메시지를 만든다.
    pub fn new<R: RngCore + CryptoRng>(
        id: u64,
        t: usize,
        rng: &mut R,
    ) -> (Dealer, Round1) {
        let coeffs: Vec<Scalar> =
            (0..t).map(|_| Scalar::random(rng)).collect();
        let commits: Vec<_> = coeffs.iter().map(|a| a * G).collect();
        // a_0 를 안다는 증명: 악성 키 공격(rogue key) 방지.
        let k = Scalar::random(rng);
        let r = k * G;
        let c = pok_challenge(id, &commits[0], &r);
        let pok = (r, k + c * coeffs[0]);
        (Dealer { id, coeffs }, Round1 { id, commits, pok })
    }

    /// 2라운드: 참가자 j 에게 비밀 채널로 보낼 f_i(j).
    pub fn share_for(&self, j: u64) -> Scalar {
        eval(&self.coeffs, Scalar::from(j))
    }
}

/// 방송된 지식 증명 확인: z G == R + c C_0.
pub fn verify_pok(m: &Round1) -> bool {
    let (r, z) = m.pok;
    let c = pok_challenge(m.id, &m.commits[0], &r);
    z * G == r + c * m.commits[0]
}

/// Feldman 검사: f_i(j) G == sum_k j^k C_{i,k}.
pub fn verify_share(m: &Round1, j: u64, share: &Scalar) -> bool {
    let x = Scalar::from(j);
    let mut pw = Scalar::ONE;
    let mut acc = RistrettoPoint::default();
    for c in &m.commits {
        acc += pw * c;
        pw *= x;
    }
    share * G == acc
}

/// 모든 몫을 더해 최종 비밀 몫 s_j 와 그룹 키 PK 를 얻는다.
pub fn finish(
    all: &[Round1],
    received: &[Scalar],
) -> (Scalar, RistrettoPoint) {
    let s: Scalar = received.iter().sum();
    let pk = all.iter().map(|m| m.commits[0]).sum();
    (s, pk)
}

/// 누구나 계산 가능한 참가자 j 의 공개 검증 몫 PK_j = s_j G.
pub fn public_share(all: &[Round1], j: u64) -> RistrettoPoint {
    let x = Scalar::from(j);
    all.iter()
        .map(|m| {
            let mut pw = Scalar::ONE;
            let mut acc = RistrettoPoint::default();
            for c in &m.commits {
                acc += pw * c;
                pw *= x;
            }
            acc
        })
        .sum()
}
