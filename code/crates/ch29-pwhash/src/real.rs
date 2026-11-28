//! 실전: argon2 / scrypt / pbkdf2 크레이트.
use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier,
    SaltString,
};
use argon2::{Algorithm, Argon2, Params, Version};

/// OWASP 권장 최소값 중 하나: m=19456 KiB, t=2, p=1.
pub fn owasp_argon2() -> Argon2<'static> {
    let p = Params::new(19_456, 2, 1, None).expect("params");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, p)
}

/// 가입: PHC 문자열($argon2id$v=19$...)을 돌려준다.
pub fn register(pw: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    owasp_argon2()
        .hash_password(pw.as_bytes(), &salt)
        .expect("hash")
        .to_string()
}

/// 로그인: 저장된 문자열의 매개변수로 다시 계산해 비교.
pub fn login(pw: &str, stored: &str) -> bool {
    let Ok(h) = PasswordHash::new(stored) else {
        return false;
    };
    Argon2::default().verify_password(pw.as_bytes(), &h).is_ok()
}

/// 매개변수가 현재 정책보다 약하면 재해싱이 필요하다.
pub fn needs_rehash(stored: &str) -> bool {
    let Ok(h) = PasswordHash::new(stored) else {
        return true;
    };
    let Ok(p) = Params::try_from(&h) else {
        return true;
    };
    h.algorithm.as_str() != "argon2id"
        || p.m_cost() < 19_456
        || p.t_cost() < 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn register_and_login() {
        let s = register("correct horse battery staple");
        assert!(s.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
        assert!(login("correct horse battery staple", &s));
        assert!(!login("Correct horse battery staple", &s));
        assert!(!needs_rehash(&s));
        // 같은 암호라도 솔트가 달라 문자열이 다르다
        assert_ne!(s, register("correct horse battery staple"));
    }

    // RFC 9106 5.3절 Argon2id 테스트 벡터
    #[test]
    fn rfc9106_argon2id() {
        let secret = [3u8; 8];
        let a = Argon2::new_with_secret(
            &secret,
            Algorithm::Argon2id,
            Version::V0x13,
            argon2::ParamsBuilder::new()
                .m_cost(32)
                .t_cost(3)
                .p_cost(4)
                .output_len(32)
                .data(argon2::AssociatedData::new(&[4u8; 12]).unwrap())
                .build()
                .unwrap(),
        )
        .unwrap();
        let mut out = [0u8; 32];
        a.hash_password_into(&[1u8; 32], &[2u8; 16], &mut out)
            .unwrap();
        let want = hex!(
            "0d640df58d78766c08c037a34a8b53c9"
            "d01ef0452d75b65eb52520e96b01e659"
        );
        assert_eq!(out, want);
    }

    // RFC 7914 12절 scrypt 첫 벡터 (N=16, r=1, p=1)
    #[test]
    fn rfc7914_scrypt() {
        let p = scrypt::Params::new(4, 1, 1, 64).unwrap();
        let mut out = [0u8; 64];
        scrypt::scrypt(b"", b"", &p, &mut out).unwrap();
        let want = hex!(
            "77d6576238657b203b19ca42c18a0497"
            "f16b4844e3074ae8dfdffa3fede21442"
            "fcd0069ded0948f8326a753a0fc81f17"
            "e8d3e0fb2e0d3628cf35e20c38d18906"
        );
        assert_eq!(out, want);
    }

    #[test]
    fn weak_hash_flagged() {
        // 옛 정책(m=4096, t=3)으로 만든 해시
        let p = Params::new(4096, 3, 1, None).unwrap();
        let a = Argon2::new(Algorithm::Argon2id, Version::V0x13, p);
        let salt = SaltString::generate(&mut OsRng);
        let s = a.hash_password(b"pw", &salt).unwrap().to_string();
        assert!(login("pw", &s));
        assert!(needs_rehash(&s));
    }
}
