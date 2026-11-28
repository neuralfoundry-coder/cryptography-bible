//! 31장 테스트 모음 (책 본문에는 싣지 않는다)

mod prime {
    use crate::prime::*;
    #[allow(unused_imports)]
    use num_bigint::BigUint;
    #[allow(unused_imports)]
    use num_integer::Integer;
    #[allow(unused_imports)]
    use num_traits::One;
    use rand::{rngs::StdRng, SeedableRng};
    #[allow(unused_imports)]
    use rsa::{RsaPrivateKey, RsaPublicKey};

    #[test]
    fn known_primes_and_carmichael() {
        let mut rng = StdRng::seed_from_u64(1);
        // 2^127 - 1 은 메르센 소수
        let m127 = (BigUint::one() << 127u32) - 1u32;
        assert!(is_probable_prime(&m127, 20, &mut rng));
        // 561 = 3*11*17 카마이클 수, 페르마 판정은 속는다
        let c = BigUint::from(561u32);
        assert!(!is_probable_prime(&c, 20, &mut rng));
        let big_c = BigUint::from(3_215_031_751u64); // 강한 유사소수
        assert!(!is_probable_prime(&big_c, 20, &mut rng));
    }

    #[test]
    fn generated_prime_has_exact_bits() {
        let mut rng = StdRng::seed_from_u64(2);
        let p = gen_prime(256, &mut rng);
        assert_eq!(p.bits(), 256);
    }
}

mod textbook {
    use crate::textbook::*;
    #[allow(unused_imports)]
    use num_bigint::BigUint;
    #[allow(unused_imports)]
    use num_integer::Integer;
    #[allow(unused_imports)]
    use num_traits::One;
    use rand::{rngs::StdRng, SeedableRng};
    #[allow(unused_imports)]
    use rsa::{RsaPrivateKey, RsaPublicKey};

    #[test]
    fn classic_textbook_example() {
        // p=61, q=53, e=17: 널리 인용되는 손 계산 예
        let sk = from_primes(
            BigUint::from(61u32),
            BigUint::from(53u32),
            BigUint::from(17u32),
        )
        .unwrap();
        assert_eq!(sk.n, BigUint::from(3233u32));
        // λ(3233) = lcm(60, 52) = 780 이므로 d = 413
        assert_eq!(sk.d, BigUint::from(413u32));
        let c = encrypt(&sk.public(), &BigUint::from(65u32));
        assert_eq!(c, BigUint::from(2790u32));
        assert_eq!(decrypt(&sk, &c), BigUint::from(65u32));
        assert_eq!(decrypt_crt(&sk, &c), BigUint::from(65u32));
    }

    #[test]
    fn random_1024_bit_key() {
        let mut rng = StdRng::seed_from_u64(31);
        let sk = generate(1024, &mut rng);
        let pk = sk.public();
        let m = BigUint::from(0xC0FFEEu32) << 500u32;
        let c = encrypt(&pk, &m);
        assert_eq!(decrypt(&sk, &c), m);
        assert_eq!(decrypt_crt(&sk, &c), m);
        // e*d ≡ 1 (mod λ(n))
        let lam = (&sk.p - 1u32).lcm(&(&sk.q - 1u32));
        assert!((&sk.e * &sk.d % lam).is_one());
    }

    #[test]
    fn multiplicative_homomorphism() {
        let mut rng = StdRng::seed_from_u64(7);
        let sk = generate(512, &mut rng);
        let pk = sk.public();
        let (a, b) = (BigUint::from(12345u32), BigUint::from(678u32));
        let ca = encrypt(&pk, &a);
        let cb = encrypt(&pk, &b);
        let prod = ca * cb % &pk.n;
        assert_eq!(decrypt(&sk, &prod), a * b);
    }
}

mod oaep {
    use crate::oaep::*;
    use crate::textbook::generate;
    #[allow(unused_imports)]
    use num_bigint::BigUint;
    #[allow(unused_imports)]
    use num_integer::Integer;
    #[allow(unused_imports)]
    use num_traits::One;
    use rand::{rngs::StdRng, SeedableRng};
    #[allow(unused_imports)]
    use rsa::{RsaPrivateKey, RsaPublicKey};

    #[test]
    fn encode_decode_roundtrip() {
        let seed = [7u8; HLEN];
        let em = encode(b"hello", b"", 128, &seed).unwrap();
        assert_eq!(em.len(), 128);
        assert_eq!(em[0], 0);
        assert_eq!(decode(&em, b"", 128).unwrap(), b"hello");
        assert!(decode(&em, b"other label", 128).is_none());
    }

