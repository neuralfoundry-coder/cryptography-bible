//! 16장: 블록 암호 설계 원리 실습.
//! 페이스텔, 토이 SPN, AES-128 키 스케줄.

pub mod aes_ks;
pub mod feistel;
pub mod spn;

#[cfg(test)]
mod tests;
