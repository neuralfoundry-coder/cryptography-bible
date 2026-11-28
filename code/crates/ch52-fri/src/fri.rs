//! FRI: 평가값이 차수 < d 다항식에 가까운지 검사.
use crate::field::F;
use crate::merkle::{verify_path, Hash, Tree};
use crate::transcript::Transcript;

/// 한 번 접기: f'(x^2) = (f(x)+f(-x))/2 + b(f(x)-f(-x))/(2x).
/// 크기 n 영역의 i 와 i+n/2 는 서로 x, -x 이다.
pub fn fold(evals: &[F], w: F, beta: F) -> Vec<F> {
    let half = evals.len() / 2;
    let inv2 = F::new(2).inv();
    let winv = w.inv();
    let mut xinv = F::ONE; // x^{-1} = w^{-i}
    let mut out = Vec::with_capacity(half);
    for i in 0..half {
        let (a, b) = (evals[i], evals[i + half]);
        let even = a.add(b).mul(inv2);
        let odd = a.sub(b).mul(inv2).mul(xinv);
        out.push(even.add(beta.mul(odd)));
        xinv = xinv.mul(winv);
    }
    out
}

pub struct QueryLayer {
    pub v: F,
    pub v_sib: F,
    pub path: Vec<Hash>,
    pub path_sib: Vec<Hash>,
}

pub struct Proof {
    pub roots: Vec<Hash>,
    pub last: F,
    pub queries: Vec<Vec<QueryLayer>>,
}

pub struct Params {
    /// 주장하는 차수 상한 d (2의 거듭제곱)
    pub degree_bound: usize,
    /// 영역 크기 n = blowup * d
    pub blowup: usize,
    pub num_queries: usize,
}

fn rounds(p: &Params) -> usize {
    p.degree_bound.trailing_zeros() as usize
}

pub fn prove(p: &Params, evals: &[F]) -> Proof {
    let n = p.degree_bound * p.blowup;
    assert_eq!(evals.len(), n);
    let mut ts = Transcript::new(b"ch52-fri");
    let mut layers = vec![evals.to_vec()];
    let mut trees = vec![];
    let mut roots = vec![];
    let mut w = F::root_of_unity(n as u64);
    // 커밋 단계: 커밋 -> 도전 beta -> 접기 반복
    for _ in 0..rounds(p) {
        let t = Tree::new(layers.last().unwrap());
        ts.absorb(&t.root());
        roots.push(t.root());
        trees.push(t);
        let beta = ts.challenge_field();
        let next = fold(layers.last().unwrap(), w, beta);
        layers.push(next);
        w = w.mul(w);
    }
    // 마지막 층은 상수여야 한다.
    let last = layers.last().unwrap()[0];
    ts.absorb(&last.to_bytes());
    // 질의 단계
    let mut queries = vec![];
    for _ in 0..p.num_queries {
        let mut idx = (ts.challenge_u64() as usize) % n;
        let mut q = vec![];
        for (l, t) in trees.iter().enumerate() {
            let len = layers[l].len();
            let half = len / 2;
            let i = idx % half;
            q.push(QueryLayer {
                v: layers[l][i],
                v_sib: layers[l][i + half],
                path: t.path(i),
                path_sib: t.path(i + half),
            });
            idx = i;
        }
        queries.push(q);
    }
    Proof {
        roots,
        last,
        queries,
    }
}

pub fn verify(p: &Params, proof: &Proof) -> bool {
    let n = p.degree_bound * p.blowup;
    if proof.roots.len() != rounds(p) {
        return false;
    }
    let mut ts = Transcript::new(b"ch52-fri");
    let mut betas = vec![];
    for r in &proof.roots {
        ts.absorb(r);
        betas.push(ts.challenge_field());
    }
    ts.absorb(&proof.last.to_bytes());
    let inv2 = F::new(2).inv();
    for q in &proof.queries {
        let mut idx = (ts.challenge_u64() as usize) % n;
        let mut len = n;
        let mut w = F::root_of_unity(n as u64);
        let mut expect: Option<F> = None;
        for (l, ql) in q.iter().enumerate() {
            let half = len / 2;
            let i = idx % half;
            // 앞 층에서 계산한 값과 일치해야 한다
            if let Some(e) = expect {
                let got = if idx < half { ql.v } else { ql.v_sib };
                if got != e {
                    return false;
                }
            }
            let root = &proof.roots[l];
            if !verify_path(root, i, ql.v, &ql.path)
                || !verify_path(root, i + half, ql.v_sib, &ql.path_sib)
            {
                return false;
            }
            let xinv = w.pow(i as u64).inv();
            let even = ql.v.add(ql.v_sib).mul(inv2);
            let odd = ql.v.sub(ql.v_sib).mul(inv2).mul(xinv);
            expect = Some(even.add(betas[l].mul(odd)));
            idx = i;
            len = half;
            w = w.mul(w);
        }
        if expect != Some(proof.last) {
            return false;
        }
    }
    true
}
