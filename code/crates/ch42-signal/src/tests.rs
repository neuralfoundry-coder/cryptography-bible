//! X3DH 로 세션을 열고 더블 래칫으로 대화한다.
use crate::ratchet::{Error, Session};
use crate::x3dh::{initiate, respond, Bundle};
use rand_core::OsRng;
use x25519_dalek::{PublicKey, StaticSecret};

const AD: &[u8] = b"IK_A||IK_B";

fn rnd() -> StaticSecret {
    StaticSecret::random_from_rng(OsRng)
}

fn setup() -> (Session, Session) {
    let (ik_a, ek_a) = (rnd(), rnd());
    let (ik_b, spk_b, opk_b) = (rnd(), rnd(), rnd());
    let bundle = Bundle {
        ik: PublicKey::from(&ik_b),
        spk: PublicKey::from(&spk_b),
        opk: Some(PublicKey::from(&opk_b)),
    };
    let sk_a = initiate(&ik_a, &ek_a, &bundle);
    let sk_b = respond(
        &ik_b,
        &spk_b,
        Some(&opk_b),
        &PublicKey::from(&ik_a),
        &PublicKey::from(&ek_a),
    );
    assert_eq!(sk_a, sk_b, "X3DH 공유 비밀 불일치");
    let alice = Session::init_alice(sk_a, bundle.spk);
    let bob = Session::init_bob(sk_b, spk_b);
    (alice, bob)
}

#[test]
fn x3dh_without_opk_agrees() {
    let (ik_a, ek_a, ik_b, spk_b) = (rnd(), rnd(), rnd(), rnd());
    let b = Bundle {
        ik: PublicKey::from(&ik_b),
        spk: PublicKey::from(&spk_b),
        opk: None,
    };
    let a = initiate(&ik_a, &ek_a, &b);
    let ia = PublicKey::from(&ik_a);
    let ea = PublicKey::from(&ek_a);
    assert_eq!(a, respond(&ik_b, &spk_b, None, &ia, &ea));
}

#[test]
fn ping_pong() {
    let (mut a, mut b) = setup();
    for i in 0..5u8 {
        let (h, c) = a.encrypt(&[i; 3], AD);
        assert_eq!(b.decrypt(&h, &c, AD).unwrap(), vec![i; 3]);
        let (h, c) = b.encrypt(&[i + 100], AD);
        assert_eq!(a.decrypt(&h, &c, AD).unwrap(), vec![i + 100]);
    }
}

#[test]
fn out_of_order_and_skipped_keys() {
    let (mut a, mut b) = setup();
    let m: Vec<_> = (0..4u8).map(|i| a.encrypt(&[i], AD)).collect();
    // 3번을 먼저 받는다: 0,1,2 의 키가 저장된다.
    assert_eq!(b.decrypt(&m[3].0, &m[3].1, AD).unwrap(), [3]);
    assert_eq!(b.skipped_len(), 3);
    assert_eq!(b.decrypt(&m[1].0, &m[1].1, AD).unwrap(), [1]);
    assert_eq!(b.decrypt(&m[0].0, &m[0].1, AD).unwrap(), [0]);
    assert_eq!(b.decrypt(&m[2].0, &m[2].1, AD).unwrap(), [2]);
    assert_eq!(b.skipped_len(), 0);
}

#[test]
fn skipped_across_dh_ratchet() {
    let (mut a, mut b) = setup();
    let late = a.encrypt(b"late", AD);
    let (h, c) = a.encrypt(b"x", AD);
    b.decrypt(&h, &c, AD).unwrap();
    let (h, c) = b.encrypt(b"reply", AD);
    a.decrypt(&h, &c, AD).unwrap();
    // 앨리스의 새 체인 메시지가 도착 → pn 덕분에 남은 키 보관
    let (h, c) = a.encrypt(b"new chain", AD);
    assert_eq!(b.decrypt(&h, &c, AD).unwrap(), b"new chain");
    assert_eq!(b.decrypt(&late.0, &late.1, AD).unwrap(), b"late");
}

#[test]
fn replay_and_tamper_rejected() {
    let (mut a, mut b) = setup();
    let (h, mut c) = a.encrypt(b"hi", AD);
    b.decrypt(&h, &c, AD).unwrap();
    // 재전송: 메시지 키가 이미 지워져 실패
    assert_eq!(b.decrypt(&h, &c, AD), Err(Error::Decrypt));
    let (h2, c2) = a.encrypt(b"yo", AD);
    c.clone_from(&c2);
    c[0] ^= 1;
    assert_eq!(b.decrypt(&h2, &c, AD), Err(Error::Decrypt));
    // 실패가 상태를 망가뜨리지 않았다
    assert_eq!(b.decrypt(&h2, &c2, AD).unwrap(), b"yo");
}

#[test]
fn too_many_skipped() {
    let (mut a, mut b) = setup();
    let mut h = a.encrypt(b"", AD).0;
    h.n = 5000;
    let r = b.decrypt(&h, &[0u8; 16], AD);
    assert_eq!(r, Err(Error::TooManySkipped));
}
