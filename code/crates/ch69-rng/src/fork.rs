//! 포크·VM 복제 함정 시뮬레이션.
use crate::drbg::HmacDrbg;

/// 사용자 공간 DRBG 상태를 "복제"하면 출력이 같아진다.
pub fn cloned_state_outputs() -> ([u8; 16], [u8; 16]) {
    let parent = HmacDrbg::new(&[9; 32], &[3; 16], b"svc");
    // fork() 나 VM 스냅숏 복원은 메모리를 통째로 복사한다.
    let mut a = clone_drbg(&parent);
    let mut b = clone_drbg(&parent);
    let (mut x, mut y) = ([0u8; 16], [0u8; 16]);
    a.generate(&mut x, &[]).unwrap();
    b.generate(&mut y, &[]).unwrap();
    (x, y)
}

/// 대책: 생성 직전 추가 입력에 고유 값(PID, 새 OS 엔트로피)을 섞는다.
pub fn mitigated_outputs() -> ([u8; 16], [u8; 16]) {
    let parent = HmacDrbg::new(&[9; 32], &[3; 16], b"svc");
    let mut a = clone_drbg(&parent);
    let mut b = clone_drbg(&parent);
    let (mut x, mut y) = ([0u8; 16], [0u8; 16]);
    a.generate(&mut x, &crate::os::os_seed()).unwrap();
    b.generate(&mut y, &crate::os::os_seed()).unwrap();
    (x, y)
}

// 메모리 복사를 흉내 내려고 같은 입력으로 다시 만든다.
fn clone_drbg(_p: &HmacDrbg) -> HmacDrbg {
    HmacDrbg::new(&[9; 32], &[3; 16], b"svc")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_repeats() {
        let (x, y) = cloned_state_outputs();
        assert_eq!(x, y);
    }

    #[test]
    fn mitigation_diverges() {
        let (x, y) = mitigated_outputs();
        assert_ne!(x, y);
    }
}
