use ch58_shor::{grover, shor};

fn main() {
    for n in [15u64, 21, 33, 35, 39] {
        match shor::factor(n, n) {
            Some((p, q, a, r, k)) => {
                println!("N={n:>3}: {p} x {q}  (a={a}, r={r}, 시도 {k})")
            }
            None => println!("N={n}: 실패"),
        }
    }
    for q in [4u32, 8, 12, 16] {
        let k = grover::optimal_iters(q);
        let p = grover::run(q, 3, k);
        println!("qubits={q:>2} 반복={k:>3} 성공확률={p:.4}");
    }
}
