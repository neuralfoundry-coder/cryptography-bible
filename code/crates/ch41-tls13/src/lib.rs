//! 41장: TLS 1.3 키 스케줄과 레코드 보호.
pub mod hybrid;
pub mod real;
pub mod record;
pub mod schedule;
pub mod vectors;

/// 헥스 문자열을 바이트로 바꾼다(테스트 편의용).
pub fn unhex(s: &str) -> Vec<u8> {
    hex::decode(s).expect("올바른 헥스")
}

#[cfg(test)]
mod tests;
