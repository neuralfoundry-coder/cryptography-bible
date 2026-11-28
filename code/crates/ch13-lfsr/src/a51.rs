//! GSM A5/1 (Briceno-Goldberg-Wagner 참조 구현을 따름)

const R1: u32 = 0x07FFFF; // 19비트
const R2: u32 = 0x3FFFFF; // 22비트
const R3: u32 = 0x7FFFFF; // 23비트
const T1: u32 = 0x072000; // 탭 18,17,16,13
const T2: u32 = 0x300000; // 탭 21,20
const T3: u32 = 0x700080; // 탭 22,21,20,7
const C1: u32 = 1 << 8; // 클록 제어 비트
const C2: u32 = 1 << 10;
const C3: u32 = 1 << 10;

pub struct A51 {
    r: [u32; 3],
}

fn parity(x: u32) -> u32 {
    x.count_ones() & 1
}

fn clock_one(r: u32, mask: u32, taps: u32) -> u32 {
    let t = r & taps;
    ((r << 1) & mask) | parity(t)
}

impl A51 {
    pub fn new(key: &[u8; 8], frame: u32) -> Self {
        let mut s = A51 { r: [0; 3] };
        for i in 0..64 {
            s.clock_all();
            let b = ((key[i / 8] >> (i & 7)) & 1) as u32;
            s.xor_in(b);
        }
        for i in 0..22 {
            s.clock_all();
            s.xor_in((frame >> i) & 1);
        }
        for _ in 0..100 {
            s.clock_major();
        }
        s
    }

    fn xor_in(&mut self, b: u32) {
        for r in self.r.iter_mut() {
            *r ^= b;
        }
    }

    fn clock_all(&mut self) {
        self.r[0] = clock_one(self.r[0], R1, T1);
        self.r[1] = clock_one(self.r[1], R2, T2);
        self.r[2] = clock_one(self.r[2], R3, T3);
    }

    /// 다수결 클록: 다수와 같은 제어 비트를 가진
    /// 레지스터만 움직인다.
    fn clock_major(&mut self) {
        let b1 = (self.r[0] & C1 != 0) as u32;
        let b2 = (self.r[1] & C2 != 0) as u32;
        let b3 = (self.r[2] & C3 != 0) as u32;
        let maj = (b1 + b2 + b3) >= 2;
        let maj = maj as u32;
        if b1 == maj {
            self.r[0] = clock_one(self.r[0], R1, T1);
        }
        if b2 == maj {
            self.r[1] = clock_one(self.r[1], R2, T2);
        }
        if b3 == maj {
            self.r[2] = clock_one(self.r[2], R3, T3);
        }
    }

    pub fn bit(&mut self) -> u8 {
        self.clock_major();
        let o = (self.r[0] >> 18) ^ (self.r[1] >> 21) ^ (self.r[2] >> 22);
        (o & 1) as u8
    }

    /// 228비트(114+114)를 바이트로 묶는다(MSB 먼저).
    pub fn bursts(&mut self) -> ([u8; 15], [u8; 15]) {
        let mut a = [0u8; 15];
        let mut b = [0u8; 15];
        for i in 0..114 {
            a[i / 8] |= self.bit() << (7 - (i & 7));
        }
        for i in 0..114 {
            b[i / 8] |= self.bit() << (7 - (i & 7));
        }
        (a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_vector() {
        let key = [0x12, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF];
        let (a, b) = A51::new(&key, 0x134).bursts();
        let ea = [
            0x53, 0x4E, 0xAA, 0x58, 0x2F, 0xE8, 0x15, 0x1A, 0xB6, 0xE1,
            0x85, 0x5A, 0x72, 0x8C, 0x00,
        ];
        let eb = [
            0x24, 0xFD, 0x35, 0xA3, 0x5D, 0x5F, 0xB6, 0x52, 0x6D, 0x32,
            0xF9, 0x06, 0xDF, 0x1A, 0xC0,
        ];
        assert_eq!(a, ea);
        assert_eq!(b, eb);
    }
}
