//! 장난감 UOV (GF(31), 식초 v=8, 기름 o=4). 안전하지 않다.
use crate::gfp::*;
use sha2::{Digest, Sha256};

pub const V: usize = 8;
pub const O: usize = 4;
pub const N: usize = V + O;
pub type Quad = Vec<Vec<u32>>; // N×N 계수 행렬

/// 학습용 의사난수 (xorshift64)
pub struct Rng(pub u64);
impl Rng {
    pub fn elem(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x % Q as u64) as u32
    }
}

/// 이차형식 x^T M x
pub fn eval(m: &Quad, x: &[u32]) -> u32 {
    let mut s = 0;
    for i in 0..N {
        for j in 0..N {
            s = add(s, mul(m[i][j], mul(x[i], x[j])));
        }
    }
    s
}

pub struct SecretKey {
    pub f: Vec<Quad>,         // 중심 사상: 기름×기름 블록이 0
    pub t_inv: Vec<Vec<u32>>, // 비밀 선형 변환의 역
}
pub struct PublicKey {
    pub p: Vec<Quad>, // P_k = T^T F_k T
}

pub fn keygen(rng: &mut Rng) -> (PublicKey, SecretKey) {
    let f: Vec<Quad> =
        (0..O)
            .map(|_| {
                (0..N)
                    .map(|i| {
                        (0..N)
                            .map(|j| {
                                if i >= V && j >= V {
                                    0
                                } else {
                                    rng.elem()
                                }
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
    let (t, t_inv) = loop {
        let t: Vec<Vec<u32>> = (0..N)
            .map(|_| (0..N).map(|_| rng.elem()).collect())
            .collect();
        if let Some(ti) = inverse(&t) {
            break (t, ti);
        }
    };
    // P_k[a][b] = sum_{i,j} T[i][a] F_k[i][j] T[j][b]
    let p = f
        .iter()
        .map(|fk| {
            let mut pk = vec![vec![0; N]; N];
            for a in 0..N {
                for b in 0..N {
                    let mut s = 0;
                    for i in 0..N {
                        for j in 0..N {
                            let x = mul(t[i][a], mul(fk[i][j], t[j][b]));
                            s = add(s, x);
                        }
                    }
                    pk[a][b] = s;
                }
            }
            pk
        })
        .collect();
    (PublicKey { p }, SecretKey { f, t_inv })
}

/// 메시지를 GF(31)^O 의 목표값으로 (학습용 해시)
pub fn target(msg: &[u8]) -> Vec<u32> {
    let d = Sha256::digest(msg);
    (0..O).map(|i| d[i] as u32 % Q).collect()
}

pub fn sign(sk: &SecretKey, msg: &[u8], rng: &mut Rng) -> Vec<u32> {
    let t = target(msg);
    loop {
        // 1) 식초를 무작위로 고정
        let vin: Vec<u32> = (0..V).map(|_| rng.elem()).collect();
        // 2) F_k(vin, oil) 는 oil 에 대해 일차식: A·oil + c
        let mut a = vec![vec![0; O]; O];
        let mut rhs = vec![0; O];
        for (k, fk) in sk.f.iter().enumerate() {
            let mut c = 0;
            for i in 0..V {
                for j in 0..V {
                    c = add(c, mul(fk[i][j], mul(vin[i], vin[j])));
                }
                for j in 0..O {
                    let co = add(fk[i][V + j], fk[V + j][i]);
                    a[k][j] = add(a[k][j], mul(co, vin[i]));
                }
            }
            rhs[k] = sub(t[k], c);
        }
        // 3) 특이하면 식초를 다시 뽑는다
        if let Some(oil) = solve(a, rhs) {
            let y: Vec<u32> = vin.into_iter().chain(oil).collect();
            return mat_vec(&sk.t_inv, &y); // x = T^-1 y
        }
    }
}

pub fn verify(pk: &PublicKey, msg: &[u8], sig: &[u32]) -> bool {
    let t = target(msg);
    pk.p.iter().zip(&t).all(|(pk, &tk)| eval(pk, sig) == tk)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sign_verify() {
        let mut rng = Rng(0x0c0ffee);
        let (pk, sk) = keygen(&mut rng);
        for i in 0..20u8 {
            let msg = [b'm', i];
            let sig = sign(&sk, &msg, &mut rng);
            assert!(verify(&pk, &msg, &sig));
            assert!(
                !verify(&pk, b"other", &sig)
                    || target(b"other") == target(&msg)
            );
        }
    }
    #[test]
    fn oil_subspace_vanishes() {
        // T^-1 의 기름 열들이 펼치는 공간 위에서 공개 사상이 0
        let mut rng = Rng(99);
        let (pk, sk) = keygen(&mut rng);
        for j in V..N {
            let x: Vec<u32> = (0..N).map(|i| sk.t_inv[i][j]).collect();
            assert!(pk.p.iter().all(|p| eval(p, &x) == 0));
        }
    }
}
