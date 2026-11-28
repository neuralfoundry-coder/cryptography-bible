//! X3DH 키 합의 (원타임 프리키 포함).
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

/// 밥이 서버에 올려 두는 프리키 번들(공개 부분).
pub struct Bundle {
    pub ik: PublicKey,
    pub spk: PublicKey,
    pub opk: Option<PublicKey>,
}

fn kdf(dhs: &[[u8; 32]]) -> [u8; 32] {
    // F = 0xFF * 32 : X25519 용 도메인 구분 접두
    let mut ikm = vec![0xFFu8; 32];
    for d in dhs {
        ikm.extend_from_slice(d);
    }
    let hk = Hkdf::<Sha256>::new(Some(&[0u8; 32]), &ikm);
    let mut sk = [0u8; 32];
    hk.expand(b"X3DH-book", &mut sk).unwrap();
    sk
}

/// 앨리스(개시자): IK_A, EK_A 비밀키와 밥 번들로 SK 계산.
pub fn initiate(
    ik_a: &StaticSecret,
    ek_a: &StaticSecret,
    b: &Bundle,
) -> [u8; 32] {
    let mut d = vec![
        ik_a.diffie_hellman(&b.spk).to_bytes(),
        ek_a.diffie_hellman(&b.ik).to_bytes(),
        ek_a.diffie_hellman(&b.spk).to_bytes(),
    ];
    if let Some(opk) = &b.opk {
        d.push(ek_a.diffie_hellman(opk).to_bytes());
    }
    kdf(&d)
}

/// 밥(응답자): 자기 비밀키와 앨리스 공개키로 같은 SK 계산.
pub fn respond(
    ik_b: &StaticSecret,
    spk_b: &StaticSecret,
    opk_b: Option<&StaticSecret>,
    ik_a: &PublicKey,
    ek_a: &PublicKey,
) -> [u8; 32] {
    let mut d = vec![
        spk_b.diffie_hellman(ik_a).to_bytes(),
        ik_b.diffie_hellman(ek_a).to_bytes(),
        spk_b.diffie_hellman(ek_a).to_bytes(),
    ];
    if let Some(o) = opk_b {
        d.push(o.diffie_hellman(ek_a).to_bytes());
    }
    kdf(&d)
}
