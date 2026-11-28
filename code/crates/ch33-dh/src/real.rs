//! 실전: x25519-dalek (RFC 7748 X25519)
use x25519_dalek::{PublicKey, StaticSecret};

pub fn x25519(sk: [u8; 32], peer: [u8; 32]) -> [u8; 32] {
    let s = StaticSecret::from(sk);
    s.diffie_hellman(&PublicKey::from(peer)).to_bytes()
}

pub fn x25519_public(sk: [u8; 32]) -> [u8; 32] {
    PublicKey::from(&StaticSecret::from(sk)).to_bytes()
}
