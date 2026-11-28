//! Bonawitz 외(2017) 방식 보안 집계의 축소판.
//! 쌍별 마스크 + 자기 마스크 + 샤미르로 이탈 복구.
use crate::field::{self, shamir_combine, shamir_split};
use crate::prg::{expand, TestRng};

/// 고정소수점 부호화: 실수 -> Z_{2^32}
pub const SCALE: f64 = 65536.0;

pub fn encode(v: &[f64]) -> Vec<u32> {
    v.iter()
        .map(|x| (x * SCALE).round() as i64 as u32)
        .collect()
}

pub fn decode(v: &[u32]) -> Vec<f64> {
    v.iter().map(|&x| x as i32 as f64 / SCALE).collect()
}

fn add_into(acc: &mut [u32], m: &[u32], sign: bool) {
    for (a, b) in acc.iter_mut().zip(m) {
        *a = if sign {
            a.wrapping_add(*b)
        } else {
            a.wrapping_sub(*b)
        };
    }
}

fn seed_of(shared: u64) -> [u8; 8] {
    shared.to_le_bytes()
}

pub struct Client {
    pub id: usize,
    sk: u64,
    pub pk: u64,
    b: u64,
}

/// 1단계: 키 공개와 비밀 몫 배포의 결과
pub struct Setup {
    pub clients: Vec<Client>,
    pub pks: Vec<u64>,
    /// sk_shares[i][j]: 클라이언트 i 의 sk 몫 중 j 가 가진 것
    pub sk_shares: Vec<Vec<(u64, u64)>>,
    pub b_shares: Vec<Vec<(u64, u64)>>,
    pub t: usize,
}

pub fn setup(n: usize, t: usize, rng: &mut TestRng) -> Setup {
    let mut clients = Vec::new();
    let (mut sks, mut bs) = (Vec::new(), Vec::new());
    for id in 0..n {
        let sk = rng.field();
        let b = rng.field();
        let pk = field::dh_public(sk);
        let c1: Vec<u64> = (1..t).map(|_| rng.field()).collect();
        let c2: Vec<u64> = (1..t).map(|_| rng.field()).collect();
        sks.push(shamir_split(sk, &c1, n as u64));
        bs.push(shamir_split(b, &c2, n as u64));
        clients.push(Client { id, sk, pk, b });
    }
    let pks = clients.iter().map(|c| c.pk).collect();
    Setup {
        clients,
        pks,
        sk_shares: sks,
        b_shares: bs,
        t,
    }
}

/// i 와 j 사이의 쌍별 마스크. i < j 면 더하고 아니면 뺀다.
fn pair_mask(sk_i: u64, pk_j: u64, len: usize) -> Vec<u32> {
    expand(&seed_of(field::dh_shared(sk_i, pk_j)), len)
}

impl Client {
    /// 2단계: 마스킹된 입력 y_i 를 서버로 보낸다
    pub fn masked_input(&self, x: &[u32], pks: &[u64]) -> Vec<u32> {
        let mut y = x.to_vec();
        add_into(&mut y, &expand(&seed_of(self.b), x.len()), true);
        for (j, &pk) in pks.iter().enumerate() {
            if j == self.id {
                continue;
            }
            let m = pair_mask(self.sk, pk, x.len());
            add_into(&mut y, &m, self.id < j);
        }
        y
    }
}

/// 3단계: 서버가 생존자 U 의 y 를 합하고 마스크를 걷어 낸다.
/// 생존자에게는 b 몫을, 이탈자에게는 sk 몫을 요청한다.
pub fn aggregate(
    s: &Setup,
    survivors: &[usize],
    ys: &[(usize, Vec<u32>)],
    len: usize,
) -> Option<Vec<u32>> {
    if survivors.len() < s.t {
        return None; // 임계값 미달: 복구 불가
    }
    let mut z = vec![0u32; len];
    for (_, y) in ys {
        add_into(&mut z, y, true);
    }
    let n = s.pks.len();
    let helpers = &survivors[..s.t];
    for &i in survivors {
        let sh: Vec<_> =
            helpers.iter().map(|&h| s.b_shares[i][h]).collect();
        let b = shamir_combine(&sh);
        add_into(&mut z, &expand(&seed_of(b), len), false);
    }
    for d in (0..n).filter(|d| !survivors.contains(d)) {
        let sh: Vec<_> =
            helpers.iter().map(|&h| s.sk_shares[d][h]).collect();
        let sk_d = shamir_combine(&sh);
        for &j in survivors {
            // 생존자 j 는 d 와의 마스크를 (j<d 면 +) 넣었다
            let m = pair_mask(sk_d, s.pks[j], len);
            add_into(&mut z, &m, j > d);
        }
    }
    Some(z)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(n: usize) -> Vec<Vec<f64>> {
        (0..n)
            .map(|i| vec![0.5 * i as f64, -0.25, 1.0 / (i + 1) as f64])
            .collect()
    }

    fn plain_sum(xs: &[Vec<u32>], who: &[usize]) -> Vec<u32> {
        let mut z = vec![0u32; xs[0].len()];
        for &i in who {
            add_into(&mut z, &xs[i], true);
        }
        z
    }

    #[test]
    fn sum_without_dropout() {
        let mut rng = TestRng(7);
        let s = setup(5, 3, &mut rng);
        let xs: Vec<_> = inputs(5).iter().map(|v| encode(v)).collect();
        let ys: Vec<_> = s
            .clients
            .iter()
            .map(|c| (c.id, c.masked_input(&xs[c.id], &s.pks)))
            .collect();
        // 개별 y 는 x 와 전혀 다르다
        assert_ne!(ys[1].1, xs[1]);
        let all: Vec<usize> = (0..5).collect();
        let z = aggregate(&s, &all, &ys, 3).unwrap();
        assert_eq!(z, plain_sum(&xs, &all));
        let avg: Vec<f64> = decode(&z).iter().map(|v| v / 5.0).collect();
        assert!((avg[1] + 0.25).abs() < 1e-4);
    }

    #[test]
    fn sum_with_dropout() {
        let mut rng = TestRng(99);
        let s = setup(6, 3, &mut rng);
        let xs: Vec<_> = inputs(6).iter().map(|v| encode(v)).collect();
        let survivors = vec![0, 2, 3, 5]; // 1, 4 이탈
        let ys: Vec<_> = survivors
            .iter()
            .map(|&i| (i, s.clients[i].masked_input(&xs[i], &s.pks)))
            .collect();
        let z = aggregate(&s, &survivors, &ys, 3).unwrap();
        assert_eq!(z, plain_sum(&xs, &survivors));
    }

    #[test]
    fn too_many_dropouts() {
        let mut rng = TestRng(1);
        let s = setup(5, 4, &mut rng);
        assert!(aggregate(&s, &[0, 1, 2], &[], 3).is_none());
    }

    #[test]
    fn shamir_threshold() {
        let sh = shamir_split(123456789, &[11, 22], 5);
        assert_eq!(shamir_combine(&sh[1..4]), 123456789);
        // 몫 두 개로는 다른 값이 나온다
        assert_ne!(shamir_combine(&sh[..2]), 123456789);
    }
}
