//! F_{p^2} (p=83, i^2=-1) 위 초특이 2-동종사상 그래프.
//! 이웃은 고전 모듈러 다항식 Φ2(j, Y) = 0 의 근이다.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const P: i64 = 83; // p ≡ 3 (mod 4) 이므로 x^2+1 기약

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Fp2(pub i64, pub i64); // a + b·i

impl Fp2 {
    pub fn c(v: i64) -> Fp2 {
        Fp2(v.rem_euclid(P), 0)
    }
    pub fn add(self, o: Fp2) -> Fp2 {
        Fp2((self.0 + o.0) % P, (self.1 + o.1) % P)
    }
    pub fn mul(self, o: Fp2) -> Fp2 {
        let a = self.0 * o.0 - self.1 * o.1;
        let b = self.0 * o.1 + self.1 * o.0;
        Fp2(a.rem_euclid(P), b.rem_euclid(P))
    }
}

/// Φ2(X,Y) = X^3+Y^3 - X^2Y^2 + 1488(X^2Y+XY^2)
///   - 162000(X^2+Y^2) + 40773375XY
///   + 8748000000(X+Y) - 157464000000000
pub fn phi2(x: Fp2, y: Fp2) -> Fp2 {
    let (x2, y2) = (x.mul(x), y.mul(y));
    let terms = [
        (1, x2.mul(x)),
        (1, y2.mul(y)),
        (-1, x2.mul(y2)),
        (1488, x2.mul(y).add(x.mul(y2))),
        (-162000, x2.add(y2)),
        (40773375, x.mul(y)),
        (8748000000, x.add(y)),
        (-157464000000000, Fp2(1, 0)),
    ];
    terms
        .iter()
        .fold(Fp2(0, 0), |s, &(k, t)| s.add(Fp2::c(k).mul(t)))
}

/// Φ2(j, Y) 의 근을 전수 탐색 (작은 p 라서 가능)
pub fn neighbors(j: Fp2) -> Vec<Fp2> {
    let mut out = Vec::new();
    for a in 0..P {
        for b in 0..P {
            let y = Fp2(a, b);
            if phi2(j, y) == Fp2(0, 0) {
                out.push(y);
            }
        }
    }
    out
}

/// j = 1728 에서 BFS 로 그래프 전체를 얻는다
pub fn graph() -> BTreeMap<Fp2, Vec<Fp2>> {
    let start = Fp2::c(1728);
    let mut g = BTreeMap::new();
    let mut seen = BTreeSet::from([start]);
    let mut q = VecDeque::from([start]);
    while let Some(j) = q.pop_front() {
        let nb = neighbors(j);
        for &n in &nb {
            if seen.insert(n) {
                q.push_back(n);
            }
        }
        g.insert(j, nb);
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supersingular_count_matches_formula() {
        // p ≡ 11 (mod 12) 이면 floor(p/12) + 2 = 8 개
        let g = graph();
        assert_eq!(g.len(), (P / 12 + 2) as usize);
        assert!(g.contains_key(&Fp2(0, 0))); // p ≡ 2 mod 3
        for (j, nb) in &g {
            assert!(nb.len() <= 3, "{j:?}");
            for n in nb {
                assert!(g[n].contains(j)); // 쌍대 동종사상
            }
        }
    }
    #[test]
    fn print_graph() {
        for (j, nb) in graph() {
            println!("{j:?} -> {nb:?}");
        }
    }
}
