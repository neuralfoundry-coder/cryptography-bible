//! 56A장: 작은 N 의 장난감 CKKS (학습용, 안전하지 않음).
pub mod attack;
pub mod ckks;
pub mod encoding;
pub mod linalg;
pub mod ops;
pub mod ring;
#[cfg(test)]
mod tests;
