//! CVE-2022-21449("Psychic Signatures") 재현과 타입 방어.
//! 장난감 검증기: 곡선 연산 없이 r, s 범위 검사 누락만 본다.
use p256::ecdsa::Signature;
use p256::FieldBytes;

/// 버그 있는 검증: r=s=0 이면 수식이 0 = 0 으로 성립해
/// 어떤 메시지에도 "유효"가 된다(자바 15–18의 실제 버그 구조).
pub fn toy_verify_buggy(r: u64, s: u64, x_of_point: u64) -> bool {
    // 실제 검증은 x(u1 G + u2 Q) mod n == r 을 본다.
    // s=0 이면 s^-1 이 0 으로 계산되어 점이 무한원점,
    // 그 x 좌표를 0 으로 취급하면 r=0 과 일치한다.
    let point_x = if s == 0 { 0 } else { x_of_point };
    point_x == r
}

/// 고친 검증: 1 <= r, s < n 을 먼저 확인한다.
pub fn toy_verify_fixed(r: u64, s: u64, x_of_point: u64) -> bool {
    if r == 0 || s == 0 {
        return false;
    }
    toy_verify_buggy(r, s, x_of_point)
}

/// p256 크레이트는 r 또는 s 가 0 인 서명 값을 아예 만들 수
/// 없게 한다: 잘못된 상태를 표현할 수 없는 타입.
pub fn try_zero_signature() -> bool {
    let z = FieldBytes::default();
    Signature::from_scalars(z, z).is_ok()
}
