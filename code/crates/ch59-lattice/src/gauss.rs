//! 2차원 라그랑주–가우스 격자 축소

pub type V2 = [i64; 2];

pub fn dot(a: V2, b: V2) -> i64 {
    a[0] * b[0] + a[1] * b[1]
}

/// 가장 가까운 정수로 반올림한 몫 round(a / b)
fn round_div(a: i64, b: i64) -> i64 {
    (2 * a + b).div_euclid(2 * b)
}

/// 기저 (b1, b2) 를 받아 축소된 기저를 돌려준다.
/// 결과의 첫 벡터는 격자의 최단 벡터다.
pub fn gauss_reduce(mut b1: V2, mut b2: V2) -> (V2, V2) {
    if dot(b1, b1) > dot(b2, b2) {
        std::mem::swap(&mut b1, &mut b2);
    }
    loop {
        // b2 에서 b1 방향 성분을 정수배만큼 뺀다
        let m = round_div(dot(b1, b2), dot(b1, b1));
        b2 = [b2[0] - m * b1[0], b2[1] - m * b1[1]];
        if dot(b2, b2) >= dot(b1, b1) {
            return (b1, b2);
        }
        std::mem::swap(&mut b1, &mut b2);
    }
}

/// 기저 행렬식의 절댓값 = 기본 영역의 넓이
pub fn det(b1: V2, b2: V2) -> i64 {
    (b1[0] * b2[1] - b1[1] * b2[0]).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_basis_becomes_good() {
        // 좋은 기저 (3,1), (-1,2) 에 유니모듈러 변환을 가해
        // 길고 거의 평행한 나쁜 기저를 만든다.
        let g1 = [3, 1];
        let g2 = [-1, 2];
        let b1 = [5 * g1[0] + 3 * g2[0], 5 * g1[1] + 3 * g2[1]];
        let b2 = [8 * g1[0] + 5 * g2[0], 8 * g1[1] + 5 * g2[1]];
        assert_eq!(b1, [12, 11]);
        assert_eq!(b2, [19, 18]);
        assert_eq!(det(b1, b2), det(g1, g2)); // 같은 격자
        let (r1, r2) = gauss_reduce(b1, b2);
        assert_eq!(det(r1, r2), 7);
        assert_eq!(dot(r1, r1), 5); // 최단 길이^2 = 5
        assert!(dot(r2, r2) <= 10);
        // 축소 조건 |<b1,b2>| <= |b1|^2 / 2
        assert!(2 * dot(r1, r2).abs() <= dot(r1, r1));
    }

    #[test]
    fn shortest_by_brute_force() {
        let (b1, b2) = ([1001, 1], [2000, 3]);
        let (r1, _) = gauss_reduce(b1, b2);
        let mut best = i64::MAX;
        for x in -60i64..=60 {
            for y in -60i64..=60 {
                if (x, y) == (0, 0) {
                    continue;
                }
                let v = [x * b1[0] + y * b2[0], x * b1[1] + y * b2[1]];
                best = best.min(dot(v, v));
            }
        }
        assert_eq!(dot(r1, r1), best);
    }
}
