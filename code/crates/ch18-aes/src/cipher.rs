//! 라운드 함수와 암·복호화. 상태는 열 우선 16바이트.
use crate::field::{gmul, xtime, INV_SBOX, SBOX};
use crate::key::expand_key;

pub type State = [u8; 16]; // s[r + 4c]

fn add_round_key(s: &mut State, w: &[[u8; 4]]) {
    for c in 0..4 {
        for r in 0..4 {
            s[r + 4 * c] ^= w[c][r];
        }
    }
}

fn sub_bytes(s: &mut State, tbl: &[u8; 256]) {
    for b in s.iter_mut() {
        *b = tbl[*b as usize];
    }
}

/// r행을 왼쪽으로 r칸 돌린다(역방향은 오른쪽).
fn shift_rows(s: &mut State, inverse: bool) {
    let t = *s;
    for r in 1..4 {
        for c in 0..4 {
            let src = if inverse {
                (c + 4 - r) % 4
            } else {
                (c + r) % 4
            };
            s[r + 4 * c] = t[r + 4 * src];
        }
    }
}

/// 각 열에 [02 03 01 01] 순환 행렬을 곱한다.
fn mix_columns(s: &mut State) {
    for c in 0..4 {
        let a = [s[4 * c], s[4 * c + 1], s[4 * c + 2], s[4 * c + 3]];
        let all = a[0] ^ a[1] ^ a[2] ^ a[3];
        for r in 0..4 {
            // 2a_r + 3a_(r+1) + a_(r+2) + a_(r+3)
            s[4 * c + r] = a[r] ^ all ^ xtime(a[r] ^ a[(r + 1) % 4]);
        }
    }
}

/// 역행렬 [0e 0b 0d 09].
fn inv_mix_columns(s: &mut State) {
    for c in 0..4 {
        let a = [s[4 * c], s[4 * c + 1], s[4 * c + 2], s[4 * c + 3]];
        for r in 0..4 {
            s[4 * c + r] = gmul(a[r], 0x0e)
                ^ gmul(a[(r + 1) % 4], 0x0b)
                ^ gmul(a[(r + 2) % 4], 0x0d)
                ^ gmul(a[(r + 3) % 4], 0x09);
        }
    }
}

pub fn encrypt_block(key: &[u8], input: &[u8; 16]) -> [u8; 16] {
    let w = expand_key(key);
    let nr = w.len() / 4 - 1;
    let mut s = *input;
    add_round_key(&mut s, &w[0..4]);
    for round in 1..nr {
        sub_bytes(&mut s, &SBOX);
        shift_rows(&mut s, false);
        mix_columns(&mut s);
        add_round_key(&mut s, &w[4 * round..4 * round + 4]);
    }
    // 마지막 라운드에는 MixColumns가 없다.
    sub_bytes(&mut s, &SBOX);
    shift_rows(&mut s, false);
    add_round_key(&mut s, &w[4 * nr..]);
    s
}

pub fn decrypt_block(key: &[u8], input: &[u8; 16]) -> [u8; 16] {
    let w = expand_key(key);
    let nr = w.len() / 4 - 1;
    let mut s = *input;
    add_round_key(&mut s, &w[4 * nr..]);
    for round in (1..nr).rev() {
        shift_rows(&mut s, true);
        sub_bytes(&mut s, &INV_SBOX);
        add_round_key(&mut s, &w[4 * round..4 * round + 4]);
        inv_mix_columns(&mut s);
    }
    shift_rows(&mut s, true);
    sub_bytes(&mut s, &INV_SBOX);
    add_round_key(&mut s, &w[0..4]);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn block(s: &str) -> [u8; 16] {
        hex(s).try_into().unwrap()
    }

    #[test]
    fn mix_columns_known_column() {
        // 널리 쓰이는 검증 열: db 13 53 45 -> 8e 4d a1 bc
        let mut s = [0u8; 16];
        s[..4].copy_from_slice(&[0xdb, 0x13, 0x53, 0x45]);
        mix_columns(&mut s);
        assert_eq!(&s[..4], &[0x8e, 0x4d, 0xa1, 0xbc]);
        inv_mix_columns(&mut s);
        assert_eq!(&s[..4], &[0xdb, 0x13, 0x53, 0x45]);
    }

    #[test]
    fn fips197_appendix_b() {
        let k = hex("2b7e151628aed2a6abf7158809cf4f3c");
        let p = block("3243f6a8885a308d313198a2e0370734");
        let c = encrypt_block(&k, &p);
        assert_eq!(c, block("3925841d02dc09fbdc118597196a0b32"));
    }

    #[test]
    fn fips197_appendix_c() {
        let p = block("00112233445566778899aabbccddeeff");
        let cases = [
            (
                "000102030405060708090a0b0c0d0e0f",
                "69c4e0d86a7b0430d8cdb78070b4c55a",
            ),
            (
                "000102030405060708090a0b0c0d0e0f1011121314151617",
                "dda97ca4864cdfe06eaf70a0ec0d7191",
            ),
            (
                "000102030405060708090a0b0c0d0e0f\
                 101112131415161718191a1b1c1d1e1f",
                "8ea2b7ca516745bfeafc49904b496089",
            ),
        ];
        for (k, c) in cases {
            let k = hex(k);
            let got = encrypt_block(&k, &p);
            assert_eq!(got, block(c));
            assert_eq!(decrypt_block(&k, &got), p);
        }
    }

    #[test]
    fn matches_rustcrypto_aes() {
        use aes::cipher::{BlockEncrypt, KeyInit};
        let k = hex("000102030405060708090a0b0c0d0e0f");
        let lib = aes::Aes128::new_from_slice(&k).unwrap();
        let mut p = [0u8; 16];
        for i in 0..64u8 {
            p[(i % 16) as usize] ^= i.wrapping_mul(37);
            let mut b = p.into();
            lib.encrypt_block(&mut b);
            assert_eq!(<[u8; 16]>::from(b), encrypt_block(&k, &p));
        }
    }
}
