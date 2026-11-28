//! 타입 상태(typestate): 키 수명 단계를 타입으로 강제
use core::marker::PhantomData;
use zeroize::Zeroize;

pub struct Fresh;
pub struct Derived;

/// 상태 S 에 따라 허용되는 메서드가 다르다.
pub struct KeyMaterial<S> {
    bytes: [u8; 32],
    _s: PhantomData<S>,
}

impl<S> Drop for KeyMaterial<S> {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

impl KeyMaterial<Fresh> {
    /// 공유 비밀(예: ECDH 출력)은 그대로 키로 쓰면 안 된다.
    pub fn from_shared_secret(ss: [u8; 32]) -> Self {
        KeyMaterial {
            bytes: ss,
            _s: PhantomData,
        }
    }
    /// 도출을 거쳐야만 Derived 상태가 된다. self 를 소비한다.
    pub fn derive(self, label: &[u8]) -> KeyMaterial<Derived> {
        // 데모용 혼합 함수(실전: HKDF, 22장 참고)
        let mut out = [0u8; 32];
        for i in 0..32 {
            let l = label.get(i % label.len().max(1)).copied();
            out[i] = self.bytes[i]
                .wrapping_mul(31)
                .wrapping_add(l.unwrap_or(0) ^ i as u8);
        }
        KeyMaterial {
            bytes: out,
            _s: PhantomData,
        }
    } // 여기서 Fresh 값이 드롭되며 지워진다
}

impl KeyMaterial<Derived> {
    /// 암호화 키로 쓰는 것은 Derived 상태에서만 가능하다.
    pub fn as_aead_key(&self) -> &[u8; 32] {
        &self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typestate_flow() {
        let fresh = KeyMaterial::from_shared_secret([1; 32]);
        let k1 = fresh.derive(b"c2s");
        let k2 = KeyMaterial::from_shared_secret([1; 32]).derive(b"s2c");
        assert_ne!(k1.as_aead_key(), k2.as_aead_key());
        // fresh.as_aead_key(); // 컴파일 오류: Fresh 에 없음
        // fresh.derive(b"x");  // 컴파일 오류: 이미 이동됨
    }
}
