//! 9장: 전치 암호와 혼합 암호 (학습용 구현).
pub mod adfgvx;
pub mod hill;
pub mod playfair;
pub mod transpose;

/// 대문자 A–Z 만 남긴다.
pub fn letters(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
