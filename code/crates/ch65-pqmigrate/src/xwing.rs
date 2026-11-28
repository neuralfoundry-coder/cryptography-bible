//! X-Wing: ML-KEM-768 + X25519 하이브리드 KEM.
use kem::Decapsulate;
use ml_kem::{
    Ciphertext, EncapsulateDeterministic, EncodedSizeUser, KemCore,
    MlKem768, B32,
};
use rand_core::{OsRng, RngCore};
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::{Digest, Sha3_256, Shake256};
use x25519_dalek::{PublicKey, StaticSecret};

type Ek = <MlKem768 as KemCore>::EncapsulationKey;
type Dk = <MlKem768 as KemCore>::DecapsulationKey;

pub const PK_LEN: usize = 1216;
pub const CT_LEN: usize = 1120;
/// 레이블 "\./" + "/^\" (6바이트)
pub const LABEL: &[u8; 6] = b"\\.//^\\";

/// 확장된 비밀 키 (캐시 가능)
pub struct Expanded {
    dk_m: Dk,
    sk_x: StaticSecret,
    pub pk: [u8; PK_LEN],
}

/// 32바이트 시드를 SHAKE256으로 96바이트로 늘려 두 키를 만든다.
pub fn expand(seed: &[u8; 32]) -> Expanded {
    let mut x = [0u8; 96];
    let mut h = Shake256::default();
    h.update(seed);
    h.finalize_xof().read(&mut x);
    let d = B32::from(<[u8; 32]>::try_from(&x[0..32]).unwrap());
    let z = B32::from(<[u8; 32]>::try_from(&x[32..64]).unwrap());
    let (dk_m, ek_m) = MlKem768::generate_deterministic(&d, &z);
    let sk_x =
        StaticSecret::from(<[u8; 32]>::try_from(&x[64..96]).unwrap());
    let pk_x = PublicKey::from(&sk_x);
    let mut pk = [0u8; PK_LEN];
    pk[..1184].copy_from_slice(&ek_m.as_bytes());
    pk[1184..].copy_from_slice(pk_x.as_bytes());
    Expanded { dk_m, sk_x, pk }
}

/// 결합기: SHA3-256(ss_M ‖ ss_X ‖ ct_X ‖ pk_X ‖ 레이블)
pub fn combiner(
    ss_m: &[u8],
    ss_x: &[u8],
    ct_x: &[u8],
    pk_x: &[u8],
) -> [u8; 32] {
    let mut h = Sha3_256::new();
    Digest::update(&mut h, ss_m);
    Digest::update(&mut h, ss_x);
    Digest::update(&mut h, ct_x);
    Digest::update(&mut h, pk_x);
    Digest::update(&mut h, LABEL);
    h.finalize().into()
}

/// 결정적 캡슐화 (테스트 벡터용). eseed는 64바이트.
pub fn encaps_derand(
    pk: &[u8; PK_LEN],
    eseed: &[u8; 64],
) -> ([u8; 32], [u8; CT_LEN]) {
    let enc = ml_kem::Encoded::<Ek>::try_from(&pk[..1184]).unwrap();
    let ek_m = Ek::from_bytes(&enc);
    let pk_x: [u8; 32] = pk[1184..].try_into().unwrap();
    let ek_x =
        StaticSecret::from(<[u8; 32]>::try_from(&eseed[32..]).unwrap());
    let ct_x = PublicKey::from(&ek_x);
    let ss_x = ek_x.diffie_hellman(&PublicKey::from(pk_x));
    let m = B32::from(<[u8; 32]>::try_from(&eseed[..32]).unwrap());
    let (ct_m, ss_m) = ek_m.encapsulate_deterministic(&m).unwrap();
    let ss = combiner(&ss_m, ss_x.as_bytes(), ct_x.as_bytes(), &pk_x);
    let mut ct = [0u8; CT_LEN];
    ct[..1088].copy_from_slice(&ct_m);
    ct[1088..].copy_from_slice(ct_x.as_bytes());
    (ss, ct)
}

/// 무작위 캡슐화
pub fn encaps(pk: &[u8; PK_LEN]) -> ([u8; 32], [u8; CT_LEN]) {
    let mut eseed = [0u8; 64];
    OsRng.fill_bytes(&mut eseed);
    encaps_derand(pk, &eseed)
}

/// 역캡슐화
pub fn decaps(ct: &[u8; CT_LEN], k: &Expanded) -> [u8; 32] {
    let ct_m = Ciphertext::<MlKem768>::try_from(&ct[..1088]).unwrap();
    let ct_x: [u8; 32] = ct[1088..].try_into().unwrap();
    let ss_m = k.dk_m.decapsulate(&ct_m).unwrap();
    let ss_x = k.sk_x.diffie_hellman(&PublicKey::from(ct_x));
    combiner(&ss_m, ss_x.as_bytes(), &ct_x, &k.pk[1184..])
}

/// 키 생성: 비밀 키는 32바이트 시드 그 자체다.
pub fn keygen() -> ([u8; 32], Expanded) {
    let mut seed = [0u8; 32];
    OsRng.fill_bytes(&mut seed);
    let e = expand(&seed);
    (seed, e)
}
