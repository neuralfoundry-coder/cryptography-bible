//! WOTS+ (w = 16, n = 32). FIPS 205 의 WOTS+ 를 단순화했다.
//! 해시 체인에 (공개 시드, 키 번호, 체인 번호, 단계)를 섞어
//! 위치마다 다른 함수가 되게 한다(tweakable hash).
use crate::{h, H32};

pub const W: u32 = 16;
pub const LEN1: usize = 64; // 256비트 / 4비트
pub const LEN2: usize = 3; // 체크섬 최대 960 → 4비트 3자리
pub const LEN: usize = LEN1 + LEN2;

/// 체인 한 단계: F(seed, adrs, x)
fn f(seed: &H32, key: u32, chain: u32, step: u32, x: &H32) -> H32 {
    h(&[
        seed,
        &key.to_be_bytes(),
        &chain.to_be_bytes(),
        &step.to_be_bytes(),
        x,
    ])
}

/// x 에서 start 단계부터 steps 번 체인을 따라간다.
pub fn chain(
    seed: &H32,
    key: u32,
    i: u32,
    x: &H32,
    start: u32,
    steps: u32,
) -> H32 {
    let mut v = *x;
    for j in start..start + steps {
        v = f(seed, key, i, j, &v);
    }
    v
}

/// 메시지 다이제스트 → 4비트 숫자 67개 (체크섬 포함)
pub fn digits(msg_hash: &H32) -> [u32; LEN] {
    let mut d = [0u32; LEN];
    for i in 0..32 {
        d[2 * i] = (msg_hash[i] >> 4) as u32;
        d[2 * i + 1] = (msg_hash[i] & 15) as u32;
    }
    let csum: u32 = d[..LEN1].iter().map(|x| W - 1 - x).sum();
    d[LEN1] = (csum >> 8) & 15;
    d[LEN1 + 1] = (csum >> 4) & 15;
    d[LEN1 + 2] = csum & 15;
    d
}

pub struct KeyPair {
    pub seed: H32, // 공개 시드
    pub key: u32,  // 트리 안의 키 번호
    sk: Vec<H32>,
    pub pk: H32, // 체인 끝 67개를 압축한 값
}

impl KeyPair {
    pub fn new(sk_seed: &H32, seed: &H32, key: u32) -> Self {
        let sk: Vec<H32> = (0..LEN as u32)
            .map(|i| h(&[sk_seed, &key.to_be_bytes(), &i.to_be_bytes()]))
            .collect();
        let ends: Vec<H32> = (0..LEN)
            .map(|i| chain(seed, key, i as u32, &sk[i], 0, W - 1))
            .collect();
        let pk = compress(seed, key, &ends);
        KeyPair {
            seed: *seed,
            key,
            sk,
            pk,
        }
    }

    pub fn sign(&self, msg_hash: &H32) -> Vec<H32> {
        let d = digits(msg_hash);
        (0..LEN)
            .map(|i| {
                chain(&self.seed, self.key, i as u32, &self.sk[i], 0, d[i])
            })
            .collect()
    }
}

fn compress(seed: &H32, key: u32, ends: &[H32]) -> H32 {
    let mut parts: Vec<&[u8]> = vec![seed, b"pk"];
    let kb = key.to_be_bytes();
    parts.push(&kb);
    for e in ends {
        parts.push(e);
    }
    h(&parts)
}

/// 서명에서 공개키를 복원한다 (검증 = 복원 후 비교).
pub fn pk_from_sig(
    seed: &H32,
    key: u32,
    msg_hash: &H32,
    sig: &[H32],
) -> H32 {
    let d = digits(msg_hash);
    let ends: Vec<H32> = (0..LEN)
        .map(|i| chain(seed, key, i as u32, &sig[i], d[i], W - 1 - d[i]))
        .collect();
    compress(seed, key, &ends)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_recover() {
        let kp = KeyPair::new(&[1; 32], &[2; 32], 0);
        let m = h(&[b"hello wots"]);
        let sig = kp.sign(&m);
        assert_eq!(pk_from_sig(&kp.seed, 0, &m, &sig), kp.pk);
        let m2 = h(&[b"hello wotz"]);
        assert_ne!(pk_from_sig(&kp.seed, 0, &m2, &sig), kp.pk);
    }

    /// 메시지 숫자를 하나라도 키우면 체크섬은 반드시 작아진다.
    /// 그래서 서명값을 '앞으로 해시해' 위조할 수 없다.
    #[test]
    fn checksum_blocks_forward_forgery() {
        let m = h(&[b"x"]);
        let d = digits(&m);
        let cs = |d: &[u32; LEN]| (d[64] << 8) | (d[65] << 4) | d[66];
        for i in 0..LEN1 {
            if d[i] < W - 1 {
                let mut bytes = m;
                if i % 2 == 0 {
                    bytes[i / 2] += 16;
                } else {
                    bytes[i / 2] += 1;
                }
                let e = digits(&bytes);
                assert!(cs(&e) < cs(&d));
            }
        }
    }

    #[test]
    fn sizes() {
        assert_eq!(LEN, 67);
        assert_eq!(LEN * 32, 2144); // 서명 바이트
    }
}
