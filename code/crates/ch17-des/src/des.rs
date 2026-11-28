//! DES 학습용 구현(FIPS 46-3). 상수 시간이 아니다.
#[path = "tables.rs"]
mod tables;
use tables::*;

/// `inw`비트 입력에서 표에 따라 비트를 골라 모은다.
fn permute(x: u64, inw: u32, table: &[u8]) -> u64 {
    let mut out = 0u64;
    for &pos in table {
        let bit = (x >> (inw - pos as u32)) & 1;
        out = (out << 1) | bit;
    }
    out
}

/// 56비트 키 스케줄: 16개의 48비트 라운드 키.
pub fn key_schedule(key: u64) -> [u64; 16] {
    let k56 = permute(key, 64, &PC1);
    let (mut c, mut d) = ((k56 >> 28) as u32, (k56 & 0xfff_ffff) as u32);
    let mut ks = [0u64; 16];
    let rot = |v: u32, n: u32| ((v << n) | (v >> (28 - n))) & 0xfff_ffff;
    for (i, k) in ks.iter_mut().enumerate() {
        c = rot(c, SHIFTS[i]);
        d = rot(d, SHIFTS[i]);
        let cd = ((c as u64) << 28) | d as u64;
        *k = permute(cd, 56, &PC2);
    }
    ks
}

/// 라운드 함수 f(R, K): 확장 → 키 XOR → S-박스 → P.
pub fn feistel(r: u32, k: u64) -> u32 {
    let x = permute(r as u64, 32, &E) ^ k;
    let mut out = 0u32;
    for (i, sbox) in S.iter().enumerate() {
        let six = ((x >> (42 - 6 * i)) & 0x3f) as usize;
        // 바깥 두 비트 = 행, 가운데 네 비트 = 열
        let row = ((six & 0x20) >> 4) | (six & 1);
        let col = (six >> 1) & 0xf;
        out = (out << 4) | sbox[row * 16 + col] as u32;
    }
    permute(out as u64, 32, &P) as u32
}

fn crypt(block: u64, ks: &[u64; 16], decrypt: bool) -> u64 {
    let x = permute(block, 64, &IP);
    let (mut l, mut r) = ((x >> 32) as u32, x as u32);
    for i in 0..16 {
        let k = if decrypt { ks[15 - i] } else { ks[i] };
        let t = r;
        r = l ^ feistel(r, k);
        l = t;
    }
    // 마지막 라운드 뒤에는 좌우를 바꾸지 않는다.
    let pre = ((r as u64) << 32) | l as u64;
    permute(pre, 64, &FP)
}

pub fn encrypt(key: u64, block: u64) -> u64 {
    crypt(block, &key_schedule(key), false)
}

pub fn decrypt(key: u64, block: u64) -> u64 {
    crypt(block, &key_schedule(key), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_vector() {
        // Grabbe의 단계별 예제로 널리 쓰이는 벡터
        let k = 0x1334_5779_9BBC_DFF1;
        let c = encrypt(k, 0x0123_4567_89AB_CDEF);
        assert_eq!(c, 0x85E8_1354_0F0A_B405);
        assert_eq!(decrypt(k, c), 0x0123_4567_89AB_CDEF);
    }

    #[test]
    fn first_round_trace() {
        // 본문 17.4절의 손 계산 값
        let ks = key_schedule(0x1334_5779_9BBC_DFF1);
        assert_eq!(ks[0], 0x1B02_EFFC_7072);
        let x = permute(0x0123_4567_89AB_CDEF, 64, &IP);
        assert_eq!(x, 0xCC00_CCFF_F0AA_F0AA);
        let r0 = x as u32;
        assert_eq!(permute(r0 as u64, 32, &E), 0x7A15_557A_1555);
        assert_eq!(feistel(r0, ks[0]), 0x234A_A9BB);
        assert_eq!(0xCC00_CCFF ^ feistel(r0, ks[0]), 0xEF4A_6544);
    }

    #[test]
    fn complementation_property() {
        // E(~K, ~P) = ~E(K, P)
        let (k, p) = (0x0E32_9232_EA6D_0D73, 0x8787_8787_8787_8787);
        assert_eq!(encrypt(k, p), 0);
        assert_eq!(encrypt(!k, !p), !encrypt(k, p));
    }

    #[test]
    fn weak_key_is_involution() {
        // 약한 키: 암호화를 두 번 하면 원래대로
        let k = 0x0101_0101_0101_0101;
        let p = 0x1122_3344_5566_7788;
        assert_eq!(encrypt(k, encrypt(k, p)), p);
    }

    #[test]
    fn matches_rustcrypto_des() {
        use ::des::cipher::{BlockEncrypt, KeyInit};
        let key = 0x1334_5779_9BBC_DFF1u64.to_be_bytes();
        let c = ::des::Des::new_from_slice(&key).unwrap();
        for p in [0u64, 0x0123_4567_89AB_CDEF, u64::MAX] {
            let mut b = p.to_be_bytes().into();
            c.encrypt_block(&mut b);
            let got = u64::from_be_bytes(b.into());
            assert_eq!(got, encrypt(u64::from_be_bytes(key), p));
        }
    }
}
