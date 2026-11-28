//! WireGuard 풍 핸드셰이크: Noise_IKpsk2 와 카운터.
use snow::Builder;

pub const IKPSK2: &str = "Noise_IKpsk2_25519_ChaChaPoly_BLAKE2s";

/// WireGuard 식 재전송 창(비트맵, 폭 64).
pub struct ReplayWindow {
    top: u64,
    bits: u64,
}

impl ReplayWindow {
    pub fn new() -> Self {
        Self { top: 0, bits: 0 }
    }

    /// 처음 보는 카운터면 true 를 반환하고 기록한다.
    pub fn accept(&mut self, c: u64) -> bool {
        if c > self.top {
            let shift = c - self.top;
            self.bits = if shift >= 64 { 0 } else { self.bits << shift };
            self.bits |= 1;
            self.top = c;
            return true;
        }
        let off = self.top - c;
        if off >= 64 || self.bits & (1 << off) != 0 {
            return false;
        }
        self.bits |= 1 << off;
        true
    }
}

impl Default for ReplayWindow {
    fn default() -> Self {
        Self::new()
    }
}

/// psk 를 섞은 IK 핸드셰이크. psk 가 다르면 실패한다.
pub fn ikpsk2(psk_i: &[u8; 32], psk_r: &[u8; 32]) -> bool {
    let b = Builder::new(IKPSK2.parse().unwrap());
    let ik = b.generate_keypair().unwrap();
    let rk = Builder::new(IKPSK2.parse().unwrap())
        .generate_keypair()
        .unwrap();
    let mut i = Builder::new(IKPSK2.parse().unwrap())
        .local_private_key(&ik.private)
        .remote_public_key(&rk.public)
        .psk(2, psk_i)
        .build_initiator()
        .unwrap();
    let mut r = Builder::new(IKPSK2.parse().unwrap())
        .local_private_key(&rk.private)
        .psk(2, psk_r)
        .build_responder()
        .unwrap();
    let mut w = [0u8; 256];
    let mut o = [0u8; 256];
    let n = i.write_message(&[], &mut w).unwrap();
    if r.read_message(&w[..n], &mut o).is_err() {
        return false;
    }
    let n = r.write_message(&[], &mut w).unwrap();
    // psk 불일치는 두 번째 메시지에서 드러난다
    i.read_message(&w[..n], &mut o).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn psk_must_match() {
        assert!(ikpsk2(&[7; 32], &[7; 32]));
        assert!(!ikpsk2(&[7; 32], &[8; 32]));
    }

    #[test]
    fn replay_window() {
        let mut w = ReplayWindow::new();
        assert!(w.accept(1));
        assert!(w.accept(3));
        assert!(w.accept(2)); // 순서 바뀜은 허용
        assert!(!w.accept(3)); // 재전송 거부
        assert!(w.accept(100));
        assert!(!w.accept(30)); // 창 밖은 거부
        assert!(w.accept(99));
    }
}
