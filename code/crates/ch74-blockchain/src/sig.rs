//! secp256k1 서명: ECDSA(복구 가능), BIP-340 슈노어,
//! 이더리움 주소 유도.
use k256::ecdsa::{RecoveryId, Signature, SigningKey, VerifyingKey};
use k256::schnorr;
use sha3::{Digest, Keccak256};

/// 이더리움 주소 = Keccak-256(비압축 공개키 X||Y) 의
/// 마지막 20바이트.
pub fn eth_address(vk: &VerifyingKey) -> [u8; 20] {
    let pt = vk.to_encoded_point(false);
    let h = Keccak256::digest(&pt.as_bytes()[1..]);
    let mut a = [0u8; 20];
    a.copy_from_slice(&h[12..]);
    a
}

/// 메시지를 Keccak-256 으로 해시해 복구 가능 서명.
pub fn sign_recoverable(
    sk: &SigningKey,
    msg: &[u8],
) -> (Signature, RecoveryId) {
    let d = Keccak256::new_with_prefix(msg);
    sk.sign_digest_recoverable(d).expect("서명")
}

/// 서명과 복구 ID 로 공개키를 되살린다(ecrecover).
pub fn recover(
    msg: &[u8],
    sig: &Signature,
    id: RecoveryId,
) -> VerifyingKey {
    let d = Keccak256::new_with_prefix(msg);
    VerifyingKey::recover_from_digest(d, sig, id).expect("복구")
}

/// low-s 정규화 여부(BIP-62/EIP-2 가변성 방지).
pub fn is_low_s(sig: &Signature) -> bool {
    sig.normalize_s().is_none()
}

/// BIP-340 슈노어 서명.
pub fn schnorr_sign(
    sk: &schnorr::SigningKey,
    msg: &[u8],
) -> schnorr::Signature {
    use k256::schnorr::signature::Signer;
    sk.sign(msg)
}
