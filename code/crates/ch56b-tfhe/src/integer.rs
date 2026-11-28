//! 부울 게이트와 기수(radix) 정수: PBS 위에 쌓는다.
use crate::lwe::LweCt;
use crate::pbs::ServerKey;
use crate::torus::encode;

/// 비트는 공간 4 에 둔다. a + b ∈ {0,1,2} 이므로 LUT 하나로
/// 어떤 이항 게이트든 계산한다.
pub const BIT_SPACE: u64 = 4;

impl ServerKey {
    pub fn nand(&self, a: &LweCt, b: &LweCt) -> LweCt {
        self.apply(&a.add(b), BIT_SPACE, |s| (s < 2) as u64)
    }
    pub fn xor(&self, a: &LweCt, b: &LweCt) -> LweCt {
        self.apply(&a.add(b), BIT_SPACE, |s| s & 1)
    }
    pub fn not(&self, a: &LweCt) -> LweCt {
        // 1 - a: 선형이라 부트스트래핑이 필요 없다.
        LweCt::trivial(self.p.n, encode(1, BIT_SPACE)).sub(a)
    }
}

/// 블록당 메시지 2비트 + 올림 1비트: 공간 8.
pub const MSG_MOD: u64 = 4;
pub const BLOCK_SPACE: u64 = 8;

/// 하위 블록부터 저장한 기수 4 정수.
pub struct RadixCt(pub Vec<LweCt>);

impl ServerKey {
    /// 자리올림 전파 덧셈: 블록마다 PBS 두 번(나머지, 몫).
    pub fn radix_add(&self, x: &RadixCt, y: &RadixCt) -> RadixCt {
        let mut out = Vec::new();
        let mut carry = LweCt::trivial(self.p.n, 0);
        for (a, b) in x.0.iter().zip(&y.0) {
            let s = a.add(b).add(&carry); // 최대 3+3+1 = 7 < 8
            out.push(self.apply(&s, BLOCK_SPACE, |t| t % MSG_MOD));
            carry = self.apply(&s, BLOCK_SPACE, |t| t / MSG_MOD);
        }
        RadixCt(out) // 최상위 올림은 버린다(mod 4^k)
    }
}
