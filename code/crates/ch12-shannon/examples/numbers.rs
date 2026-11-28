//! cargo run --example numbers
use ch12_shannon::{avalanche::aes_flip, entropy::*, spn};

fn main() {
    let h1 = entropy(&ENGLISH);
    println!("영어 1차 엔트로피 H1 = {h1:.3} 비트/글자");
    println!("log2 26 = {:.3}", 26f64.log2());
    let hk = log2_factorial(26);
    println!("단일 치환 H(K) = log2 26! = {hk:.2}");
    for d in [3.2, 4.7 - h1] {
        println!("D={d:.2} → U = {:.1} 글자", unicity(hk, d));
    }
    for n in [10.0, 20.0, 25.0, 30.0] {
        let s = spurious_keys(hk, 3.2, n);
        println!("n={n}: 거짓 키 기대치 {s:.3e}");
    }
    let k = [0x3A94, 0xD63F, 0x1B70, 0x88C2, 0x5E01, 0x7FA6];
    for r in 1..=5 {
        println!("SPN {r}R 눈사태: {:.2}/16", spn::avalanche(&k, r));
    }
    let avg: f64 = (0..128)
        .map(|i| aes_flip([7; 16], [0; 16], i) as f64)
        .sum::<f64>()
        / 128.0;
    println!("AES-128 눈사태: {avg:.2}/128");
}
