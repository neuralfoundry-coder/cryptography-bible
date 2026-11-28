//! 32장 테스트 모음 (책 본문에는 싣지 않는다)

mod hastad {
    use crate::hastad::*;
    use crate::keys::keygen;
    #[allow(unused_imports)]
    use num_bigint::{BigInt, BigUint};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn three_recipients_e3() {
        let mut rng = StdRng::seed_from_u64(32);
        let keys: Vec<_> =
            (0..3).map(|_| keygen(1024, 3, &mut rng)).collect();
        let m = BigUint::from_bytes_be(b"launch code: 0000 0000");
        let e = BigUint::from(3u32);
        let ns: Vec<_> = keys.iter().map(|k| k.n.clone()).collect();
        let cs: Vec<_> = ns.iter().map(|n| m.modpow(&e, n)).collect();
        assert_eq!(broadcast_attack(&cs, &ns), m);
    }

    #[test]
    fn tiny_message_no_padding() {
        // m^3 < n 이면 모듈러가 아예 작동하지 않는다.
        let mut rng = StdRng::seed_from_u64(33);
        let k = keygen(1024, 3, &mut rng);
        let m = BigUint::from_bytes_be(b"AES key: 16 bytes");
        let c = m.modpow(&BigUint::from(3u32), &k.n);
        assert_eq!(c.cbrt(), m);
    }
}

mod common_modulus {
    use crate::common_modulus::*;
    use crate::keys::keygen;
    #[allow(unused_imports)]
    use num_bigint::{BigInt, BigUint};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn same_modulus_two_exponents() {
        let mut rng = StdRng::seed_from_u64(320);
        let k = keygen(1024, 65_537, &mut rng);
        let (e1, e2) = (BigUint::from(65_537u32), BigUint::from(17u32));
        let m = BigUint::from_bytes_be(b"meet at dawn");
        let c1 = m.modpow(&e1, &k.n);
        let c2 = m.modpow(&e2, &k.n);
        assert_eq!(recover(&k.n, &e1, &c1, &e2, &c2), m);
    }
}

mod wiener {
    use crate::keys::{modinv, prime_where};
    use crate::wiener::*;
    use num_bigint::RandBigInt;
    #[allow(unused_imports)]
    use num_bigint::{BigInt, BigUint};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn small_private_exponent_is_recovered() {
        let mut rng = StdRng::seed_from_u64(321);
        let p = prime_where(512, &mut rng, |_| true);
        let q = prime_where(512, &mut rng, |_| true);
        let n = &p * &q;
        let phi = (&p - 1u32) * (&q - 1u32);
        // n 은 1024비트 → d 는 254비트 미만이면 안전하지 않다
        let (d, e) = loop {
            let mut d = rng.gen_biguint(200);
            d.set_bit(0, true);
            if let Some(e) = modinv(&d, &phi) {
                break (d, e);
            }
        };
        let (found, _, _) = attack(&e, &n).expect("위너 공격 성공");
        assert_eq!(found, BigInt::from(d));
    }

    #[test]
    fn normal_key_resists() {
        let mut rng = StdRng::seed_from_u64(322);
        let k = crate::keys::keygen(512, 65_537, &mut rng);
        assert!(attack(&k.e, &k.n).is_none());
    }
}

mod factor {
    use crate::factor::*;
    use crate::keys::{is_prime, prime_where};
    #[allow(unused_imports)]
    use num_bigint::{BigInt, BigUint};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn close_primes_fall_to_fermat() {
        let mut rng = StdRng::seed_from_u64(323);
        let p = prime_where(512, &mut rng, |_| true);
        // 나쁜 생성기: p 바로 다음 소수를 q 로
        let mut q = &p + 2u32;
        while !is_prime(&q, &mut rng) {
            q += 2u32;
        }
        let (a, b) = fermat(&(&p * &q), 10).unwrap();
        assert_eq!((a, b), (q, p));
    }

    #[test]
    fn shared_prime_between_devices() {
        let mut rng = StdRng::seed_from_u64(324);
        let mut gen = || prime_where(256, &mut rng, |_| true);
        let (p, q1, q2, r, s) = (gen(), gen(), gen(), gen(), gen());
        // 장치 0 과 2 가 부팅 직후 엔트로피 부족으로 같은 p 를 뽑았다
        let ns = vec![&p * &q1, &r * &s, &p * &q2];
        let hits = shared_primes(&ns);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0], (0, 2, p));
    }
}

mod fault {
    use crate::fault::*;
    use crate::keys::keygen;
    #[allow(unused_imports)]
    use num_bigint::{BigInt, BigUint};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn one_faulty_signature_factors_n() {
        let mut rng = StdRng::seed_from_u64(325);
        let k = keygen(1024, 65_537, &mut rng);
        let m = BigUint::from_bytes_be(b"hash of a document");
        let good = sign_crt(&k, &m, false);
        assert_eq!(good.modpow(&k.e, &k.n), m);
        let bad = sign_crt(&k, &m, true);
        assert_eq!(recover_p(&k.n, &k.e, &m, &bad), k.p);
    }
}

mod bleichenbacher {
    use crate::bleichenbacher::*;
    use crate::keys::keygen;
    #[allow(unused_imports)]
    use num_bigint::{BigInt, BigUint};
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn padding_oracle_recovers_plaintext() {
        let mut rng = StdRng::seed_from_u64(1998);
        let key = keygen(512, 65_537, &mut rng);
        let (n, e) = (key.n.clone(), key.e.clone());
        let k = k_bytes(&n);
        let secret = b"premaster secret!";
        let em = pkcs1_v15_pad(secret, k, &mut rng);
        let c = BigUint::from_bytes_be(&em).modpow(&e, &n);
        let mut oracle = Oracle::new(key);
        let m = attack(&n, &e, &c, &mut oracle);
        let bytes = m.to_bytes_be(); // 앞의 00 은 사라진다
        assert_eq!(&bytes[bytes.len() - secret.len()..], secret);
        println!("오라클 질의 수: {}", oracle.queries);
        assert!(oracle.queries < 1_000_000);
    }
}
