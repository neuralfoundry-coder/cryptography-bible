//! 응용 3: 같은 다항식, 다른 곱셈 깊이.
//! Horner 는 곱셈 d-1 번이지만 깊이도 d-1.
//! 거듭제곱 트리는 깊이 ceil(log2 d).
use crate::bfv::{self, Ct, EvalKeys};

/// 평가 결과와 곱셈 깊이, 암호문 곱셈 횟수
pub struct Eval {
    pub ct: Ct,
    pub depth: usize,
    pub muls: usize,
}

/// p(x) = c[0] + c[1] x + ... + c[d] x^d
pub fn horner(x: &Ct, c: &[u64], ek: &EvalKeys) -> Eval {
    let d = c.len() - 1;
    let mut acc = bfv::add_scalar(&bfv::mul_scalar(x, c[d]), c[d - 1]);
    let mut muls = 0;
    for i in (0..d - 1).rev() {
        acc = bfv::add_scalar(&bfv::mul(&acc, x, ek), c[i]);
        muls += 1;
    }
    Eval {
        ct: acc,
        depth: muls,
        muls,
    }
}

/// x^1..x^d 를 깊이 최소로 만든 뒤 선형 결합
pub fn power_tree(x: &Ct, c: &[u64], ek: &EvalKeys) -> Eval {
    let d = c.len() - 1;
    let mut pw: Vec<Ct> = vec![x.clone(), x.clone()];
    let mut dep = vec![0usize, 0];
    let mut muls = 0;
    for k in 2..=d {
        // k = hi + (k - hi), hi = k 이하 최대 2의 거듭제곱
        let hi = 1 << (usize::BITS - 1 - k.leading_zeros());
        let lo = if hi == k { k / 2 } else { k - hi };
        let a = if hi == k { k / 2 } else { hi };
        pw.push(bfv::mul(&pw[a], &pw[lo], ek));
        dep.push(dep[a].max(dep[lo]) + 1);
        muls += 1;
    }
    let mut acc = bfv::mul_scalar(&pw[1], c[1]);
    for k in 2..=d {
        acc = bfv::add(&acc, &bfv::mul_scalar(&pw[k], c[k]));
    }
    Eval {
        ct: bfv::add_scalar(&acc, c[0]),
        depth: dep[d],
        muls,
    }
}

pub fn eval_plain(v: u64, c: &[u64], t: u64) -> u64 {
    c.iter().rev().fold(0, |acc, &ci| (acc * v + ci) % t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch::{decode, encode};
    use crate::bfv::Client;
    use crate::ring::{N, T};

    #[test]
    fn depth_matters() {
        let mut cl = Client::new(3);
        let ek = cl.eval_keys();
        let v: Vec<u64> = (0..N as u64).collect();
        let x = cl.encrypt(&encode(&v));
        let c = [5u64, 1, 0, 3, 0, 0, 2, 0, 1]; // 차수 8
        let want: Vec<u64> =
            v.iter().map(|&a| eval_plain(a, &c, T)).collect();
        let h = horner(&x, &c, &ek);
        let p = power_tree(&x, &c, &ek);
        let hb = cl.noise_budget(&h.ct);
        let pb = cl.noise_budget(&p.ct);
        println!("fresh budget {:.1}", cl.noise_budget(&x));
        println!(
            "horner: depth {} muls {} budget {hb:.1}",
            h.depth, h.muls
        );
        println!(
            "tree:   depth {} muls {} budget {pb:.1}",
            p.depth, p.muls
        );
        assert_eq!(p.depth, 3);
        assert_eq!(decode(&cl.decrypt(&p.ct)), want);
        assert_ne!(decode(&cl.decrypt(&h.ct)), want);
    }
}
