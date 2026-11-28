//! Paillier 암호 (1999). g = n + 1 인 단순화 판.
use num_bigint::{BigUint, RandBigInt};
use num_integer::Integer;
use num_traits::One;
use rand::Rng;

pub struct PublicKey {
    pub n: BigUint,
    pub n2: BigUint,
}
pub struct SecretKey {
    lambda: BigUint,
    mu: BigUint,
}

/// 밀러–라빈 소수 판정 (2장).
fn is_prime<R: Rng>(n: &BigUint, rng: &mut R) -> bool {
    let two = BigUint::from(2u8);
    if *n < BigUint::from(4u8) {
        return *n >= two;
    }
    if n.is_even() {
        return false;
    }
    let one = BigUint::one();
    let m = n - &one;
    let s = m.trailing_zeros().unwrap();
    let d = &m >> s;
    'w: for _ in 0..40 {
        let a = rng.gen_biguint_range(&two, &m);
        let mut x = a.modpow(&d, n);
        if x == one || x == m {
            continue;
        }
        for _ in 1..s {
            x = x.modpow(&two, n);
            if x == m {
                continue 'w;
            }
        }
        return false;
    }
    true
}

fn gen_prime<R: Rng>(bits: u64, rng: &mut R) -> BigUint {
    loop {
        let mut p = rng.gen_biguint(bits);
        p.set_bit(bits - 1, true); // 정확히 bits 비트
        p.set_bit(0, true); // 홀수
        if is_prime(&p, rng) {
            return p;
        }
    }
}

/// bits 비트 소수 두 개로 키를 만든다 (n 은 약 2*bits 비트).
pub fn keygen<R: Rng>(bits: u64, rng: &mut R) -> (PublicKey, SecretKey) {
    loop {
        let p = gen_prime(bits, rng);
        let q = gen_prime(bits, rng);
        if p == q {
            continue;
        }
        let n = &p * &q;
        let one = BigUint::one();
        let lambda = (&p - &one).lcm(&(&q - &one));
        // g = n+1 이면 L(g^lambda mod n^2) = lambda mod n.
        let mu = match lambda.modinv(&n) {
            Some(m) => m,
            None => continue,
        };
        let n2 = &n * &n;
        return (PublicKey { n, n2 }, SecretKey { lambda, mu });
    }
}

impl PublicKey {
    /// c = (1 + n)^m r^n = (1 + m n) r^n  (mod n^2).
    pub fn encrypt<R: Rng>(&self, m: &BigUint, rng: &mut R) -> BigUint {
        let r = loop {
            let r = rng.gen_biguint_below(&self.n);
            if r.gcd(&self.n).is_one() {
                break r;
            }
        };
        let gm = (BigUint::one() + m * &self.n) % &self.n2;
        gm * r.modpow(&self.n, &self.n2) % &self.n2
    }
    /// E(a) * E(b) = E(a + b).
    pub fn add(&self, c1: &BigUint, c2: &BigUint) -> BigUint {
        c1 * c2 % &self.n2
    }
    /// E(a)^k = E(k a).
    pub fn mul_plain(&self, c: &BigUint, k: &BigUint) -> BigUint {
        c.modpow(k, &self.n2)
    }
    /// 평문을 바꾸지 않고 r^n 을 곱해 겉모습만 새로 바꾼다.
    pub fn rerandomize<R: Rng>(&self, c: &BigUint, rng: &mut R) -> BigUint {
        let zero = self.encrypt(&BigUint::from(0u8), rng);
        self.add(c, &zero)
    }
}

impl SecretKey {
    /// m = L(c^lambda mod n^2) * mu mod n, L(x) = (x-1)/n.
    pub fn decrypt(&self, pk: &PublicKey, c: &BigUint) -> BigUint {
        let x = c.modpow(&self.lambda, &pk.n2);
        let l = (x - BigUint::one()) / &pk.n;
        l * &self.mu % &pk.n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn additive_homomorphism() {
        let mut rng = StdRng::seed_from_u64(56);
        let (pk, sk) = keygen(256, &mut rng);
        let a = BigUint::from(123_456u32);
        let b = BigUint::from(654_321u32);
        let ca = pk.encrypt(&a, &mut rng);
        let cb = pk.encrypt(&b, &mut rng);
        assert_eq!(sk.decrypt(&pk, &pk.add(&ca, &cb)), &a + &b);
        let k = BigUint::from(1000u32);
        assert_eq!(sk.decrypt(&pk, &pk.mul_plain(&ca, &k)), &a * &k);
        let cr = pk.rerandomize(&ca, &mut rng);
        assert_ne!(cr, ca);
        assert_eq!(sk.decrypt(&pk, &cr), a);
    }

    #[test]
    fn encrypted_tally() {
        // 유권자 10명의 찬성(1)/반대(0)를 암호문 상태로 합산.
        let mut rng = StdRng::seed_from_u64(7);
        let (pk, sk) = keygen(256, &mut rng);
        let votes = [1u8, 0, 1, 1, 0, 1, 1, 1, 0, 1];
        let mut acc = pk.encrypt(&BigUint::from(0u8), &mut rng);
        for v in votes {
            let c = pk.encrypt(&BigUint::from(v), &mut rng);
            acc = pk.add(&acc, &c);
        }
        assert_eq!(sk.decrypt(&pk, &acc), BigUint::from(7u8));
    }

    #[test]
    fn wraps_mod_n() {
        let mut rng = StdRng::seed_from_u64(1);
        let (pk, sk) = keygen(128, &mut rng);
        let a = &pk.n - BigUint::one();
        let c = pk.add(
            &pk.encrypt(&a, &mut rng),
            &pk.encrypt(&BigUint::from(2u8), &mut rng),
        );
        assert_eq!(sk.decrypt(&pk, &c), BigUint::one()); // n-1+2 = 1
    }
}
