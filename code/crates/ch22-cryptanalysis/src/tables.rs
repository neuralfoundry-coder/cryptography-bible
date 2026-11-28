//! S-상자의 차분 분포표(DDT)와 선형 근사표(LAT).

/// DDT[a][b] = #{x : S(x) ^ S(x ^ a) = b}
pub fn ddt(s: &[u8; 16]) -> [[u8; 16]; 16] {
    let mut t = [[0u8; 16]; 16];
    for a in 0..16 {
        for x in 0..16 {
            let b = s[x] ^ s[x ^ a];
            t[a][b as usize] += 1;
        }
    }
    t
}

fn dot(a: usize, x: usize) -> u32 {
    (a & x).count_ones() & 1
}

/// LAT[a][b] = #{x : a.x = b.S(x)} - 8  (편향 x 16)
pub fn lat(s: &[u8; 16]) -> [[i8; 16]; 16] {
    let mut t = [[0i8; 16]; 16];
    for a in 0..16 {
        for b in 0..16 {
            let n = (0..16)
                .filter(|&x| dot(a, x) == dot(b, s[x] as usize))
                .count();
            t[a][b] = n as i8 - 8;
        }
    }
    t
}

/// 차분 균일도: a != 0 인 행의 최댓값.
pub fn diff_uniformity(s: &[u8; 16]) -> u8 {
    let t = ddt(s);
    (1..16).flat_map(|a| t[a]).max().unwrap()
}

/// 최대 |LAT| (b != 0).
pub fn max_linear(s: &[u8; 16]) -> i8 {
    let t = lat(s);
    let rows = t.iter().map(|r| r[1..].iter().map(|v| v.abs()).max());
    rows.map(Option::unwrap).max().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spn::S;
    const PRESENT: [u8; 16] = [
        0xC, 0x5, 0x6, 0xB, 0x9, 0x0, 0xA, 0xD, 0x3, 0xE, 0xF, 0x8, 0x4,
        0x7, 0x1, 0x2,
    ];

    #[test]
    fn ddt_rows_sum_to_16_and_entries_even() {
        for row in ddt(&S) {
            assert_eq!(row.iter().map(|&v| v as u32).sum::<u32>(), 16);
            assert!(row.iter().all(|v| v % 2 == 0));
        }
    }

    #[test]
    fn heys_entries() {
        // Heys 튜토리얼의 표 7에 나오는 값
        let t = ddt(&S);
        assert_eq!(t[0xB][0x2], 8);
        assert_eq!(t[0x4][0x6], 6);
        assert_eq!(t[0x2][0x5], 6);
    }

    #[test]
    fn present_sbox_is_optimal() {
        assert_eq!(diff_uniformity(&PRESENT), 4);
        assert_eq!(max_linear(&PRESENT), 4);
    }
}
