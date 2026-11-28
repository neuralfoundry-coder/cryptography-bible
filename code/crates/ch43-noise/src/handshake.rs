//! Noise_XX / Noise_IK 핸드셰이크와 전송 단계.
use snow::{Builder, HandshakeState, TransportState};

pub const XX: &str = "Noise_XX_25519_ChaChaPoly_BLAKE2s";
pub const IK: &str = "Noise_IK_25519_ChaChaPoly_BLAKE2s";

/// 정적 키 쌍 (비밀, 공개) 생성.
pub fn keypair(pattern: &str) -> (Vec<u8>, Vec<u8>) {
    let kp = Builder::new(pattern.parse().unwrap())
        .generate_keypair()
        .unwrap();
    (kp.private, kp.public)
}

/// 한 쪽이 메시지를 쓰고 다른 쪽이 읽는다.
/// 반환값: 와이어에 실린 바이트 수.
pub fn step(
    from: &mut HandshakeState,
    to: &mut HandshakeState,
    payload: &[u8],
) -> Result<(usize, Vec<u8>), snow::Error> {
    let mut wire = [0u8; 1024];
    let mut out = [0u8; 1024];
    let n = from.write_message(payload, &mut wire)?;
    let m = to.read_message(&wire[..n], &mut out)?;
    Ok((n, out[..m].to_vec()))
}

/// XX: 서로의 정적 키를 모르는 상태에서 시작한다.
/// -> e / <- e, ee, s, es / -> s, se
pub fn run_xx(
    i_static: &[u8],
    r_static: &[u8],
) -> Result<(TransportState, TransportState, Vec<usize>), snow::Error> {
    let p = XX.parse()?;
    let mut ini = Builder::new(p)
        .local_private_key(i_static)
        .build_initiator()?;
    let p = XX.parse()?;
    let mut res = Builder::new(p)
        .local_private_key(r_static)
        .build_responder()?;
    let mut sizes = Vec::new();
    sizes.push(step(&mut ini, &mut res, b"")?.0);
    sizes.push(step(&mut res, &mut ini, b"")?.0);
    sizes.push(step(&mut ini, &mut res, b"")?.0);
    Ok((
        ini.into_transport_mode()?,
        res.into_transport_mode()?,
        sizes,
    ))
}

/// IK: 개시자가 응답자의 정적 공개키를 미리 안다.
/// <- s / ... / -> e, es, s, ss / <- e, ee, se
pub fn run_ik(
    i_static: &[u8],
    r_static: &[u8],
    r_public: &[u8],
    early: &[u8],
) -> Result<(TransportState, TransportState, Vec<u8>), snow::Error> {
    let p = IK.parse()?;
    let mut ini = Builder::new(p)
        .local_private_key(i_static)
        .remote_public_key(r_public)
        .build_initiator()?;
    let p = IK.parse()?;
    let mut res = Builder::new(p)
        .local_private_key(r_static)
        .build_responder()?;
    // 첫 메시지부터 암호화된 페이로드(0-RTT 데이터)
    let (_, got) = step(&mut ini, &mut res, early)?;
    step(&mut res, &mut ini, b"")?;
    Ok((ini.into_transport_mode()?, res.into_transport_mode()?, got))
}

/// 전송 단계: 한 방향으로 메시지 하나를 보낸다.
pub fn send(
    a: &mut TransportState,
    b: &mut TransportState,
    msg: &[u8],
) -> Result<Vec<u8>, snow::Error> {
    let mut wire = [0u8; 1024];
    let mut out = [0u8; 1024];
    let n = a.write_message(msg, &mut wire)?;
    let m = b.read_message(&wire[..n], &mut out)?;
    Ok(out[..m].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xx_mutual_auth() {
        let (is, ip) = keypair(XX);
        let (rs, rp) = keypair(XX);
        let (mut i, mut r, sizes) = run_xx(&is, &rs).unwrap();
        // 각자 상대의 정적 공개키를 알게 된다
        assert_eq!(i.get_remote_static().unwrap(), &rp[..]);
        assert_eq!(r.get_remote_static().unwrap(), &ip[..]);
        // e=32, e+enc(s)+tag=32+48+16, enc(s)+tag=48+16
        assert_eq!(sizes, vec![32, 96, 64]);
        assert_eq!(send(&mut i, &mut r, b"ping").unwrap(), b"ping");
        assert_eq!(send(&mut r, &mut i, b"pong").unwrap(), b"pong");
    }

    #[test]
    fn ik_zero_rtt_payload() {
        let (is, _) = keypair(IK);
        let (rs, rp) = keypair(IK);
        let (mut i, mut r, early) =
            run_ik(&is, &rs, &rp, b"hello").unwrap();
        assert_eq!(early, b"hello");
        assert_eq!(send(&mut i, &mut r, b"data").unwrap(), b"data");
    }

    #[test]
    fn ik_wrong_responder_key_fails() {
        let (is, _) = keypair(IK);
        let (rs, _) = keypair(IK);
        let (_, other) = keypair(IK);
        // 개시자가 엉뚱한 공개키를 믿으면 첫 메시지 복호화 실패
        assert!(run_ik(&is, &rs, &other, b"x").is_err());
    }

    #[test]
    fn tampered_transport_rejected() {
        let (is, _) = keypair(XX);
        let (rs, _) = keypair(XX);
        let (mut i, mut r, _) = run_xx(&is, &rs).unwrap();
        let mut wire = [0u8; 64];
        let mut out = [0u8; 64];
        let n = i.write_message(b"secret", &mut wire).unwrap();
        wire[0] ^= 1;
        assert!(r.read_message(&wire[..n], &mut out).is_err());
    }
}
