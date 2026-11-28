//! 로렌츠 SZ40의 단순화된 모형(SZ42의 제한 기능은 생략).
//! 키 문자 K = chi xor psi, 암호문 Z = P xor K.

/// 블레츨리 파크 표기의 바퀴 주기(캠 수). 합계 501.
pub const CHI: [usize; 5] = [41, 31, 29, 26, 23];
pub const PSI: [usize; 5] = [43, 47, 51, 53, 59];
pub const MU: [usize; 2] = [61, 37];

#[derive(Clone)]
pub struct Wheel {
    pub cams: Vec<u8>,
    pub pos: usize,
}

impl Wheel {
    pub fn bit(&self) -> u8 {
        self.cams[self.pos]
    }
    pub fn step(&mut self) {
        self.pos = (self.pos + 1) % self.cams.len();
    }
}

/// 결정적 의사난수(실험 재현용 xorshift64).
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn bit(&mut self) -> u8 {
        (self.next() >> 33) as u8 & 1
    }
}

#[derive(Clone)]
pub struct Lorenz {
    pub chi: Vec<Wheel>,
    pub psi: Vec<Wheel>,
    pub mu: Vec<Wheel>,
}

fn wheel(n: usize, rng: &mut Rng) -> Wheel {
    let cams = (0..n).map(|_| rng.bit()).collect();
    Wheel { cams, pos: 0 }
}

impl Lorenz {
    /// 무작위 캠 패턴(= 바퀴 패턴)으로 기계를 만든다.
    pub fn random(seed: u64) -> Self {
        let mut r = Rng(seed);
        Lorenz {
            chi: CHI.iter().map(|&n| wheel(n, &mut r)).collect(),
            psi: PSI.iter().map(|&n| wheel(n, &mut r)).collect(),
            mu: MU.iter().map(|&n| wheel(n, &mut r)).collect(),
        }
    }

    /// 바퀴 시작 위치(= 메시지 설정)를 정한다.
    pub fn set(&mut self, chi: [usize; 5], psi: [usize; 5]) {
        for i in 0..5 {
            self.chi[i].pos = chi[i] % CHI[i];
            self.psi[i].pos = psi[i] % PSI[i];
        }
    }

    /// 키 문자 하나를 내고 바퀴를 돌린다.
    pub fn next_key(&mut self) -> u8 {
        let mut k = 0;
        for i in 0..5 {
            k |= (self.chi[i].bit() ^ self.psi[i].bit()) << i;
        }
        // chi와 mu61은 매번, mu37은 mu61이 1일 때,
        // psi는 mu37이 1일 때만 함께 한 칸 움직인다.
        let psi_moves = self.mu[1].bit() == 1;
        let mu37_moves = self.mu[0].bit() == 1;
        self.chi.iter_mut().for_each(Wheel::step);
        if psi_moves {
            self.psi.iter_mut().for_each(Wheel::step);
        }
        if mu37_moves {
            self.mu[1].step();
        }
        self.mu[0].step();
        k
    }

    /// 암호화와 복호화는 같은 연산이다(xor는 자기 역원).
    pub fn apply(&mut self, data: &[u8]) -> Vec<u8> {
        data.iter().map(|&p| p ^ self.next_key()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ita2;

    #[test]
    fn total_cams_is_501() {
        let s: usize = CHI.iter().chain(&PSI).chain(&MU).sum();
        assert_eq!(s, 501);
    }

    #[test]
    fn encrypt_decrypt() {
        let mut a = Lorenz::random(7);
        a.set([3, 1, 4, 1, 5], [9, 2, 6, 5, 3]);
        let mut b = a.clone();
        let p = ita2::encode("ANGRIFF AM MORGEN");
        let z = a.apply(&p);
        assert_ne!(z, p);
        assert_eq!(b.apply(&z), p);
    }

    #[test]
    fn depth_reveals_plain_xor() {
        // 1941년 8월 30일의 실수: 같은 설정으로 두 번 송신.
        let mut m = Lorenz::random(11);
        m.set([1; 5], [2; 5]);
        let mut m2 = m.clone();
        let p1 = ita2::encode("SPRUCH NUMMER EINS");
        let p2 = ita2::encode("SPR NR EINS HIER");
        let z1 = m.apply(&p1);
        let z2 = m2.apply(&p2);
        for i in 0..p2.len() {
            assert_eq!(z1[i] ^ z2[i], p1[i] ^ p2[i]);
        }
    }
}
