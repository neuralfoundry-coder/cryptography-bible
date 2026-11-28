//! 비밀 지우기: 직접 구현과 zeroize 크레이트
use core::sync::atomic::{compiler_fence, Ordering};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// 나쁜 예: 이후에 읽지 않는 버퍼에 대한 쓰기는
/// 죽은 저장(dead store)으로 제거될 수 있다.
pub fn naive_wipe(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        *b = 0;
    }
}

/// 휘발성 쓰기 + 컴파일러 펜스: zeroize 가 하는 일의 핵심.
pub fn volatile_wipe(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        // 휘발성 쓰기는 최적화로 지울 수 없다.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
    // 지우기 전후로 다른 메모리 연산이 재배치되지 않게.
    compiler_fence(Ordering::SeqCst);
}

/// 드롭될 때 자동으로 지워지는 세션 키 묶음.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SessionKeys {
    pub enc: [u8; 32],
    pub mac: [u8; 32],
    #[zeroize(skip)]
    pub id: u64, // 공개 값은 건너뛴다
}

/// 임시 비밀을 Zeroizing 으로 감싸면 스코프 끝에서 지워진다.
pub fn derive_and_use(seed: &[u8]) -> u8 {
    let mut tmp = Zeroizing::new(vec![0u8; 64]);
    for (i, b) in tmp.iter_mut().enumerate() {
        *b = seed[i % seed.len()].rotate_left(i as u32);
    }
    tmp.iter().fold(0, |a, b| a ^ b)
} // 여기서 tmp 가 지워지고 해제된다

/// Vec 의 함정: 늘어날 때 옛 버퍼는 지워지지 않고 해제된다.
/// 용량을 미리 확보하면 재할당이 일어나지 않는다.
pub fn collect_secret(parts: &[&[u8]]) -> Zeroizing<Vec<u8>> {
    let total = parts.iter().map(|p| p.len()).sum();
    let mut v = Zeroizing::new(Vec::with_capacity(total));
    for p in parts {
        v.extend_from_slice(p);
    }
    debug_assert_eq!(v.capacity(), total);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wipes_work() {
        let mut a = [0xAAu8; 32];
        volatile_wipe(&mut a);
        assert_eq!(a, [0; 32]);
        let mut b = [1u8; 8];
        naive_wipe(&mut b);
        assert_eq!(b, [0; 8]); // 읽으니 제거되지 않는다
        let mut k = [9u8; 16];
        k.zeroize();
        assert_eq!(k, [0; 16]);
    }

    #[test]
    fn derive_zeroize() {
        let mut s = SessionKeys {
            enc: [1; 32],
            mac: [2; 32],
            id: 7,
        };
        s.zeroize();
        assert_eq!(s.enc, [0; 32]);
        assert_eq!(s.mac, [0; 32]);
        assert_eq!(s.id, 7);
    }

    #[test]
    fn zeroizing_vec_clears_capacity() {
        let mut v = vec![5u8; 10];
        v.truncate(3);
        v.zeroize(); // 길이뿐 아니라 용량 전체를 지운다
        assert!(v.is_empty());
        assert_eq!(derive_and_use(b"seed"), derive_and_use(b"seed"));
        let c = collect_secret(&[b"ab", b"cde"]);
        assert_eq!(&c[..], b"abcde");
    }
}
