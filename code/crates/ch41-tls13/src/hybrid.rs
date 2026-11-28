//! X25519MLKEM768 하이브리드 키 공유(학습용 조립).
//! 클라이언트 공유 = ML-KEM 캡슐화 키(1184) || X25519(32)
//! 서버 공유 = ML-KEM 암호문(1088) || X25519(32)
//! 공유 비밀 = ML-KEM 비밀(32) || X25519 비밀(32)
use ml_kem::kem::{Decapsulate, Encapsulate};
use ml_kem::{Encoded, EncodedSizeUser, KemCore, MlKem768};
use rand_core::OsRng;
use x25519_dalek::{PublicKey, StaticSecret};

type Dk = <MlKem768 as KemCore>::DecapsulationKey;
type Ek = <MlKem768 as KemCore>::EncapsulationKey;

pub struct ClientState {
    dk: Dk,
    x: StaticSecret,
}

/// 클라이언트: ClientHello 의 key_share 를 만든다.
pub fn client_share() -> (ClientState, Vec<u8>) {
    let (dk, ek) = MlKem768::generate(&mut OsRng);
    let x = StaticSecret::random_from_rng(OsRng);
    let mut share = ek.as_bytes().to_vec();
    share.extend_from_slice(PublicKey::from(&x).as_bytes());
    (ClientState { dk, x }, share)
}

/// 서버: 클라이언트 공유를 받아 (서버 공유, 비밀)을 만든다.
pub fn server_respond(cs: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    if cs.len() != 1184 + 32 {
        return None;
    }
    let ek_bytes = Encoded::<Ek>::try_from(&cs[..1184]).ok()?;
    let ek = Ek::from_bytes(&ek_bytes);
    let (ct, k_pq) = ek.encapsulate(&mut OsRng).ok()?;
    let peer: [u8; 32] = cs[1184..].try_into().ok()?;
    let y = StaticSecret::random_from_rng(OsRng);
    let k_ec = y.diffie_hellman(&PublicKey::from(peer));
    if !k_ec.was_contributory() {
        return None; // 전부 0인 결과 거부
    }
    let mut share = ct.to_vec();
    share.extend_from_slice(PublicKey::from(&y).as_bytes());
    let ss = [k_pq.as_slice(), k_ec.as_bytes()].concat();
    Some((share, ss))
}

/// 클라이언트: 서버 공유로 같은 비밀을 복원한다.
pub fn client_finish(st: &ClientState, ss: &[u8]) -> Option<Vec<u8>> {
    if ss.len() != 1088 + 32 {
        return None;
    }
    let ct = ml_kem::Ciphertext::<MlKem768>::try_from(&ss[..1088]).ok()?;
    let k_pq = st.dk.decapsulate(&ct).ok()?;
    let peer: [u8; 32] = ss[1088..].try_into().ok()?;
    let k_ec = st.x.diffie_hellman(&PublicKey::from(peer));
    Some([k_pq.as_slice(), k_ec.as_bytes()].concat())
}
