//! 2-서버 XOR PIR (Chor–Goldreich–Kushilevitz–Sudan).
//! 두 서버가 공모하지 않으면 각 서버는 질의한
//! 인덱스에 대해 아무것도 배우지 못한다.
pub type Db = Vec<[u8; 8]>;

/// 서버: 선택 비트가 1 인 레코드를 모두 XOR.
pub fn answer(db: &Db, sel: &[bool]) -> [u8; 8] {
    let mut acc = [0u8; 8];
    for (rec, &s) in db.iter().zip(sel) {
        if s {
            for (a, r) in acc.iter_mut().zip(rec) {
                *a ^= r;
            }
        }
    }
    acc
}

/// 클라이언트: 무작위 부분집합 S 와 S xor {i}.
/// `coins` 는 무작위 비트열(길이 = 레코드 수).
pub fn query(i: usize, coins: &[bool]) -> (Vec<bool>, Vec<bool>) {
    let q1 = coins.to_vec();
    let mut q2 = coins.to_vec();
    q2[i] = !q2[i];
    (q1, q2)
}

pub fn reconstruct(r1: [u8; 8], r2: [u8; 8]) -> [u8; 8] {
    let mut out = [0u8; 8];
    for k in 0..8 {
        out[k] = r1[k] ^ r2[k];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieves_record() {
        let db: Db =
            (0..16u64).map(|i| (i * 0x0101).to_le_bytes()).collect();
        let coins: Vec<bool> =
            (0..16).map(|j| (j * 7 + 3) % 5 < 2).collect();
        for i in 0..16 {
            let (q1, q2) = query(i, &coins);
            let rec = reconstruct(answer(&db, &q1), answer(&db, &q2));
            assert_eq!(rec, db[i]);
        }
    }
}
