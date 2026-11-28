//! 56C장: 동형 암호의 보안 — 장난감 실험실.
//! ring: 음순환 다항식 환 Z_q[x]/(x^N+1)
//! ckks: 계수 인코딩 장난감 CKKS(RLWE)
//! attack: IND-CPA^D 키 복구 공격과 잡음 홍수
//! estimate: Core-SVP 근사 보안 추정
pub mod attack;
pub mod ckks;
pub mod estimate;
pub mod ring;
