//! WEP 식 키 결합(IV||키)과 FMS 첫 단계 시연
use crate::rc4::Rc4;

/// WEP 의 패킷 키: 24비트 IV 뒤에 비밀키를 붙인다.
pub fn wep_keystream_first(iv: [u8; 3], secret: &[u8]) -> u8 {
    let mut k = iv.to_vec();
    k.extend_from_slice(secret);
    Rc4::new(&k).next_byte()
}

/// FMS: IV = (A+3, 255, x) 일 때 KSA 를 A+3 단계까지
/// 흉내 내어 비밀키 바이트 K[A] 후보를 낸다.
/// `known` 은 이미 아는 K[0..A].
pub fn fms_guess(iv: [u8; 3], known: &[u8], z: u8) -> Option<u8> {
    let a = known.len();
    let mut key = iv.to_vec();
    key.extend_from_slice(known);
    let mut s: [u8; 256] = core::array::from_fn(|i| i as u8);
    let mut j: u8 = 0;
    for i in 0..a + 3 {
        j = j.wrapping_add(s[i]).wrapping_add(key[i]);
        s.swap(i, j as usize);
    }
    // 조건: S[1] < A+3, S[1] + S[S[1]] == A+3
    let s1 = s[1] as usize;
    if s1 >= a + 3 || (s1 + s[s1] as usize) % 256 != a + 3 {
        return None;
    }
    let pos = s.iter().position(|&v| v == z)? as u8;
    Some(pos.wrapping_sub(j).wrapping_sub(s[a + 3]))
}

/// 첫 바이트를 모아 비밀키를 앞에서부터 복원한다.
pub fn fms_recover(secret: &[u8]) -> Vec<u8> {
    let mut known = Vec::new();
    for a in 0..secret.len() {
        let mut votes = [0u32; 256];
        for x in 0..=255u8 {
            let iv = [(a + 3) as u8, 255, x];
            let z = wep_keystream_first(iv, secret);
            if let Some(g) = fms_guess(iv, &known, z) {
                votes[g as usize] += 1;
            }
        }
        let best = (0..256).max_by_key(|&v| votes[v]).unwrap();
        known.push(best as u8);
    }
    known
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fms_recovers_40bit_key() {
        let secret = [0x1f, 0x4e, 0x79, 0xc0, 0x39];
        assert_eq!(fms_recover(&secret), secret);
    }
}
