//! 키 확장(KeyExpansion). AES-128/192/256 공통.
use crate::field::{xtime, SBOX};

fn sub_word(w: [u8; 4]) -> [u8; 4] {
    w.map(|b| SBOX[b as usize])
}

/// 키를 Nb·(Nr+1)개의 4바이트 워드로 늘린다.
pub fn expand_key(key: &[u8]) -> Vec<[u8; 4]> {
    let nk = key.len() / 4;
    assert!(matches!(nk, 4 | 6 | 8), "키는 16/24/32바이트");
    let nr = nk + 6;
    let mut w: Vec<[u8; 4]> =
        key.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
    let mut rcon = 1u8;
    for i in nk..4 * (nr + 1) {
        let mut t = w[i - 1];
        if i % nk == 0 {
            t.rotate_left(1); // RotWord
            t = sub_word(t);
            t[0] ^= rcon;
            rcon = xtime(rcon);
        } else if nk > 6 && i % nk == 4 {
            t = sub_word(t); // AES-256 전용 단계
        }
        let p = w[i - nk];
        w.push([p[0] ^ t[0], p[1] ^ t[1], p[2] ^ t[2], p[3] ^ t[3]]);
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips197_appendix_a1() {
        let key = [
            0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7,
            0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c,
        ];
        let w = expand_key(&key);
        assert_eq!(w.len(), 44);
        assert_eq!(w[4], [0xa0, 0xfa, 0xfe, 0x17]);
        assert_eq!(w[43], [0xb6, 0x63, 0x0c, 0xa6]);
    }
}
