//! 응용 1: 암호화된 벡터와 평문 가중치의 내적
//! 응용 2: 단순 PIR (질의 = 암호화된 원-핫 벡터)
use crate::batch::{decode, encode, sum_slots};
use crate::bfv::{self, Client, Ct, EvalKeys};
use crate::ring::{N, T};

/// 서버: <x, w> mod t 를 모든 슬롯에 담은 암호문
pub fn dot(ct_x: &Ct, w: &[u64], ek: &EvalKeys) -> Ct {
    let prod = bfv::mul_plain(ct_x, &encode(w));
    sum_slots(&prod, ek)
}

/// DB: rows x N 칸. 색인 idx = row * N + col
pub struct PirServer {
    pub rows: Vec<Vec<u64>>,
}

impl PirServer {
    pub fn new(db: &[u64]) -> Self {
        let rows = db.chunks(N).map(|c| c.to_vec()).collect();
        PirServer { rows }
    }
    /// 행마다 질의와 내적한 암호문 하나씩
    pub fn answer(&self, q: &Ct, ek: &EvalKeys) -> Vec<Ct> {
        self.rows.iter().map(|r| dot(q, r, ek)).collect()
    }
}

/// 클라이언트: 열 col 만 1 인 원-핫 벡터를 암호화
pub fn pir_query(cl: &mut Client, idx: usize) -> (Ct, usize) {
    let mut v = vec![0u64; N];
    v[idx % N] = 1;
    (cl.encrypt(&encode(&v)), idx / N)
}

pub fn pir_decode(cl: &Client, ans: &[Ct], row: usize) -> u64 {
    decode(&cl.decrypt(&ans[row]))[0]
}

/// 평문 기준값
pub fn dot_plain(x: &[u64], w: &[u64]) -> u64 {
    x.iter().zip(w).map(|(a, b)| a * b).sum::<u64>() % T
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_dot_product() {
        let mut cl = Client::new(1);
        let ek = cl.eval_keys();
        let x: Vec<u64> = (0..N as u64).map(|i| (3 * i + 1) % 10).collect();
        let w: Vec<u64> = (0..N as u64).map(|i| (i * i) % 7).collect();
        let ct = cl.encrypt(&encode(&x));
        let r = dot(&ct, &w, &ek);
        let out = decode(&cl.decrypt(&r));
        let want = dot_plain(&x, &w);
        assert!(out.iter().all(|&v| v == want));
        println!(
            "dot = {want}, budget {:.1} -> {:.1} bits",
            cl.noise_budget(&ct),
            cl.noise_budget(&r)
        );
    }

    #[test]
    fn pir_every_index() {
        let mut cl = Client::new(2);
        let ek = cl.eval_keys();
        let db: Vec<u64> =
            (0..3 * N as u64).map(|i| (i * 37 + 11) % T).collect();
        let srv = PirServer::new(&db);
        for (idx, &want) in db.iter().enumerate() {
            let (q, row) = pir_query(&mut cl, idx);
            let ans = srv.answer(&q, &ek);
            assert_eq!(pir_decode(&cl, &ans, row), want);
        }
    }
}
