//! 64비트 블록 페이스텔 망. 라운드 함수 F는 역함수가 필요 없다.

/// 라운드 함수: 32비트 반쪽과 라운드 키로 32비트를 만든다.
pub type RoundFn = fn(u32, u32) -> u32;

/// 학습용 ARX 라운드 함수(비가역이어도 무방).
pub fn toy_f(x: u32, k: u32) -> u32 {
    let y = x.wrapping_add(k);
    (y.rotate_left(5) ^ y.rotate_right(3)).wrapping_mul(0x9e37_79b9)
}

/// (L, R) -> (R, L xor F(R, k)) 를 라운드 키 수만큼 반복.
pub fn encrypt(f: RoundFn, keys: &[u32], block: u64) -> u64 {
    let (mut l, mut r) = ((block >> 32) as u32, block as u32);
    for &k in keys {
        (l, r) = (r, l ^ f(r, k));
    }
    ((r as u64) << 32) | l as u64 // 마지막 교환은 되돌린다
}

/// 복호화는 같은 구조에 라운드 키만 거꾸로 넣는다.
pub fn decrypt(f: RoundFn, keys: &[u32], block: u64) -> u64 {
    let rev: Vec<u32> = keys.iter().rev().copied().collect();
    encrypt(f, &rev, block)
}

/// 2라운드 페이스텔 구별자: 두 질의의 오른쪽 출력 XOR이
/// 왼쪽 입력 XOR과 같으면 "페이스텔"이라고 답한다.
pub fn two_round_distinguisher(oracle: impl Fn(u64) -> u64) -> bool {
    let (l1, l2, r) = (0x0123_4567u64, 0x89ab_cdefu64, 0x5555_5555u64);
    let c1 = oracle((l1 << 32) | r);
    let c2 = oracle((l2 << 32) | r);
    // encrypt 출력은 (R2 || L2) 순서다: 하위 32비트가 L2.
    let d = (c1 as u32) ^ (c2 as u32);
    d == (l1 ^ l2) as u32
}