    #[test]
    fn length_limit() {
        // k=128: 최대 128 - 66 = 62 바이트
        let seed = [0u8; HLEN];
        assert!(encode(&[1u8; 62], b"", 128, &seed).is_some());
        assert!(encode(&[1u8; 63], b"", 128, &seed).is_none());
    }

    #[test]
    fn rsa_oaep_roundtrip_and_randomized() {
        let mut rng = StdRng::seed_from_u64(310);
        let sk = generate(1024, &mut rng);
        let pk = sk.public();
        let c1 = rsa_oaep_encrypt(&pk, b"attack", b"", &mut rng).unwrap();
        let c2 = rsa_oaep_encrypt(&pk, b"attack", b"", &mut rng).unwrap();
        assert_ne!(c1, c2); // 확률적 암호화
        let m = rsa_oaep_decrypt(&sk, &c1, b"").unwrap();
        assert_eq!(m, b"attack");
        let mut bad = c1.clone();
        bad[50] ^= 1;
        assert!(rsa_oaep_decrypt(&sk, &bad, b"").is_none());
    }
}

mod pss {
    use crate::pss::*;
    use crate::textbook::generate;
    #[allow(unused_imports)]
    use num_bigint::BigUint;
    #[allow(unused_imports)]
    use num_integer::Integer;
    #[allow(unused_imports)]
    use num_traits::One;
    use rand::{rngs::StdRng, SeedableRng};
    #[allow(unused_imports)]
    use rsa::{RsaPrivateKey, RsaPublicKey};

    #[test]
    fn pss_sign_verify() {
        let mut rng = StdRng::seed_from_u64(311);
        let sk = generate(1024, &mut rng);
        let pk = sk.public();
        let s1 = sign(&sk, b"pay 100", &mut rng);
        let s2 = sign(&sk, b"pay 100", &mut rng);
        assert_ne!(s1, s2); // 솔트 덕분에 매번 다르다
        assert!(verify(&pk, b"pay 100", &s1));
        assert!(verify(&pk, b"pay 100", &s2));
        assert!(!verify(&pk, b"pay 900", &s1));
    }
}

mod real {
    use crate::real::*;
    use crate::{oaep, pss, textbook};
    #[allow(unused_imports)]
    use num_bigint::BigUint;
    #[allow(unused_imports)]
    use num_integer::Integer;
    #[allow(unused_imports)]
    use num_traits::One;
    use rand::{rngs::StdRng, SeedableRng};
    #[allow(unused_imports)]
    use rsa::{RsaPrivateKey, RsaPublicKey};

    #[test]
    fn crate_only_2048() {
        let mut rng = StdRng::seed_from_u64(2048);
        let sk = RsaPrivateKey::new(&mut rng, 2048).unwrap();
        let pk = RsaPublicKey::from(&sk);
        let ct = oaep_encrypt(&pk, b"secret", &mut rng);
        assert_eq!(ct.len(), 256);
        assert_eq!(oaep_decrypt(&sk, &ct).unwrap(), b"secret");
        let sig = pss_sign(&sk, b"msg", &mut rng);
        assert!(pss_verify(&pk, b"msg", &sig));
        assert!(!pss_verify(&pk, b"msg!", &sig));
    }

    #[test]
    fn interop_with_our_implementation() {
        let mut rng = StdRng::seed_from_u64(3131);
        let ours = textbook::generate(1024, &mut rng);
        let theirs = to_crate_key(&ours);
        let their_pk = RsaPublicKey::from(&theirs);
        // 크레이트가 암호화 → 우리가 복호
        let ct = oaep_encrypt(&their_pk, b"interop", &mut rng);
        let m = oaep::rsa_oaep_decrypt(&ours, &ct, b"").unwrap();
        assert_eq!(m, b"interop");
        // 우리가 암호화 → 크레이트가 복호
        let pk = ours.public();
        let ct = oaep::rsa_oaep_encrypt(&pk, b"back", b"", &mut rng);
        let m = oaep_decrypt(&theirs, &ct.unwrap()).unwrap();
        assert_eq!(m, b"back");
        // PSS 양방향
        let sig = pss::sign(&ours, b"doc", &mut rng);
        assert!(pss_verify(&their_pk, b"doc", &sig));
        let sig = pss_sign(&theirs, b"doc", &mut rng);
        assert!(pss::verify(&pk, b"doc", &sig));
    }
}
