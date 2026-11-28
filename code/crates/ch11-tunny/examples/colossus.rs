//! cargo run --example colossus
use ch11_tunny::{colossus::run_1_2, ita2, lorenz::Lorenz};

fn main() {
    let text = "AN OBERKOMMANDO DER WEHRMACHT LAGEBERICHT \
        VOM HEERESGRUPPENKOMMANDO SUED FEINDLICHE ANGRIFFE \
        IM RAUM NORDWESTLICH ABGEWIESEN EIGENE VERLUSTE \
        GERING ";
    let mut plain = Vec::new();
    while plain.len() < 4000 {
        plain.extend(ita2::encode(text));
    }
    let mut m = Lorenz::random(2024);
    m.set([17, 22, 5, 9, 13], [30, 1, 44, 12, 7]);
    let w = m.clone();
    let z = m.apply(&plain);
    println!("암호문 앞부분: {}", ita2::decode(&z[..40]));
    let (s1, s2, dots) = run_1_2(&z, &w.chi[0], &w.chi[1]);
    println!("문자 수 {}, 기대 점 수 {}", z.len(), (z.len() - 1) / 2);
    println!("최고점: chi1={s1}, chi2={s2}, 점 {dots}");
}
