use ch08_vigenere::analysis::*;
use ch08_vigenere::cipher::*;
use ch08_vigenere::corpus::SAMPLE;

fn main() {
    let m = normalize(SAMPLE);
    let c = vigenere_enc(&m, &normalize("BELLASO"));
    println!(
        "길이 {} / IC 평문 {:.4} 암호문 {:.4}",
        m.len(),
        ioc(&m),
        ioc(&c)
    );
    println!("프리드먼 추정: {:.2}", friedman(&c));
    let v = factor_votes(&kasiski(&c, 3), 12);
    println!("카시스키 득표: {:?}", &v[..5]);
    for l in 1..=10 {
        let a: f64 =
            (0..l).map(|i| ioc(&column(&c, l, i))).sum::<f64>() / l as f64;
        println!("L={l:2} 평균 IC {a:.4}");
    }
    let k = recover_key(&c, guess_len(&c, 20));
    println!("복구한 키: {}", to_text(&k));
    println!("상대 이동: {:?}", relative_shifts(&c, 7));
}
