//! 터트의 1+2 돌파(break-in): 콜로서스가 한 일의 축소판.
//! dZ1 xor dZ2 xor dChi1 xor dChi2 = 0 이 되는 횟수를
//! 모든 (s1, s2) 시작 위치에 대해 센다.

use crate::lorenz::{Wheel, CHI};

/// 델타(이웃한 두 문자의 xor) 열. 길이는 n-1.
pub fn delta(bits: &[u8]) -> Vec<u8> {
    bits.windows(2).map(|w| w[0] ^ w[1]).collect()
}

/// 부호열에서 임펄스 i(0부터)만 뽑는다.
pub fn impulse(z: &[u8], i: usize) -> Vec<u8> {
    z.iter().map(|&c| (c >> i) & 1).collect()
}

fn chi_stream(w: &Wheel, start: usize, n: usize) -> Vec<u8> {
    let l = w.cams.len();
    (0..n).map(|t| w.cams[(start + t) % l]).collect()
}

/// (s1, s2)마다 "점(0)"의 개수를 센다. 최댓값 위치를 돌려준다.
pub fn run_1_2(
    z: &[u8],
    chi1: &Wheel,
    chi2: &Wheel,
) -> (usize, usize, usize) {
    let n = z.len();
    let dz1 = delta(&impulse(z, 0));
    let dz2 = delta(&impulse(z, 1));
    let mut best = (0, 0, 0);
    for s1 in 0..CHI[0] {
        let dc1 = delta(&chi_stream(chi1, s1, n));
        for s2 in 0..CHI[1] {
            let dc2 = delta(&chi_stream(chi2, s2, n));
            let dots = (0..n - 1)
                .filter(|&t| dz1[t] ^ dz2[t] ^ dc1[t] ^ dc2[t] == 0)
                .count();
            if dots > best.2 {
                best = (s1, s2, dots);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ita2, lorenz::Lorenz};

    const TEXT: &str = "AN OBERKOMMANDO DER WEHRMACHT \
        LAGEBERICHT VOM HEERESGRUPPENKOMMANDO SUED \
        FEINDLICHE ANGRIFFE IM RAUM NORDWESTLICH \
        ABGEWIESEN EIGENE VERLUSTE GERING ";

    #[test]
    fn one_plus_two_finds_chi_setting() {
        let mut plain = Vec::new();
        while plain.len() < 4000 {
            plain.extend(ita2::encode(TEXT));
        }
        let mut m = Lorenz::random(2024);
        m.set([17, 22, 5, 9, 13], [30, 1, 44, 12, 7]);
        let wheels = m.clone();
        let z = m.apply(&plain);
        let (s1, s2, dots) = run_1_2(&z, &wheels.chi[0], &wheels.chi[1]);
        assert_eq!((s1, s2), (17, 22));
        // 기대치 n/2 보다 뚜렷하게 크다.
        assert!(dots > z.len() / 2 + 100, "dots={dots}");
    }
}
