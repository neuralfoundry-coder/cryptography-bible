//! 피보나치 LFSR (GF(2), 최대 64비트)

/// 탭 마스크 `taps`의 비트 i 가 1이면 상태 비트 i 를
/// 피드백에 더한다. 출력은 상태의 최하위 비트다.
pub struct Lfsr {
    state: u64,
    taps: u64,
    len: u32,
}

impl Lfsr {
    pub fn new(len: u32, taps: u64, seed: u64) -> Self {
        assert!(len >= 1 && len <= 64);
        let mask = if len == 64 { !0 } else { (1u64 << len) - 1 };
        assert!(seed & mask != 0, "영 상태 금지");
        Lfsr {
            state: seed & mask,
            taps,
            len,
        }
    }

    /// 한 클록: 출력 비트를 내고 상태를 민다.
    pub fn step(&mut self) -> u8 {
        let out = (self.state & 1) as u8;
        let fb = (self.state & self.taps).count_ones() & 1;
        self.state >>= 1;
        self.state |= (fb as u64) << (self.len - 1);
        out
    }

    pub fn state(&self) -> u64 {
        self.state
    }

    /// 처음 상태로 돌아올 때까지의 클록 수(주기)
    pub fn period(&mut self) -> u64 {
        let start = self.state;
        let mut n = 0;
        loop {
            self.step();
            n += 1;
            if self.state == start {
                return n;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_period_4bit() {
        // x^4 + x + 1 : s[t+4] = s[t] + s[t+1]
        let mut r = Lfsr::new(4, 0b0011, 1);
        assert_eq!(r.period(), 15);
    }

    #[test]
    fn non_primitive_short_period() {
        // x^4 + x^2 + 1 (=(x^2+x+1)^2) 은 원시가 아님
        let mut r = Lfsr::new(4, 0b0101, 1);
        assert!(r.period() < 15);
    }

    #[test]
    fn max_period_16bit() {
        // x^16+x^14+x^13+x^11+1 (원시 다항식)
        let taps = (1 << 0) | (1 << 2) | (1 << 3) | (1 << 5);
        let mut r = Lfsr::new(16, taps, 0xACE1);
        assert_eq!(r.period(), 65535);
    }
}
