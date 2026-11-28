//! KZG 커밋먼트의 *대수 구조*만 보여 주는 장난감.
//!
//! 진짜 KZG는 타원곡선 군 G1, G2 와 페어링을 쓴다.
//! 여기서는 "군 원소 [a]" 를 체 원소 a 그 자체로,
//! 페어링 e([a],[b]) 를 a*b 로 흉내 낸다. 이산로그가
//! 자명하므로 *안전하지 않다*. 식의 모양만 같다.
use crate::field::F;
use crate::poly::Poly;

/// 신뢰 설정 결과: [1], [s], [s^2], ... 와 G2 쪽 [s].
pub struct Srs {
    pub g1: Vec<F>,
    pub g2_s: F,
}

/// 비밀 s 로 SRS 생성. 실제로는 다자간 의식(MPC)
/// 후 s 를 폐기해야 한다(독성 폐기물).
pub fn setup(s: F, max_deg: usize) -> Srs {
    let g1 = (0..=max_deg).map(|i| s.pow(i as u64)).collect();
    Srs { g1, g2_s: s }
}

/// 장난감 페어링 e([a]_1, [b]_2) = a*b.
fn pairing(a: F, b: F) -> F {
    a.mul(b)
}

/// C = sum c_i [s^i] = [p(s)] — s 를 몰라도 계산된다.
pub fn commit(srs: &Srs, p: &Poly) -> F {
    assert!(p.0.len() <= srs.g1.len(), "SRS 차수 초과");
    p.0.iter()
        .zip(&srs.g1)
        .fold(F::ZERO, |acc, (c, g)| acc.add(c.mul(*g)))
}

/// z 에서의 평가 증명: (y, pi = [q(s)]).
pub fn open(srs: &Srs, p: &Poly, z: F) -> (F, F) {
    let (q, y) = p.div_linear(z);
    (y, commit(srs, &q))
}

/// e(C - [y], [1]) == e(pi, [s] - [z]) 검사.
pub fn verify(srs: &Srs, c: F, z: F, y: F, pi: F) -> bool {
    let lhs = pairing(c.sub(y), F::ONE);
    let rhs = pairing(pi, srs.g2_s.sub(z));
    lhs == rhs
}

/// 여러 다항식을 한 점에서 묶어 여는 배치 열기.
/// 무작위 gamma 로 선형결합한 하나의 증명만 보낸다.
pub fn batch_open(srs: &Srs, ps: &[Poly], z: F, gamma: F) -> F {
    let mut acc = Poly(vec![]);
    let mut g = F::ONE;
    for p in ps {
        acc = acc.add(&p.scale(g));
        g = g.mul(gamma);
    }
    open(srs, &acc, z).1
}

pub fn batch_verify(
    srs: &Srs,
    cs: &[F],
    ys: &[F],
    z: F,
    gamma: F,
    pi: F,
) -> bool {
    let (mut c, mut y, mut g) = (F::ZERO, F::ZERO, F::ONE);
    for (ci, yi) in cs.iter().zip(ys) {
        c = c.add(ci.mul(g));
        y = y.add(yi.mul(g));
        g = g.mul(gamma);
    }
    verify(srs, c, z, y, pi)
}
