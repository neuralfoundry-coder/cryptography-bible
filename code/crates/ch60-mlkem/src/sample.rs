//! 해시 함수와 샘플링 (FIPS 203 4.1, 4.2.2절)
use crate::ntt::{Poly, Q};
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::{Digest, Sha3_256, Sha3_512, Shake128, Shake256};

pub fn h(x: &[u8]) -> [u8; 32] {
    Sha3_256::digest(x).into()
}

/// G(c) = SHA3-512(c) 를 두 32바이트로 나눈다
pub fn g(x: &[u8]) -> ([u8; 32], [u8; 32]) {
    let o = Sha3_512::digest(x);
    let mut a = [0u8; 32];
    let mut b = [0u8; 32];
    a.copy_from_slice(&o[..32]);
    b.copy_from_slice(&o[32..]);
    (a, b)
}

pub fn shake256(parts: &[&[u8]], out: &mut [u8]) {
    let mut s = Shake256::default();
    for p in parts {
        s.update(p);
    }
    s.finalize_xof().read(out);
}

/// J(s) = SHAKE256(s, 32): 암묵적 거부 키
pub fn j(z: &[u8], c: &[u8]) -> [u8; 32] {
    let mut o = [0u8; 32];
    shake256(&[z, c], &mut o);
    o
}

/// PRF_eta(s, b) = SHAKE256(s || b, 64 eta)
pub fn prf(eta: usize, s: &[u8; 32], b: u8) -> Vec<u8> {
    let mut o = vec![0u8; 64 * eta];
    shake256(&[s, &[b]], &mut o);
    o
}

/// SampleNTT: SHAKE128(rho || j || i) 에서 거부 샘플링
pub fn sample_ntt(rho: &[u8; 32], j: u8, i: u8) -> Poly {
    let mut x = Shake128::default();
    x.update(rho);
    x.update(&[j, i]);
    let mut rd = x.finalize_xof();
    let mut a = [0u16; 256];
    let mut n = 0;
    let mut c = [0u8; 3];
    while n < 256 {
        rd.read(&mut c);
        let d1 = c[0] as u32 + 256 * (c[1] as u32 & 15);
        let d2 = (c[1] as u32 >> 4) + 16 * c[2] as u32;
        if d1 < Q {
            a[n] = d1 as u16;
            n += 1;
        }
        if d2 < Q && n < 256 {
            a[n] = d2 as u16;
            n += 1;
        }
    }
    a
}

/// 중심 이항 분포 CBD_eta: (a1+..+a_eta) - (b1+..+b_eta)
pub fn cbd(eta: usize, bytes: &[u8]) -> Poly {
    let bit = |k: usize| ((bytes[k / 8] >> (k % 8)) & 1) as u32;
    let mut f = [0u16; 256];
    for (i, c) in f.iter_mut().enumerate() {
        let x: u32 = (0..eta).map(|t| bit(2 * i * eta + t)).sum();
        let y: u32 = (0..eta).map(|t| bit(2 * i * eta + eta + t)).sum();
        *c = ((x + Q - y) % Q) as u16;
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cbd2_range_and_shape() {
        let mut buf = vec![0u8; 128];
        shake256(&[b"cbd"], &mut buf);
        let f = cbd(2, &buf);
        let mut hist = [0usize; 5];
        for &c in f.iter() {
            let v = if c > 1664 { c as i32 - 3329 } else { c as i32 };
            assert!((-2..=2).contains(&v));
            hist[(v + 2) as usize] += 1;
        }
        // 기댓값 비율 1:4:6:4:1 -> 가운데가 가장 많다
        assert!(hist[2] > hist[0] && hist[2] > hist[4]);
    }

    #[test]
    fn sample_ntt_uniform_range() {
        let a = sample_ntt(&[7u8; 32], 0, 1);
        assert!(a.iter().all(|&x| (x as u32) < Q));
        assert_ne!(a, sample_ntt(&[7u8; 32], 1, 0));
    }
}
