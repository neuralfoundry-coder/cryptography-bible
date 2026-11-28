//! FROST 2라운드 서명 (RFC 9591 4–5절의 흐름).
use crate::hash::{h1, h2, h3, h4, h5};
use crate::shamir::lagrange;
use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT as G;
use curve25519_dalek::ristretto::RistrettoPoint;
use curve25519_dalek::scalar::Scalar;
use rand::{CryptoRng, RngCore};

/// 참가자의 장기 키 몫.
#[derive(Clone)]
pub struct KeyShare {
    pub id: u64,
    pub secret: Scalar,
    pub group_pk: RistrettoPoint,
}

/// 1라운드 비공개 논스 (한 번 쓰고 버린다).
pub struct Nonces {
    hiding: Scalar,
    binding: Scalar,
}

/// 1라운드 공개 커밋 (D_i, E_i).
#[derive(Clone, Copy)]
pub struct Commitment {
    pub id: u64,
    pub hiding: RistrettoPoint,
    pub binding: RistrettoPoint,
}

fn ser_id(id: u64) -> [u8; 32] {
    Scalar::from(id).to_bytes()
}
fn ser_pt(p: &RistrettoPoint) -> [u8; 32] {
    p.compress().to_bytes()
}

/// RFC 9591 4.1: 32바이트 난수와 비밀 몫을 함께 해시한다.
/// 난수 생성기가 약해도 비밀 몫이 엔트로피를 보탠다.
fn nonce_generate<R: RngCore + CryptoRng>(
    secret: &Scalar,
    rng: &mut R,
) -> Scalar {
    let mut rb = [0u8; 32];
    rng.fill_bytes(&mut rb);
    h3(&[&rb, &secret.to_bytes()])
}

/// 1라운드: 논스 두 개와 그 커밋.
pub fn commit<R: RngCore + CryptoRng>(
    ks: &KeyShare,
    rng: &mut R,
) -> (Nonces, Commitment) {
    let hiding = nonce_generate(&ks.secret, rng);
    let binding = nonce_generate(&ks.secret, rng);
    let c = Commitment {
        id: ks.id,
        hiding: hiding * G,
        binding: binding * G,
    };
    (Nonces { hiding, binding }, c)
}

/// 바인딩 계수 rho_i (RFC 9591 4.4). list 는 id 순 정렬.
pub fn binding_factors(
    pk: &RistrettoPoint,
    list: &[Commitment],
    msg: &[u8],
) -> Vec<(u64, Scalar)> {
    let mut enc = Vec::new();
    for c in list {
        enc.extend_from_slice(&ser_id(c.id));
        enc.extend_from_slice(&ser_pt(&c.hiding));
        enc.extend_from_slice(&ser_pt(&c.binding));
    }
    let mut prefix = ser_pt(pk).to_vec();
    prefix.extend_from_slice(&h4(msg));
    prefix.extend_from_slice(&h5(&enc));
    list.iter()
        .map(|c| (c.id, h1(&[&prefix, &ser_id(c.id)])))
        .collect()
}

/// 그룹 커밋 R = sum (D_i + rho_i E_i).
pub fn group_commitment(
    list: &[Commitment],
    rho: &[(u64, Scalar)],
) -> RistrettoPoint {
    list.iter()
        .zip(rho)
        .map(|(c, (_, r))| c.hiding + r * c.binding)
        .sum()
}

/// 챌린지 c = H2(R || PK || msg).
pub fn challenge(
    r: &RistrettoPoint,
    pk: &RistrettoPoint,
    msg: &[u8],
) -> Scalar {
    h2(&[&ser_pt(r), &ser_pt(pk), msg])
}

fn ids(list: &[Commitment]) -> Vec<u64> {
    list.iter().map(|c| c.id).collect()
}

fn rho_of(rho: &[(u64, Scalar)], id: u64) -> Scalar {
    rho.iter().find(|p| p.0 == id).expect("참가자 없음").1
}

/// 2라운드: z_i = d_i + e_i rho_i + lambda_i s_i c.
/// nonces 를 값으로 받아 소비하므로 재사용이 타입으로 막힌다.
pub fn sign(
    ks: &KeyShare,
    nonces: Nonces,
    list: &[Commitment],
    msg: &[u8],
) -> Scalar {
    let rho = binding_factors(&ks.group_pk, list, msg);
    let r = group_commitment(list, &rho);
    let c = challenge(&r, &ks.group_pk, msg);
    let lam = lagrange(ks.id, &ids(list));
    nonces.hiding
        + nonces.binding * rho_of(&rho, ks.id)
        + lam * ks.secret * c
}

/// 집계자가 서명 몫 하나를 검사한다 (RFC 9591 5.4).
pub fn verify_share(
    id: u64,
    pk_i: &RistrettoPoint,
    z_i: &Scalar,
    list: &[Commitment],
    group_pk: &RistrettoPoint,
    msg: &[u8],
) -> bool {
    let rho = binding_factors(group_pk, list, msg);
    let r = group_commitment(list, &rho);
    let c = challenge(&r, group_pk, msg);
    let me = list.iter().find(|x| x.id == id).unwrap();
    let r_i = me.hiding + rho_of(&rho, id) * me.binding;
    let lam = lagrange(id, &ids(list));
    z_i * G == r_i + (c * lam) * pk_i
}

/// 집계: 서명 (R, z = sum z_i).
pub fn aggregate(
    list: &[Commitment],
    zs: &[Scalar],
    group_pk: &RistrettoPoint,
    msg: &[u8],
) -> (RistrettoPoint, Scalar) {
    let rho = binding_factors(group_pk, list, msg);
    (group_commitment(list, &rho), zs.iter().sum())
}

/// 보통의 슈노르 검증: z G == R + c PK. 단일 서명과 구별 불가.
pub fn verify(
    pk: &RistrettoPoint,
    msg: &[u8],
    sig: &(RistrettoPoint, Scalar),
) -> bool {
    let c = challenge(&sig.0, pk, msg);
    sig.1 * G == sig.0 + c * pk
}
