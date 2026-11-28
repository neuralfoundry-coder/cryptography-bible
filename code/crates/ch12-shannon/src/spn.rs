//! 16비트 장난감 SPN(Heys 튜토리얼의 S-박스·순열).
//! 혼돈 = S-박스, 확산 = 비트 순열.

pub const SBOX: [u16; 16] = [
    0xE, 0x4, 0xD, 0x1, 0x2, 0xF, 0xB, 0x8, 0x3, 0xA, 0x6, 0xC, 0x5, 0x9,
    0x0, 0x7,
];

fn subst(x: u16) -> u16 {
    (0..4).fold(0, |acc, i| {
        let nib = (x >> (4 * i)) & 0xF;
        acc | (SBOX[nib as usize] << (4 * i))
    })
}

/// 비트 i 를 (i % 4) * 4 + i / 4 로 보낸다(4x4 전치).
fn permute(x: u16) -> u16 {
    (0..16).fold(0, |acc, i| {
        let b = (x >> i) & 1;
        acc | (b << ((i % 4) * 4 + i / 4))
    })
}

/// rounds 라운드 SPN. 마지막 라운드는 순열 없이 키만 더한다.
pub fn encrypt(p: u16, keys: &[u16], rounds: usize) -> u16 {
    let mut x = p;
    for r in 0..rounds {
        x = subst(x ^ keys[r]);
        if r + 1 < rounds {
            x = permute(x);
        }
    }
    x ^ keys[rounds]
}

/// 평문 한 비트를 뒤집었을 때 바뀐 암호문 비트의 평균.
pub fn avalanche(keys: &[u16], rounds: usize) -> f64 {
    let mut total = 0u32;
    let mut n = 0u32;
    for p in (0u16..=0xFFFF).step_by(97) {
        let c = encrypt(p, keys, rounds);
        for bit in 0..16 {
            let d = encrypt(p ^ (1 << bit), keys, rounds);
            total += (c ^ d).count_ones();
            n += 1;
        }
    }
    total as f64 / n as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const K: [u16; 6] = [0x3A94, 0xD63F, 0x1B70, 0x88C2, 0x5E01, 0x7FA6];

    #[test]
    fn sbox_is_permutation() {
        let mut s = SBOX.to_vec();
        s.sort();
        assert_eq!(s, (0..16).collect::<Vec<u16>>());
    }

    #[test]
    fn diffusion_grows_with_rounds() {
        let a1 = avalanche(&K, 1);
        let a4 = avalanche(&K, 4);
        assert!(a1 < 3.0, "1R={a1}");
        assert!((7.0..9.0).contains(&a4), "4R={a4}");
    }
}
