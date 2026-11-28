//! ADFGVX: 6×6 폴리비오스 분할(치환) + 열 전치.
use crate::transpose::{columnar_decrypt, columnar_encrypt};

const LBL: &[u8; 6] = b"ADFGVX";

/// 36자(A–Z, 0–9) 정사각형 배열.
pub fn encrypt(square: &str, key: &str, m: &str) -> String {
    let sq = square.as_bytes();
    let mut frac = String::new();
    for b in m.bytes().filter(|b| b.is_ascii_alphanumeric()) {
        let b = b.to_ascii_uppercase();
        let i = sq.iter().position(|&s| s == b).unwrap();
        frac.push(LBL[i / 6] as char);
        frac.push(LBL[i % 6] as char);
    }
    columnar_encrypt(&frac, key)
}

pub fn decrypt(square: &str, key: &str, c: &str) -> String {
    let sq = square.as_bytes();
    let frac = columnar_decrypt(c, key);
    let ix = |b: u8| LBL.iter().position(|&l| l == b).unwrap();
    frac.as_bytes()
        .chunks(2)
        .map(|p| sq[ix(p[0]) * 6 + ix(p[1])] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const SQ: &str = "NA1C3H8TB2OME5WRPD4F6G7I9J0KLQSUVXYZ";

    #[test]
    fn fractionation_doubles_length() {
        let c = encrypt(SQ, "PRIVACY", "ATTACK AT 1200AM");
        assert_eq!(c.len(), 2 * 14);
        assert!(c.bytes().all(|b| LBL.contains(&b)));
    }

    #[test]
    fn roundtrip() {
        let c = encrypt(SQ, "PRIVACY", "ATTACKAT1200AM");
        assert_eq!(decrypt(SQ, "PRIVACY", &c), "ATTACKAT1200AM");
    }
}
