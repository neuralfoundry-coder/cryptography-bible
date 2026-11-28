//! 56장: 동형 암호 학습용 구현.
//! - paillier: 덧셈 동형 공개키 암호
//! - bfv: 작은 매개변수 RLWE 기반 BFV (덧셈·곱셈·잡음 측정)
pub mod bfv;
pub mod paillier;
pub mod poly;
