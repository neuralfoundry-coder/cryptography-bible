//! 실전: RustCrypto ml-kem 크레이트 사용과 교차 검증
use ml_kem::kem::{Decapsulate, Encapsulate};
use ml_kem::{EncodedSizeUser, KemCore, MlKem768};
use rand_core::OsRng;

/// 무작위 키 쌍으로 한 번의 키 합의. 성공하면 공유 비밀을 반환
pub fn handshake() -> [u8; 32] {
    let (dk, ek) = MlKem768::generate(&mut OsRng);
    // 직렬화된 공개키를 상대에게 보냈다고 가정
    let ek_bytes = ek.as_bytes();
    let ek2 =
        <MlKem768 as KemCore>::EncapsulationKey::from_bytes(&ek_bytes);
    let (ct, k_send) = ek2.encapsulate(&mut OsRng).unwrap();
    let k_recv = dk.decapsulate(&ct).unwrap();
    assert_eq!(k_send, k_recv);
    k_send.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kem;
    use ml_kem::{EncapsulateDeterministic, B32};

    #[test]
    fn random_handshake() {
        assert_ne!(handshake(), handshake());
    }

    /// 우리 구현과 크레이트가 같은 (d, z, m) 에서
    /// 바이트 단위로 같은 ek, dk, c, K 를 내는지 확인
    #[test]
    fn differential_against_crate() {
        for seed in 0u8..4 {
            let d = [seed; 32];
            let z = [seed ^ 0x5a; 32];
            let m = [seed.wrapping_mul(29) ^ 0xc3; 32];
            let (ek, dk) = kem::keygen(&d, &z);
            let (dk_c, ek_c) = MlKem768::generate_deterministic(
                &B32::from(d),
                &B32::from(z),
            );
            assert_eq!(ek.as_slice(), ek_c.as_bytes().as_slice());
            assert_eq!(dk.as_slice(), dk_c.as_bytes().as_slice());
            let (k, c) = kem::encaps(&ek, &m);
            let (c_c, k_c) =
                ek_c.encapsulate_deterministic(&B32::from(m)).unwrap();
            assert_eq!(c.as_slice(), c_c.as_slice());
            assert_eq!(k.as_slice(), k_c.as_slice());
            // 변조된 암호문의 암묵적 거부 값도 일치해야 한다
            let mut bad = c_c.clone();
            bad[0] ^= 0x80;
            let k_bad = dk_c.decapsulate(&bad).unwrap();
            assert_eq!(kem::decaps(&dk, &bad).as_slice(), k_bad.as_slice());
        }
    }
}
