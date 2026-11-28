//! 66장: 같은 AEAD 작업을 세 생태계로 구현해 비교한다.
//! 공통 인터페이스 `Aead256`을 두고 구현을 갈아 끼운다.

pub mod impls;
pub mod sig;

/// 결과 형식: 암호문 ‖ 16바이트 태그 (세 구현 공통)
pub trait Aead256 {
    const NAME: &'static str;
    fn seal(k: &[u8; 32], n: &[u8; 12], aad: &[u8], pt: &[u8]) -> Vec<u8>;
    fn open(
        k: &[u8; 32],
        n: &[u8; 12],
        aad: &[u8],
        ct: &[u8],
    ) -> Option<Vec<u8>>;
}
