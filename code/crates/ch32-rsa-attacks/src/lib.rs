//! 32장: RSA 공격 시연 (학습용 — 작은 키, 의도적 취약 구성)
pub mod bleichenbacher;
pub mod common_modulus;
pub mod factor;
pub mod fault;
pub mod hastad;
pub mod keys;
pub mod wiener;

#[cfg(test)]
mod tests;
