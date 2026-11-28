//! 장난감 맥엘리스: 공개 G' = S·G·P, 암호문 c = m·G' + e
use crate::gf2::*;
use crate::hamming;

pub struct SecretKey {
    pub s_inv: Matrix,
    pub p_inv: Matrix,
}

pub struct PublicKey {
    pub g_pub: Matrix, // 4×7
    pub t: usize,      // 정정 가능 오류 수 = 1
}

pub fn keygen(rng: &mut Rng) -> (PublicKey, SecretKey) {
    let s = random_invertible(4, rng);
    let p = perm_matrix(&random_perm(7, rng));
    let g_pub = mat_mul(&mat_mul(&s, &hamming::generator()), &p);
    let sk = SecretKey {
        s_inv: inverse(&s).unwrap(),
        p_inv: transpose(&p), // 순열 행렬의 역 = 전치
    };
    (PublicKey { g_pub, t: 1 }, sk)
}

/// 무게 t 인 무작위 오류를 더한다
pub fn encrypt(pk: &PublicKey, m: &[u8], rng: &mut Rng) -> Vector {
    let mut c = vec_mul(m, &pk.g_pub);
    let mut placed = 0;
    while placed < pk.t {
        let i = rng.below(c.len());
        c[i] ^= 1;
        placed += 1;
    }
    c
}

/// c·P^-1 = (m·S)·G + e·P^-1 → 해밍 복호 → S^-1
pub fn decrypt(sk: &SecretKey, c: &[u8]) -> Vector {
    let unperm = vec_mul(c, &sk.p_inv);
    let ms = hamming::decode(&unperm);
    vec_mul(&ms, &sk.s_inv)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_all_messages() {
        let mut rng = Rng(0x63_63);
        for _ in 0..10 {
            let (pk, sk) = keygen(&mut rng);
            for m in 0..16u8 {
                let msg: Vec<u8> = (0..4).map(|i| (m >> i) & 1).collect();
                let c = encrypt(&pk, &msg, &mut rng);
                assert_eq!(weight(&xor(&c, &vec_mul(&msg, &pk.g_pub))), 1);
                assert_eq!(decrypt(&sk, &c), msg);
            }
        }
    }
}
