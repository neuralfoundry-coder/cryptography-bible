//! 램포트 일회용 서명 (1979). 256비트 다이제스트용.
use crate::{h, H32};

pub struct SecretKey(pub Vec<[H32; 2]>);
pub struct PublicKey(pub Vec<[H32; 2]>);
pub type Sig = Vec<H32>;

/// 시드에서 비밀값 512개를 결정적으로 만든다.
pub fn keygen(seed: &[u8]) -> (SecretKey, PublicKey) {
    let mut sk = Vec::with_capacity(256);
    for i in 0..256u16 {
        let x0 = h(&[seed, &i.to_be_bytes(), &[0]]);
        let x1 = h(&[seed, &i.to_be_bytes(), &[1]]);
        sk.push([x0, x1]);
    }
    let pk = sk.iter().map(|[a, b]| [h(&[a]), h(&[b])]).collect();
    (SecretKey(sk), PublicKey(pk))
}

/// 다이제스트의 i 번째 비트
pub fn bit(d: &H32, i: usize) -> usize {
    ((d[i / 8] >> (7 - i % 8)) & 1) as usize
}

pub fn sign(sk: &SecretKey, msg: &[u8]) -> Sig {
    let d = h(&[msg]);
    (0..256).map(|i| sk.0[i][bit(&d, i)]).collect()
}

pub fn verify(pk: &PublicKey, msg: &[u8], sig: &Sig) -> bool {
    let d = h(&[msg]);
    sig.len() == 256
        && (0..256).all(|i| h(&[&sig[i]]) == pk.0[i][bit(&d, i)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let (sk, pk) = keygen(b"seed");
        let sig = sign(&sk, b"hello");
        assert!(verify(&pk, b"hello", &sig));
        assert!(!verify(&pk, b"hellp", &sig));
    }

    /// 같은 키를 재사용하면 노출된 비밀값이 쌓인다.
    /// 서명 16개면 거의 모든 위치의 0·1 비밀값이 드러나
    /// 공격자가 고른 메시지의 서명을 조립할 수 있다.
    #[test]
    fn key_reuse_forgery() {
        let (sk, pk) = keygen(b"seed");
        let mut known = vec![[None; 2]; 256];
        for k in 0..16u8 {
            let m = [b'm', k];
            let (s, d) = (sign(&sk, &m), h(&[&m]));
            for i in 0..256 {
                known[i][bit(&d, i)] = Some(s[i]);
            }
        }
        let target = b"pay Mallory 1,000,000";
        let d = h(&[target]);
        let forged: Option<Sig> =
            (0..256).map(|i| known[i][bit(&d, i)]).collect();
        let forged = forged.expect("모든 비트가 덮였다");
        assert!(verify(&pk, target, &forged));
    }
}
