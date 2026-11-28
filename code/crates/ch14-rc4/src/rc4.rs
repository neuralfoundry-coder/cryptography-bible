//! RC4: KSA + PRGA

pub struct Rc4 {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    /// 키 스케줄링 알고리즘(KSA)
    pub fn new(key: &[u8]) -> Self {
        assert!(!key.is_empty() && key.len() <= 256);
        let mut s: [u8; 256] = core::array::from_fn(|i| i as u8);
        let mut j: u8 = 0;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }
        Rc4 { s, i: 0, j: 0 }
    }

    /// 의사난수 생성 알고리즘(PRGA): 한 바이트
    pub fn next_byte(&mut self) -> u8 {
        self.i = self.i.wrapping_add(1);
        self.j = self.j.wrapping_add(self.s[self.i as usize]);
        self.s.swap(self.i as usize, self.j as usize);
        let t =
            self.s[self.i as usize].wrapping_add(self.s[self.j as usize]);
        self.s[t as usize]
    }

    pub fn apply(&mut self, data: &mut [u8]) {
        for b in data.iter_mut() {
            *b ^= self.next_byte();
        }
    }

    /// RC4-drop[n]: 처음 n 바이트를 버린다.
    pub fn drop(&mut self, n: usize) {
        for _ in 0..n {
            self.next_byte();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ks(key: &[u8], off: usize, n: usize) -> Vec<u8> {
        let mut r = Rc4::new(key);
        r.drop(off);
        (0..n).map(|_| r.next_byte()).collect()
    }

    #[test]
    fn classic_vectors() {
        let mut m = *b"Plaintext";
        Rc4::new(b"Key").apply(&mut m);
        assert_eq!(
            m,
            [0xBB, 0xF3, 0x16, 0xE8, 0xD9, 0x40, 0xAF, 0x0A, 0xD3]
        );
        let mut m = *b"Attack at dawn";
        Rc4::new(b"Secret").apply(&mut m);
        assert_eq!(&m[..4], &[0x45, 0xA0, 0x1F, 0x64]);
    }

    #[test]
    fn rfc6229_40bit_key() {
        let key = [0x01, 0x02, 0x03, 0x04, 0x05];
        assert_eq!(
            ks(&key, 0, 16),
            [
                0xb2, 0x39, 0x63, 0x05, 0xf0, 0x3d, 0xc0, 0x27, 0xcc, 0xc3,
                0x52, 0x4a, 0x0a, 0x11, 0x18, 0xa8,
            ]
        );
    }
}
