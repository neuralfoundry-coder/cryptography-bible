//! ML-KEM-768 = K-PKE + 후지사키–오카모토 변환 (FIPS 203 6절)
use crate::kpke;
use crate::sample::{g, h, j};

/// dk = dk_pke || ek || H(ek) || z  (2400 바이트)
pub fn keygen(d: &[u8; 32], z: &[u8; 32]) -> (Vec<u8>, Vec<u8>) {
    let (ek, dk_pke) = kpke::keygen(d);
    let mut dk = dk_pke;
    dk.extend_from_slice(&ek);
    dk.extend_from_slice(&h(&ek));
    dk.extend_from_slice(z);
    (ek, dk)
}

/// 반환: (공유 비밀 K, 암호문 c)
pub fn encaps(ek: &[u8], m: &[u8; 32]) -> ([u8; 32], Vec<u8>) {
    let mut x = m.to_vec();
    x.extend_from_slice(&h(ek));
    let (k, r) = g(&x);
    (k, kpke::encrypt(ek, m, &r))
}

pub fn decaps(dk: &[u8], c: &[u8]) -> [u8; 32] {
    let (dk_pke, rest) = dk.split_at(1152);
    let (ek, rest) = rest.split_at(kpke::EK_LEN);
    let (hek, z) = rest.split_at(32);
    let m2 = kpke::decrypt(dk_pke, c);
    let mut x = m2.to_vec();
    x.extend_from_slice(hek);
    let (k2, r2) = g(&x);
    let k_bar = j(z, c); // 거부용 의사난수 키
                         // 재암호화 검사. 학습용! 실전은 상수 시간 비교·선택
    let c2 = kpke::encrypt(ek, &m2, &r2);
    if c2 == c {
        k2
    } else {
        k_bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kem_roundtrip_and_implicit_reject() {
        let (ek, dk) = keygen(&[3u8; 32], &[4u8; 32]);
        assert_eq!(dk.len(), 2400);
        let (k, mut c) = encaps(&ek, &[5u8; 32]);
        assert_eq!(decaps(&dk, &c), k);
        c[100] ^= 1; // 암호문 1비트 변조
        let k_rej = decaps(&dk, &c);
        assert_ne!(k_rej, k);
        assert_eq!(k_rej, j(&[4u8; 32], &c)); // 오류 대신 J(z, c)
    }
}
