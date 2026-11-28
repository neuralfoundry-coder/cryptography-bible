//! 학습용 ARIA 블록 암호 (RFC 5794, KS X 1213).
//! 상수 시간이 아니다: 실전에서는 검증된 구현을 쓴다.
pub mod sbox;

use sbox::Sboxes;

/// 키 확장에 쓰는 상수 C1, C2, C3 (π의 분수부).
const C: [u128; 3] = [
    0x517cc1b727220a94fe13abe8fa9a6ee0,
    0x6db14acc9e21c820ff28b1d5ef5de2b0,
    0xdb92371d2126e9700324977504e8c90e,
];

/// 확산층 A: 16x16 이진 행렬(자기 역행렬).
const A_ROWS: [[usize; 7]; 16] = [
    [3, 4, 6, 8, 9, 13, 14],
    [2, 5, 7, 8, 9, 12, 15],
    [1, 4, 6, 10, 11, 12, 15],
    [0, 5, 7, 10, 11, 13, 14],
    [0, 2, 5, 8, 11, 14, 15],
    [1, 3, 4, 9, 10, 14, 15],
    [0, 2, 7, 9, 10, 12, 13],
    [1, 3, 6, 8, 11, 12, 13],
    [0, 1, 4, 7, 10, 13, 15],
    [0, 1, 5, 6, 11, 12, 14],
    [2, 3, 5, 6, 8, 13, 15],
    [2, 3, 4, 7, 9, 12, 14],
    [1, 2, 6, 7, 9, 11, 12],
    [0, 3, 6, 7, 8, 10, 13],
    [0, 3, 4, 5, 9, 11, 14],
    [1, 2, 4, 5, 8, 10, 15],
];

fn diffuse(x: u128) -> u128 {
    let b = x.to_be_bytes();
    let mut y = [0u8; 16];
    for (i, row) in A_ROWS.iter().enumerate() {
        y[i] = row.iter().fold(0, |acc, &j| acc ^ b[j]);
    }
    u128::from_be_bytes(y)
}

pub struct Aria {
    sb: Sboxes,
    ek: Vec<u128>,
}

impl Aria {
    /// 16, 24, 32바이트 키를 받는다.
    pub fn new(key: &[u8]) -> Self {
        let sb = Sboxes::new();
        let (rounds, ck) = match key.len() {
            16 => (12, [C[0], C[1], C[2]]),
            24 => (14, [C[1], C[2], C[0]]),
            32 => (16, [C[2], C[0], C[1]]),
            _ => panic!("ARIA 키는 128/192/256비트"),
        };
        let mut buf = [0u8; 32];
        buf[..key.len()].copy_from_slice(key);
        let kl = u128::from_be_bytes(buf[..16].try_into().unwrap());
        let kr = u128::from_be_bytes(buf[16..].try_into().unwrap());
        let fo = |d: u128, k: u128| diffuse(sb.sl1(d ^ k));
        let fe = |d: u128, k: u128| diffuse(sb.sl2(d ^ k));
        let w0 = kl;
        let w1 = fo(w0, ck[0]) ^ kr;
        let w2 = fe(w1, ck[1]) ^ w0;
        let w3 = fo(w2, ck[2]) ^ w1;
        let w = [w0, w1, w2, w3];
        // 회전량: 오른쪽 19, 31 / 왼쪽 61, 31, 19
        let rots: [(bool, u32); 5] =
            [(false, 19), (false, 31), (true, 61), (true, 31), (true, 19)];
        let mut ek = Vec::new();
        'outer: for (left, r) in rots {
            for i in 0..4 {
                let nx = w[(i + 1) % 4];
                let rot = if left {
                    nx.rotate_left(r)
                } else {
                    nx.rotate_right(r)
                };
                ek.push(w[i] ^ rot);
                if ek.len() == rounds + 1 {
                    break 'outer;
                }
            }
        }
        Aria { sb, ek }
    }

    fn crypt(&self, keys: &[u128], block: u128) -> u128 {
        let n = keys.len() - 1;
        let mut x = block;
        for (r, k) in keys[..n - 1].iter().enumerate() {
            let s = if r % 2 == 0 {
                self.sb.sl1(x ^ k)
            } else {
                self.sb.sl2(x ^ k)
            };
            x = diffuse(s);
        }
        self.sb.sl2(x ^ keys[n - 1]) ^ keys[n]
    }

    pub fn encrypt_block(&self, b: [u8; 16]) -> [u8; 16] {
        let x = u128::from_be_bytes(b);
        self.crypt(&self.ek, x).to_be_bytes()
    }

    /// 복호 키: 순서를 뒤집고 가운데 키에 A를 적용.
    pub fn decrypt_block(&self, b: [u8; 16]) -> [u8; 16] {
        let n = self.ek.len() - 1;
        let mut dk = vec![self.ek[n]];
        for i in (1..n).rev() {
            dk.push(diffuse(self.ek[i]));
        }
        dk.push(self.ek[0]);
        let x = u128::from_be_bytes(b);
        self.crypt(&dk, x).to_be_bytes()
    }

    pub fn rounds(&self) -> usize {
        self.ek.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    const PT: [u8; 16] = hex!("00112233445566778899aabbccddeeff");

    fn key(n: u8) -> Vec<u8> {
        (0..n).collect()
    }

    // RFC 5794 부록 A.1–A.3
    #[test]
    fn rfc5794_vectors() {
        let cases = [
            (16, hex!("d718fbd6ab644c739da95f3be6451778")),
            (24, hex!("26449c1805dbe7aa25a468ce263a9e79")),
            (32, hex!("f92bd7c79fb72e2f2b8f80c1972d24fc")),
        ];
        for (n, ct) in cases {
            let a = Aria::new(&key(n));
            assert_eq!(a.encrypt_block(PT), ct);
            assert_eq!(a.decrypt_block(ct), PT);
        }
    }

    #[test]
    fn rounds_by_key_size() {
        assert_eq!(Aria::new(&key(16)).rounds(), 12);
        assert_eq!(Aria::new(&key(24)).rounds(), 14);
        assert_eq!(Aria::new(&key(32)).rounds(), 16);
    }

    #[test]
    fn diffusion_is_involution() {
        let x = 0x0123456789abcdef_fedcba9876543210u128;
        assert_eq!(diffuse(diffuse(x)), x);
    }
}
