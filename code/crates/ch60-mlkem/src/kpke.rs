//! K-PKE: ML-KEM 속의 IND-CPA 공개키 암호 (FIPS 203 5절)
//! ML-KEM-768: k = 3, eta1 = eta2 = 2, du = 10, dv = 4
use crate::compress::*;
use crate::ntt::*;
use crate::sample::*;

pub const K: usize = 3;
pub const ETA1: usize = 2;
pub const ETA2: usize = 2;
pub const DU: u32 = 10;
pub const DV: u32 = 4;
pub const EK_LEN: usize = 384 * K + 32; // 1184
pub const CT_LEN: usize = 32 * (DU as usize * K + DV as usize); // 1088

type Vecp = [Poly; K];

/// A_hat[i][j] = SampleNTT(rho || j || i)
fn matrix(rho: &[u8; 32]) -> [[Poly; K]; K] {
    let mut a = [[[0u16; 256]; K]; K];
    for (i, row) in a.iter_mut().enumerate() {
        for (j, e) in row.iter_mut().enumerate() {
            *e = sample_ntt(rho, j as u8, i as u8);
        }
    }
    a
}

fn dot_ntt(a: &[Poly], b: &[Poly]) -> Poly {
    let mut acc = [0u16; 256];
    for (x, y) in a.iter().zip(b) {
        acc = poly_add(&acc, &mul_ntt(x, y));
    }
    acc
}

fn sample_vec(eta: usize, s: &[u8; 32], n: &mut u8) -> Vecp {
    let mut v = [[0u16; 256]; K];
    for p in v.iter_mut() {
        *p = cbd(eta, &prf(eta, s, *n));
        *n += 1;
    }
    v
}

/// 반환: (ek, dk_pke)
pub fn keygen(d: &[u8; 32]) -> (Vec<u8>, Vec<u8>) {
    let mut seed = d.to_vec();
    seed.push(K as u8); // 도메인 분리 (FIPS 203 최종본)
    let (rho, sigma) = g(&seed);
    let a = matrix(&rho);
    let mut n = 0u8;
    let mut s = sample_vec(ETA1, &sigma, &mut n);
    let mut e = sample_vec(ETA1, &sigma, &mut n);
    s.iter_mut().for_each(ntt);
    e.iter_mut().for_each(ntt);
    let mut ek = Vec::with_capacity(EK_LEN);
    for i in 0..K {
        let t = poly_add(&dot_ntt(&a[i], &s), &e[i]);
        ek.extend(byte_encode(&t, 12));
    }
    ek.extend_from_slice(&rho);
    let dk: Vec<u8> = s.iter().flat_map(|p| byte_encode(p, 12)).collect();
    (ek, dk)
}

pub fn encrypt(ek: &[u8], m: &[u8; 32], r: &[u8; 32]) -> Vec<u8> {
    let mut t = [[0u16; 256]; K];
    for (i, p) in t.iter_mut().enumerate() {
        *p = byte_decode(&ek[384 * i..384 * (i + 1)], 12);
    }
    let rho: [u8; 32] = ek[384 * K..].try_into().unwrap();
    let a = matrix(&rho);
    let mut n = 0u8;
    let mut y = sample_vec(ETA1, r, &mut n);
    let e1 = sample_vec(ETA2, r, &mut n);
    let e2 = cbd(ETA2, &prf(ETA2, r, n));
    y.iter_mut().for_each(ntt);
    let mut ct = Vec::with_capacity(CT_LEN);
    for i in 0..K {
        // u_i = NTT^-1( sum_j A[j][i] y_j ) + e1_i  (A 의 전치)
        let col: Vec<Poly> = (0..K).map(|j| a[j][i]).collect();
        let mut u = dot_ntt(&col, &y);
        inv_ntt(&mut u);
        let u = poly_add(&u, &e1[i]);
        ct.extend(byte_encode(&compress_poly(&u, DU), DU));
    }
    let mu = decompress_poly(&byte_decode(m, 1), 1);
    let mut v = dot_ntt(&t, &y);
    inv_ntt(&mut v);
    let v = poly_add(&poly_add(&v, &e2), &mu);
    ct.extend(byte_encode(&compress_poly(&v, DV), DV));
    ct
}

pub fn decrypt(dk: &[u8], ct: &[u8]) -> [u8; 32] {
    let ul = 32 * DU as usize;
    let mut u = [[0u16; 256]; K];
    let mut s = [[0u16; 256]; K];
    for i in 0..K {
        let c = byte_decode(&ct[ul * i..ul * (i + 1)], DU);
        u[i] = decompress_poly(&c, DU);
        ntt(&mut u[i]);
        s[i] = byte_decode(&dk[384 * i..384 * (i + 1)], 12);
    }
    let v = decompress_poly(&byte_decode(&ct[ul * K..], DV), DV);
    let mut su = dot_ntt(&s, &u);
    inv_ntt(&mut su);
    let w = poly_sub(&v, &su);
    byte_encode(&compress_poly(&w, 1), 1).try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pke_roundtrip_and_sizes() {
        let (ek, dk) = keygen(&[1u8; 32]);
        assert_eq!(ek.len(), 1184);
        assert_eq!(dk.len(), 1152);
        let m = *b"thirty-two byte message for kem!";
        let ct = encrypt(&ek, &m, &[2u8; 32]);
        assert_eq!(ct.len(), 1088);
        assert_eq!(decrypt(&dk, &ct), m);
    }
}
