//! 학습용 SHA-256 (FIPS 180-4 6.2절).
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1,
    0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
    0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// 초기값: 처음 8개 소수의 제곱근 소수부 32비트.
pub const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
    0x1f83d9ab, 0x5be0cd19,
];

fn big_s0(x: u32) -> u32 {
    x.rotate_right(2) ^ x.rotate_right(13) ^ x.rotate_right(22)
}
fn big_s1(x: u32) -> u32 {
    x.rotate_right(6) ^ x.rotate_right(11) ^ x.rotate_right(25)
}
fn small_s0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}
fn small_s1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}
fn ch(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (!x & z)
}
fn maj(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (x & z) ^ (y & z)
}

/// 압축 함수: 상태 h 에 64바이트 블록 하나를 흡수.
pub fn compress(h: &mut [u32; 8], block: &[u8; 64]) {
    // 메시지 스케줄 W[0..64]
    let mut w = [0u32; 64];
    for t in 0..16 {
        let b = &block[4 * t..4 * t + 4];
        w[t] = u32::from_be_bytes(b.try_into().unwrap());
    }
    for t in 16..64 {
        w[t] = small_s1(w[t - 2])
            .wrapping_add(w[t - 7])
            .wrapping_add(small_s0(w[t - 15]))
            .wrapping_add(w[t - 16]);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for t in 0..64 {
        let t1 = hh
            .wrapping_add(big_s1(e))
            .wrapping_add(ch(e, f, g))
            .wrapping_add(K[t])
            .wrapping_add(w[t]);
        let t2 = big_s0(a).wrapping_add(maj(a, b, c));
        hh = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    // 데이비스-마이어 피드포워드
    for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
        *x = x.wrapping_add(y);
    }
}

/// 메시지 길이 len(바이트)에 대한 MD 강화 패딩.
pub fn padding(len: u64) -> Vec<u8> {
    let mut p = vec![0x80u8];
    while (len as usize + p.len()) % 64 != 56 {
        p.push(0);
    }
    p.extend_from_slice(&(len * 8).to_be_bytes());
    p
}

/// 스트리밍 해시 상태.
#[derive(Clone)]
pub struct Sha256 {
    h: [u32; 8],
    buf: Vec<u8>,
    len: u64, // 지금까지 흡수한 바이트 수
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Self::from_state(H0, 0)
    }

    /// 임의의 체인 값과 처리 길이에서 시작한다.
    /// 길이 확장 공격이 바로 이 함수를 쓴다.
    pub fn from_state(h: [u32; 8], len: u64) -> Self {
        assert!(len % 64 == 0);
        Sha256 {
            h,
            buf: Vec::new(),
            len,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.len += data.len() as u64;
        self.buf.extend_from_slice(data);
        let full = self.buf.len() / 64 * 64;
        for blk in self.buf[..full].chunks_exact(64) {
            compress(&mut self.h, blk.try_into().unwrap());
        }
        self.buf.drain(..full);
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let p = padding(self.len);
        let n = self.len;
        self.update(&p);
        debug_assert!(
            self.buf.is_empty() && self.len == n + p.len() as u64
        );
        let mut out = [0u8; 32];
        for (o, x) in out.chunks_exact_mut(4).zip(self.h) {
            o.copy_from_slice(&x.to_be_bytes());
        }
        out
    }
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut s = Sha256::new();
    s.update(data);
    s.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn fips_180_4_one_block() {
        assert_eq!(
            sha256(b"abc"),
            hex!(
                "ba7816bf8f01cfea414140de5dae2223"
                "b00361a396177a9cb410ff61f20015ad"
            )
        );
    }

    #[test]
    fn fips_180_4_two_block() {
        let m = b"abcdbcdecdefdefgefghfghighijhij\
                  kijkljklmklmnlmnomnopnopq";
        assert_eq!(
            sha256(m),
            hex!(
                "248d6a61d20638b8e5c026930c3e6039"
                "a33ce45964ff2167f6ecedd419db06c1"
            )
        );
    }

    #[test]
    fn empty_and_million_a() {
        assert_eq!(
            sha256(b""),
            hex!(
                "e3b0c44298fc1c149afbf4c8996fb924"
                "27ae41e4649b934ca495991b7852b855"
            )
        );
        let mut s = Sha256::new();
        for _ in 0..1000 {
            s.update(&[b'a'; 1000]);
        }
        assert_eq!(
            s.finalize(),
            hex!(
                "cdc76e5c9914fb9281a1c7e284d73e67"
                "f1809a48a497200e046d39ccc7112cd0"
            )
        );
    }

    #[test]
    fn padding_boundaries() {
        // 55바이트는 한 블록, 56바이트는 두 블록이 된다.
        assert_eq!(55 + padding(55).len(), 64);
        assert_eq!(56 + padding(56).len(), 128);
    }
}
