//! Z_q[X]/(X^256 + 1), q = 3329 위의 NTT (FIPS 203 알고리즘 9–12)

pub const Q: u32 = 3329;
pub const ZETA: u32 = 17; // 원시 256차 단위근
pub type Poly = [u16; 256];

fn pow(mut b: u32, mut e: u32) -> u32 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % Q;
        }
        b = b * b % Q;
        e >>= 1;
    }
    r
}

fn bitrev7(i: u32) -> u32 {
    (i as u8).reverse_bits() as u32 >> 1
}

/// zetas[i] = 17^BitRev7(i) mod q
pub fn zetas() -> [u16; 128] {
    let mut z = [0u16; 128];
    for (i, zi) in z.iter_mut().enumerate() {
        *zi = pow(ZETA, bitrev7(i as u32)) as u16;
    }
    z
}

fn sub(a: u16, b: u16) -> u16 {
    ((a as u32 + Q - b as u32) % Q) as u16
}
fn add(a: u16, b: u16) -> u16 {
    ((a as u32 + b as u32) % Q) as u16
}
fn mul(a: u16, b: u16) -> u16 {
    (a as u32 * b as u32 % Q) as u16
}

/// 정방향 NTT: 쿨리–터키 나비, 7층
pub fn ntt(f: &mut Poly) {
    let z = zetas();
    let mut i = 1;
    let mut len = 128;
    while len >= 2 {
        for start in (0..256).step_by(2 * len) {
            let zeta = z[i];
            i += 1;
            for j in start..start + len {
                let t = mul(zeta, f[j + len]);
                f[j + len] = sub(f[j], t);
                f[j] = add(f[j], t);
            }
        }
        len /= 2;
    }
}

/// 역 NTT: 젠틀먼–샌드 나비, 끝에 128^-1 = 3303 곱
pub fn inv_ntt(f: &mut Poly) {
    let z = zetas();
    let mut i = 127;
    let mut len = 2;
    while len <= 128 {
        for start in (0..256).step_by(2 * len) {
            let zeta = z[i];
            i -= 1;
            for j in start..start + len {
                let t = f[j];
                f[j] = add(t, f[j + len]);
                f[j + len] = mul(zeta, sub(f[j + len], t));
            }
        }
        len *= 2;
    }
    for x in f.iter_mut() {
        *x = mul(*x, 3303);
    }
}

/// NTT 영역 곱: 128개의 1차 다항식 곱 mod (X^2 - gamma_i)
pub fn mul_ntt(f: &Poly, g: &Poly) -> Poly {
    let z = zetas();
    let mut h = [0u16; 256];
    for i in 0..128 {
        // gamma_i = 17^(2 BitRev7(i) + 1)
        let gamma = mul(mul(z[i], z[i]), ZETA as u16);
        let (a0, a1) = (f[2 * i], f[2 * i + 1]);
        let (b0, b1) = (g[2 * i], g[2 * i + 1]);
        h[2 * i] = add(mul(a0, b0), mul(mul(a1, b1), gamma));
        h[2 * i + 1] = add(mul(a0, b1), mul(a1, b0));
    }
    h
}

/// 비교용 교과서 곱셈 O(n^2): X^256 = -1 로 감는다
pub fn mul_schoolbook(f: &Poly, g: &Poly) -> Poly {
    let mut h = [0u16; 256];
    for i in 0..256 {
        for j in 0..256 {
            let p = mul(f[i], g[j]);
            let k = (i + j) % 256;
            h[k] = if i + j < 256 {
                add(h[k], p)
            } else {
                sub(h[k], p)
            };
        }
    }
    h
}

pub fn poly_add(f: &Poly, g: &Poly) -> Poly {
    let mut h = [0u16; 256];
    for i in 0..256 {
        h[i] = add(f[i], g[i]);
    }
    h
}

pub fn poly_sub(f: &Poly, g: &Poly) -> Poly {
    let mut h = [0u16; 256];
    for i in 0..256 {
        h[i] = sub(f[i], g[i]);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pseudo(seed: u32) -> Poly {
        let mut p = [0u16; 256];
        let mut x = seed;
        for c in p.iter_mut() {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
            *c = ((x >> 8) % Q) as u16;
        }
        p
    }

    #[test]
    fn zeta_is_primitive_256th_root() {
        assert_eq!(pow(17, 128), Q - 1); // 17^128 = -1
        assert_eq!(pow(17, 256), 1);
        let z = zetas();
        assert_eq!(&z[..4], &[1, 1729, 2580, 3289]);
    }

    #[test]
    fn ntt_roundtrip() {
        let f = pseudo(1);
        let mut g = f;
        ntt(&mut g);
        assert_ne!(f, g);
        inv_ntt(&mut g);
        assert_eq!(f, g);
    }

    #[test]
    fn ntt_mul_matches_schoolbook() {
        let (f, g) = (pseudo(2), pseudo(3));
        let (mut fh, mut gh) = (f, g);
        ntt(&mut fh);
        ntt(&mut gh);
        let mut h = mul_ntt(&fh, &gh);
        inv_ntt(&mut h);
        assert_eq!(h, mul_schoolbook(&f, &g));
    }

    #[test]
    fn negacyclic_wrap() {
        // X^255 * X = X^256 = -1
        let mut a = [0u16; 256];
        let mut b = [0u16; 256];
        a[255] = 1;
        b[1] = 1;
        let h = mul_schoolbook(&a, &b);
        assert_eq!(h[0], (Q - 1) as u16);
    }
}
