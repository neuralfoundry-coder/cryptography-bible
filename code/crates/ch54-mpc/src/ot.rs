//! 1-out-of-2 OT. Chou–Orlandi "가장 단순한 OT" 를
//! 곱셈군 Z_p^* 의 위수 q 부분군에서 흉내 낸다.
//! (학습용: 61비트 군은 안전하지 않다.)
use sha2::{Digest, Sha256};

pub const Q: u64 = 2_305_843_009_213_688_669;
pub const P: u64 = 4_611_686_018_427_377_339;
pub const G: u64 = 4;

fn mul(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

pub fn pow(mut b: u64, mut e: u64) -> u64 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = mul(r, b);
        }
        b = mul(b, b);
        e >>= 1;
    }
    r
}

fn inv(a: u64) -> u64 {
    pow(a, P - 2)
}

fn kdf(x: u64) -> [u8; 16] {
    let d = Sha256::digest(x.to_le_bytes());
    let mut k = [0u8; 16];
    k.copy_from_slice(&d[..16]);
    k
}

fn xor16(a: &[u8; 16], b: &[u8; 16]) -> [u8; 16] {
    let mut r = [0u8; 16];
    for i in 0..16 {
        r[i] = a[i] ^ b[i];
    }
    r
}

/// 송신자 1단계: A = g^a 공개.
pub fn sender_init(a: u64) -> u64 {
    pow(G, a)
}

/// 수신자: 선택 비트 c 에 따라 B = g^b 또는 A g^b.
/// 수신자 키는 H(A^b).
pub fn receiver_choose(big_a: u64, b: u64, c: u8) -> (u64, [u8; 16]) {
    let gb = pow(G, b);
    let big_b = if c == 0 { gb } else { mul(big_a, gb) };
    (big_b, kdf(pow(big_a, b)))
}

/// 송신자 2단계: k0 = H(B^a), k1 = H((B/A)^a) 로
/// 두 메시지를 암호화해 보낸다.
pub fn sender_send(
    a: u64,
    big_a: u64,
    big_b: u64,
    m: [[u8; 16]; 2],
) -> [[u8; 16]; 2] {
    let k0 = kdf(pow(big_b, a));
    let k1 = kdf(pow(mul(big_b, inv(big_a)), a));
    [xor16(&m[0], &k0), xor16(&m[1], &k1)]
}

pub fn receiver_open(e: &[[u8; 16]; 2], c: u8, k: &[u8; 16]) -> [u8; 16] {
    xor16(&e[c as usize], k)
}

/// 한 번에 돌리는 도우미 (테스트·시연용).
pub fn run_ot(m: [[u8; 16]; 2], c: u8, a: u64, b: u64) -> [u8; 16] {
    let big_a = sender_init(a % Q);
    let (big_b, k) = receiver_choose(big_a, b % Q, c);
    let e = sender_send(a % Q, big_a, big_b, m);
    receiver_open(&e, c, &k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receiver_gets_only_chosen() {
        let m = [[0xAA; 16], [0x55; 16]];
        for c in 0..2u8 {
            let got = run_ot(m, c, 123_456_789, 987_654_321);
            assert_eq!(got, m[c as usize]);
            assert_ne!(got, m[1 - c as usize]);
        }
    }
}
