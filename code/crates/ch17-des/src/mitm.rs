//! 이중 DES에 대한 중간 일치 공격(축소 키 공간 시연).
//! 키의 하위 `bits`비트만 미지라고 가정해 2^bits 규모로 줄인다.
use crate::des::{decrypt, encrypt};
use std::collections::HashMap;

/// 미지 비트 `i`를 키 템플릿에 심는다(패리티 비트는 건너뜀).
pub fn make_key(base: u64, i: u64, bits: u32) -> u64 {
    let mut k = base;
    let mut pos = 1; // 바이트마다 최하위 비트(패리티)는 제외
    for b in 0..bits {
        if pos % 8 == 0 {
            pos += 1;
        }
        let bit = (i >> b) & 1;
        k = (k & !(1 << pos)) | (bit << pos);
        pos += 1;
    }
    k
}

/// (p, c) 쌍들로 K1, K2 후보를 찾는다. 연산량 약 2·2^bits.
pub fn attack(
    pairs: &[(u64, u64)],
    base: u64,
    bits: u32,
) -> Vec<(u64, u64)> {
    let (p0, c0) = pairs[0];
    // 1단계: 앞에서 E_K1(p0)를 모두 계산해 표에 저장
    let mut table: HashMap<u64, Vec<u64>> = HashMap::new();
    for i in 0..(1u64 << bits) {
        let k1 = make_key(base, i, bits);
        table.entry(encrypt(k1, p0)).or_default().push(k1);
    }
    // 2단계: 뒤에서 D_K2(c0)를 계산해 표와 맞춘다
    let mut found = Vec::new();
    for j in 0..(1u64 << bits) {
        let k2 = make_key(base, j, bits);
        if let Some(k1s) = table.get(&decrypt(k2, c0)) {
            for &k1 in k1s {
                // 나머지 쌍으로 거짓 경보를 걸러 낸다
                let ok = pairs[1..]
                    .iter()
                    .all(|&(p, c)| encrypt(k2, encrypt(k1, p)) == c);
                if ok {
                    found.push((k1, k2));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_double_des_keys() {
        let (base, bits) = (0x1334_5779_9BBC_DFF1, 12);
        let k1 = make_key(base, 0x5a3, bits);
        let k2 = make_key(base, 0x0f7, bits);
        let pairs: Vec<(u64, u64)> = [1u64, 2]
            .iter()
            .map(|&p| (p, encrypt(k2, encrypt(k1, p))))
            .collect();
        let found = attack(&pairs, base, bits);
        assert_eq!(found, vec![(k1, k2)]);
    }
}
