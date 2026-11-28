//! RFC 8446 7.1절 키 스케줄(SHA-256 암호군).
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

pub type Secret = [u8; 32];

/// HKDF-Extract(salt, IKM) -> PRK
pub fn extract(salt: &[u8], ikm: &[u8]) -> Secret {
    let (prk, _) = Hkdf::<Sha256>::extract(Some(salt), ikm);
    prk.into()
}

/// HkdfLabel 구조체를 직렬화한다.
/// struct { u16 length; opaque label<7..255>;
///          opaque context<0..255>; }
pub fn hkdf_label(len: u16, label: &str, ctx: &[u8]) -> Vec<u8> {
    let full = [b"tls13 ", label.as_bytes()].concat();
    let mut v = Vec::with_capacity(4 + full.len() + ctx.len());
    v.extend_from_slice(&len.to_be_bytes());
    v.push(full.len() as u8);
    v.extend_from_slice(&full);
    v.push(ctx.len() as u8);
    v.extend_from_slice(ctx);
    v
}

/// HKDF-Expand-Label(Secret, Label, Context, Length)
pub fn expand_label(
    secret: &[u8],
    label: &str,
    ctx: &[u8],
    len: usize,
) -> Vec<u8> {
    let hk = Hkdf::<Sha256>::from_prk(secret).expect("PRK 길이");
    let info = hkdf_label(len as u16, label, ctx);
    let mut out = vec![0u8; len];
    hk.expand(&info, &mut out).expect("출력 길이");
    out
}

/// Derive-Secret(Secret, Label, Messages)
/// = Expand-Label(Secret, Label, Hash(Messages), 32)
pub fn derive_secret(
    secret: &[u8],
    label: &str,
    transcript_hash: &[u8],
) -> Secret {
    let v = expand_label(secret, label, transcript_hash, 32);
    v.try_into().unwrap()
}

/// 빈 문자열의 해시. "derived" 단계의 문맥이다.
pub fn empty_hash() -> Secret {
    Sha256::digest(b"").into()
}

/// 1-RTT 전체 핸드셰이크의 비밀값 묶음.
#[derive(Debug)]
pub struct KeySchedule {
    pub early: Secret,
    pub handshake: Secret,
    pub master: Secret,
    pub c_hs: Secret,
    pub s_hs: Secret,
    pub c_ap: Secret,
    pub s_ap: Secret,
    pub exporter: Secret,
}

impl KeySchedule {
    /// psk: 없으면 None(0 32바이트).
    /// th_sh: Hash(ClientHello..ServerHello)
    /// th_sf: Hash(ClientHello..server Finished)
    pub fn new(
        psk: Option<&[u8]>,
        ecdhe: &[u8],
        th_sh: &[u8],
        th_sf: &[u8],
    ) -> Self {
        let zero = [0u8; 32];
        let early = extract(&zero, psk.unwrap_or(&zero));
        let salt = derive_secret(&early, "derived", &empty_hash());
        let handshake = extract(&salt, ecdhe);
        let c_hs = derive_secret(&handshake, "c hs traffic", th_sh);
        let s_hs = derive_secret(&handshake, "s hs traffic", th_sh);
        let salt = derive_secret(&handshake, "derived", &empty_hash());
        let master = extract(&salt, &zero);
        let c_ap = derive_secret(&master, "c ap traffic", th_sf);
        let s_ap = derive_secret(&master, "s ap traffic", th_sf);
        let exporter = derive_secret(&master, "exp master", th_sf);
        KeySchedule {
            early,
            handshake,
            master,
            c_hs,
            s_hs,
            c_ap,
            s_ap,
            exporter,
        }
    }
}

/// 트래픽 비밀에서 AEAD 키(16)와 IV(12)를 뽑는다.
pub fn traffic_keys(secret: &[u8]) -> ([u8; 16], [u8; 12]) {
    let k = expand_label(secret, "key", b"", 16);
    let iv = expand_label(secret, "iv", b"", 12);
    (k.try_into().unwrap(), iv.try_into().unwrap())
}

/// Finished = HMAC(finished_key, transcript_hash)
pub fn finished(base: &[u8], transcript_hash: &[u8]) -> Secret {
    let fk = expand_label(base, "finished", b"", 32);
    let mut mac = Hmac::<Sha256>::new_from_slice(&fk).unwrap();
    mac.update(transcript_hash);
    mac.finalize().into_bytes().into()
}

/// KeyUpdate: 다음 세대 트래픽 비밀.
pub fn next_traffic_secret(cur: &[u8]) -> Secret {
    let v = expand_label(cur, "traffic upd", b"", 32);
    v.try_into().unwrap()
}

/// 전사 해시: 핸드셰이크 메시지들을 이어 붙여 해시.
pub fn transcript(msgs: &[&[u8]]) -> Secret {
    let mut h = Sha256::new();
    for m in msgs {
        h.update(m);
    }
    h.finalize().into()
}
