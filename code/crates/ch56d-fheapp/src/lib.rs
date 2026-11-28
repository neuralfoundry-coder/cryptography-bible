//! 56D장: 장난감 BFV 위의 FHE 응용
//! - ring: 환 Z_q[x]/(x^N+1) 연산과 난수
//! - bfv: 암호화·복호·덧셈·곱셈·키 전환
//! - batch: SIMD 슬롯 인코딩과 슬롯 합
//! - apps: 암호화된 내적, 단순 PIR
//! - polyeval: Horner 대 깊이 최적 평가
pub mod apps;
pub mod batch;
pub mod bfv;
pub mod polyeval;
pub mod ring;
