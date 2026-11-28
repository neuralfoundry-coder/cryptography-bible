//! 피아트–샤미르 전사본: 지금까지 흡수한 모든 것을
//! 해시해 도전값을 만든다.
use crate::field::F;
use sha2::{Digest, Sha256};

pub struct Transcript {
    state: [u8; 32],
}

impl Transcript {
    pub fn new(label: &[u8]) -> Self {
        Transcript {
            state: Sha256::digest(label).into(),
        }
    }
    pub fn absorb(&mut self, data: &[u8]) {
        let mut h = Sha256::new();
        h.update(self.state);
        h.update(data);
        self.state = h.finalize().into();
    }
    pub fn challenge_u64(&mut self) -> u64 {
        self.absorb(b"challenge");
        u64::from_le_bytes(self.state[..8].try_into().unwrap())
    }
    pub fn challenge_field(&mut self) -> F {
        F::new(self.challenge_u64())
    }
}
