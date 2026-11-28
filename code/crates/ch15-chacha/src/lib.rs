//! 15장: Salsa20, ChaCha20, XChaCha20 학습용 구현.
//! 실전에서는 RustCrypto `chacha20` 크레이트를 쓴다.

pub mod chacha;
pub mod salsa;
pub mod xchacha;

#[cfg(test)]
mod tests;
