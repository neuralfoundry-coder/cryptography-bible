//! 내적 함수 암호(Abdalla–Bourse–De Caro–Pointcheval
//! 2015, DDH 기반)의 장난감 구현. 작은 소수 군 Z_p^*.
//! 실전 안전성 없음: 개념 확인용.

/// p = 2^31 - 1 (메르센 소수), g = 7 은 원시근.
pub const P: u64 = 2_147_483_647;
pub const G: u64 = 7;
const ORD: u64 = P - 1;

fn mul(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

pub fn pow(mut b: u64, mut e: u64) -> u64 {
    let mut r = 1;
    b %= P;
    while e > 0 {
        if e & 1 == 1 {
            r = mul(r, b);
        }
        b = mul(b, b);
        e >>= 1;
    }
    r
}

fn inv(a: u64) -> u64 {
    pow(a, P - 2)
}

pub struct Msk(pub Vec<u64>);
pub struct Mpk(pub Vec<u64>);

/// 함수 키 sk_y = <s, y> mod (p-1)
pub struct FuncKey {
    pub y: Vec<u64>,
    pub k: u64,
}

pub struct Ct {
    pub c0: u64,
    pub c: Vec<u64>,
}

/// h_i = g^{s_i}
pub fn setup(s: Vec<u64>) -> (Msk, Mpk) {
    let h = s.iter().map(|&si| pow(G, si)).collect();
    (Msk(s), Mpk(h))
}

pub fn keygen(msk: &Msk, y: &[u64]) -> FuncKey {
    let mut k = 0u128;
    for (s, yi) in msk.0.iter().zip(y) {
        k = (k + *s as u128 * *yi as u128) % ORD as u128;
    }
    FuncKey {
        y: y.to_vec(),
        k: k as u64,
    }
}

/// c0 = g^r, c_i = h_i^r · g^{x_i}
pub fn encrypt(mpk: &Mpk, x: &[u64], r: u64) -> Ct {
    let c = mpk
        .0
        .iter()
        .zip(x)
        .map(|(&h, &xi)| mul(pow(h, r), pow(G, xi)))
        .collect();
    Ct { c0: pow(G, r), c }
}

/// Π c_i^{y_i} / c0^k = g^{<x,y>} 를 구한 뒤
/// 작은 범위에서 이산로그를 전수 탐색한다.
pub fn decrypt(fk: &FuncKey, ct: &Ct, bound: u64) -> Option<u64> {
    let mut num = 1;
    for (&ci, &yi) in ct.c.iter().zip(&fk.y) {
        num = mul(num, pow(ci, yi));
    }
    let target = mul(num, inv(pow(ct.c0, fk.k)));
    let mut acc = 1;
    for v in 0..=bound {
        if acc == target {
            return Some(v);
        }
        acc = mul(acc, G);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inner_product() {
        let (msk, mpk) = setup(vec![123456, 98765, 55555, 4242]);
        let x = [3, 1, 4, 1];
        let ct = encrypt(&mpk, &x, 777_777);
        let y = [2, 7, 1, 8];
        let fk = keygen(&msk, &y);
        // 3*2 + 1*7 + 4*1 + 1*8 = 25
        assert_eq!(decrypt(&fk, &ct, 1000), Some(25));
    }

    #[test]
    fn average_of_grades() {
        // y = (1,1,1,1) 키는 합만 드러낸다.
        let (msk, mpk) = setup(vec![11, 22, 33, 44]);
        let ct = encrypt(&mpk, &[90, 75, 60, 95], 31337);
        let fk = keygen(&msk, &[1, 1, 1, 1]);
        assert_eq!(decrypt(&fk, &ct, 1000), Some(320));
    }

    #[test]
    fn collusion_reveals_x() {
        // 단위 벡터 키 n 개를 모으면 x 전체가 드러난다.
        let (msk, mpk) = setup(vec![5, 6, 7]);
        let x = [9, 8, 7];
        let ct = encrypt(&mpk, &x, 4242);
        for i in 0..3 {
            let mut e = [0u64; 3];
            e[i] = 1;
            let fk = keygen(&msk, &e);
            assert_eq!(decrypt(&fk, &ct, 100), Some(x[i]));
        }
    }
}
