//! 학습용 SPECK64/128, SPECK128/128 (Beaulieu 외, 2013).
//! 블록 = (x, y) 두 워드, 라운드 = ARX 한 번.

/// SPECK64/128: 32비트 워드, 키 4워드, 27라운드.
pub fn speck64_128(key: [u32; 4], pt: (u32, u32)) -> (u32, u32) {
    // key = [l2, l1, l0, k0] (논문의 표기 순서)
    let mut l = vec![key[2], key[1], key[0]];
    let mut k = key[3];
    let (mut x, mut y) = pt;
    for i in 0..27u32 {
        x = x.rotate_right(8).wrapping_add(y) ^ k;
        y = y.rotate_left(3) ^ x;
        // 키 스케줄도 같은 라운드 함수를 쓴다
        let li = (k.wrapping_add(l[i as usize].rotate_right(8))) ^ i;
        l.push(li);
        k = k.rotate_left(3) ^ li;
    }
    (x, y)
}

/// SPECK128/128: 64비트 워드, 키 2워드, 32라운드.
pub fn speck128_128(key: [u64; 2], pt: (u64, u64)) -> (u64, u64) {
    let (mut l, mut k) = (key[0], key[1]);
    let (mut x, mut y) = pt;
    for i in 0..32u64 {
        x = x.rotate_right(8).wrapping_add(y) ^ k;
        y = y.rotate_left(3) ^ x;
        l = (k.wrapping_add(l.rotate_right(8))) ^ i;
        k = k.rotate_left(3) ^ l;
    }
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speck64_128_vector() {
        let key = [0x1b1a1918, 0x13121110, 0x0b0a0908, 0x03020100];
        let ct = speck64_128(key, (0x3b726574, 0x7475432d));
        assert_eq!(ct, (0x8c6fa548, 0x454e028b));
    }

    #[test]
    fn speck128_128_vector() {
        let key = [0x0f0e0d0c0b0a0908, 0x0706050403020100];
        let pt = (0x6c61766975716520, 0x7469206564616d20);
        let ct = speck128_128(key, pt);
        assert_eq!(ct, (0xa65d985179783265, 0x7860fedf5c570d18));
    }
}
