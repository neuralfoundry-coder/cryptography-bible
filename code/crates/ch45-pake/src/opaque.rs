//! 실전: opaque-ke 4 로 OPAQUE(RFC 9807) 등록·로그인.
use opaque_ke::argon2::Argon2;
use opaque_ke::ciphersuite::CipherSuite;
use opaque_ke::errors::ProtocolError;
use opaque_ke::rand::rngs::OsRng;
use opaque_ke::{
    ClientLogin, ClientLoginFinishParameters, ClientRegistration,
    ClientRegistrationFinishParameters, ServerLogin, ServerLoginParameters,
    ServerRegistration, ServerSetup,
};

/// OPRF·키 교환·키 늘이기 함수(KSF)를 고르는 묶음.
pub struct Suite;
impl CipherSuite for Suite {
    type OprfCs = opaque_ke::Ristretto255;
    type KeyExchange =
        opaque_ke::TripleDh<opaque_ke::Ristretto255, sha2::Sha512>;
    type Ksf = Argon2<'static>;
}

/// 서버에 저장되는 것: 비밀번호도, 비밀번호 해시도 아니다.
pub type PasswordFile = ServerRegistration<Suite>;

/// 등록: 메시지 3개(요청 → 응답 → 업로드).
pub fn register(
    setup: &ServerSetup<Suite>,
    user: &[u8],
    pw: &[u8],
) -> Result<(PasswordFile, Vec<u8>), ProtocolError> {
    let mut rng = OsRng;
    let c1 = ClientRegistration::<Suite>::start(&mut rng, pw)?;
    let s1 = ServerRegistration::<Suite>::start(setup, c1.message, user)?;
    let c2 = c1.state.finish(
        &mut rng,
        pw,
        s1.message,
        ClientRegistrationFinishParameters::default(),
    )?;
    let file = ServerRegistration::<Suite>::finish(c2.message);
    Ok((file, c2.export_key.to_vec()))
}

/// 로그인 결과: 양쪽 세션 키와 클라이언트 export_key.
pub struct LoginOutcome {
    pub client_key: Vec<u8>,
    pub server_key: Vec<u8>,
    pub export_key: Vec<u8>,
}

/// 로그인: 메시지 3개(KE1 → KE2 → KE3).
/// file 이 None 이면 서버는 가짜 응답을 만든다(계정 열거 방지).
pub fn login(
    setup: &ServerSetup<Suite>,
    file: Option<PasswordFile>,
    user: &[u8],
    pw: &[u8],
) -> Result<LoginOutcome, ProtocolError> {
    let mut rng = OsRng;
    let c1 = ClientLogin::<Suite>::start(&mut rng, pw)?;
    let s1 = ServerLogin::start(
        &mut rng,
        setup,
        file,
        c1.message,
        user,
        ServerLoginParameters::default(),
    )?;
    let c2 = c1.state.finish(
        &mut rng,
        pw,
        s1.message,
        ClientLoginFinishParameters::default(),
    )?;
    let s2 = s1
        .state
        .finish(c2.message, ServerLoginParameters::default())?;
    Ok(LoginOutcome {
        client_key: c2.session_key.to_vec(),
        server_key: s2.session_key.to_vec(),
        export_key: c2.export_key.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> ServerSetup<Suite> {
        ServerSetup::<Suite>::new(&mut OsRng)
    }

    #[test]
    fn register_then_login() {
        let s = setup();
        let (file, ek) = register(&s, b"alice", b"hunter2").unwrap();
        let out = login(&s, Some(file), b"alice", b"hunter2").unwrap();
        assert_eq!(out.client_key, out.server_key);
        // export_key 는 로그인마다 같다(클라이언트 측 암호화 키로 쓴다).
        assert_eq!(out.export_key, ek);
    }

    #[test]
    fn wrong_password_fails_on_client() {
        let s = setup();
        let (file, _) = register(&s, b"alice", b"hunter2").unwrap();
        let r = login(&s, Some(file), b"alice", b"hunter3");
        assert!(r.is_err());
    }

    #[test]
    fn unknown_user_gets_fake_response() {
        let s = setup();
        // 서버는 오류 없이 응답하고, 실패는 클라이언트에서 난다.
        let r = login(&s, None, b"mallory", b"guess");
        assert!(r.is_err());
    }

    #[test]
    fn file_is_bound_to_identity() {
        let s = setup();
        let (file, _) = register(&s, b"alice", b"pw").unwrap();
        let r = login(&s, Some(file), b"bob", b"pw");
        assert!(r.is_err());
    }
}
