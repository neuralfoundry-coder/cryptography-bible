//! 태그 비교: 위험한 조기 종료 vs 상수 시간.
use subtle::ConstantTimeEq;

/// 위험: 첫 불일치 바이트에서 바로 돌아간다.
/// 걸린 시간이 "몇 바이트가 맞았는지"를 흘린다.
pub fn leaky_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return false;
        }
    }
    true
}

/// 직접 쓴 상수 시간 비교: 모든 바이트의 차이를 OR 로 모은다.
pub fn ct_eq_manual(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false; // 길이는 공개 정보로 본다.
    }
    let mut d = 0u8;
    for (x, y) in a.iter().zip(b) {
        d |= x ^ y;
    }
    // 컴파일러 최적화를 막으려면 black_box 가 필요하다.
    std::hint::black_box(d) == 0
}

/// 실전: subtle 크레이트(분기 없는 Choice 타입).
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.ct_eq(b).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_agree() {
        let t = [1u8, 2, 3, 4];
        for o in [[1u8, 2, 3, 4], [1, 2, 3, 5], [9, 2, 3, 4]] {
            let r = leaky_eq(&t, &o);
            assert_eq!(r, ct_eq_manual(&t, &o));
            assert_eq!(r, ct_eq(&t, &o));
        }
        assert!(!ct_eq(&t, &t[..3]));
    }
}
