//! 가법 비밀 분산(Z_(2^64)) 과 비버 삼중쌍 곱셈.
//! 값 x 는 x = x_1 + ... + x_n (mod 2^64) 로 나뉜다.
use crate::Rng;

pub fn share(x: u64, n: usize, rng: &mut Rng) -> Vec<u64> {
    let mut v: Vec<u64> = (1..n).map(|_| rng.next_u64()).collect();
    let s = v.iter().fold(0u64, |a, &b| a.wrapping_add(b));
    v.push(x.wrapping_sub(s));
    v
}

pub fn open(s: &[u64]) -> u64 {
    s.iter().fold(0u64, |a, &b| a.wrapping_add(b))
}

/// 덧셈: 각자 로컬로 더하면 끝 (통신 없음).
pub fn add(a: &[u64], b: &[u64]) -> Vec<u64> {
    a.iter().zip(b).map(|(x, y)| x.wrapping_add(*y)).collect()
}

/// 공개 상수 곱도 로컬.
pub fn mul_const(a: &[u64], k: u64) -> Vec<u64> {
    a.iter().map(|x| x.wrapping_mul(k)).collect()
}

/// 전처리 단계의 산물: c = a * b 인 삼중쌍의 몫.
pub struct Triple {
    pub a: Vec<u64>,
    pub b: Vec<u64>,
    pub c: Vec<u64>,
}

/// 신뢰 딜러(또는 OT·동형암호 기반 오프라인 단계).
pub fn dealer_triple(n: usize, rng: &mut Rng) -> Triple {
    let a = rng.next_u64();
    let b = rng.next_u64();
    Triple {
        a: share(a, n, rng),
        b: share(b, n, rng),
        c: share(a.wrapping_mul(b), n, rng),
    }
}

/// 비버 곱셈. d = x - a, e = y - b 만 공개되고
/// z = c + d b + e a + d e 가 된다(d e 는 한 명만 더함).
pub fn mul(x: &[u64], y: &[u64], t: &Triple) -> (Vec<u64>, u64, u64) {
    let n = x.len();
    let ds: Vec<u64> = (0..n).map(|i| x[i].wrapping_sub(t.a[i])).collect();
    let es: Vec<u64> = (0..n).map(|i| y[i].wrapping_sub(t.b[i])).collect();
    let (d, e) = (open(&ds), open(&es)); // 1라운드 통신
    let z = (0..n)
        .map(|i| {
            let mut z = t.c[i]
                .wrapping_add(d.wrapping_mul(t.b[i]))
                .wrapping_add(e.wrapping_mul(t.a[i]));
            if i == 0 {
                z = z.wrapping_add(d.wrapping_mul(e));
            }
            z
        })
        .collect();
    (z, d, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_mul() {
        let mut rng = Rng(54);
        let n = 3;
        let x = share(1234, n, &mut rng);
        let y = share(5678, n, &mut rng);
        assert_eq!(open(&add(&x, &y)), 6912);
        assert_eq!(open(&mul_const(&x, 10)), 12340);
        let t = dealer_triple(n, &mut rng);
        let (z, _, _) = mul(&x, &y, &t);
        assert_eq!(open(&z), 1234 * 5678);
    }

    #[test]
    fn inner_product_with_triples() {
        // (x·y) = sum x_i y_i, 삼중쌍 하나씩 소비
        let mut rng = Rng(5);
        let xs = [3u64, 1, 4, 1, 5];
        let ys = [9u64, 2, 6, 5, 3];
        let mut acc = vec![0u64; 2];
        for (a, b) in xs.iter().zip(&ys) {
            let sa = share(*a, 2, &mut rng);
            let sb = share(*b, 2, &mut rng);
            let t = dealer_triple(2, &mut rng);
            acc = add(&acc, &mul(&sa, &sb, &t).0);
        }
        assert_eq!(open(&acc), 27 + 2 + 24 + 5 + 15);
    }

    #[test]
    fn reused_triple_leaks() {
        // 같은 삼중쌍을 두 번 쓰면 d - d' = x - x' 가 공개된다.
        let mut rng = Rng(77);
        let t = dealer_triple(2, &mut rng);
        let x1 = share(100, 2, &mut rng);
        let x2 = share(37, 2, &mut rng);
        let y = share(1, 2, &mut rng);
        let (_, d1, _) = mul(&x1, &y, &t);
        let (_, d2, _) = mul(&x2, &y, &t);
        assert_eq!(d1.wrapping_sub(d2), 63);
    }
}
