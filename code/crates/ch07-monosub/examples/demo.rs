use ch07_monosub::classic::*;
use ch07_monosub::corpus::SAMPLE;
use ch07_monosub::freq::*;
use ch07_monosub::solve::*;

fn main() {
    let m = normalize(&SAMPLE[200..1400]);
    let c = sub_enc(&m, &keyword_key("CRYPTANALYSIS"));
    println!("암호문: {}...", &to_text(&c)[..60]);
    let a = affine_enc(&m, 7, 19).unwrap();
    println!("아핀 해독 키: {:?}", break_affine(&a));
    let lm = Bigram::train(SAMPLE);
    let init = initial_key(&c);
    let mut p: Vec<u8> = c.iter().map(|&y| init[y as usize]).collect();
    println!("빈도 순위만: {}", &to_text(&p)[..60]);
    let dec = solve(&c, &lm, 20);
    p = c.iter().map(|&y| dec[y as usize]).collect();
    println!("언덕 오르기: {}", &to_text(&p)[..60]);
    let ok = p.iter().zip(&m).filter(|(a, b)| a == b).count();
    println!("정확도: {ok}/{}", m.len());
}
