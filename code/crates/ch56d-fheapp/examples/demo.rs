use ch56d_fheapp::apps::*;
use ch56d_fheapp::batch::{decode, encode};
use ch56d_fheapp::bfv::{self, Client};
use ch56d_fheapp::polyeval::*;
use ch56d_fheapp::ring::{N, T};

fn main() {
    let mut cl = Client::new(7);
    let ek = cl.eval_keys();
    let x: Vec<u64> = (0..N as u64).map(|i| i % 5).collect();
    let w: Vec<u64> = (0..N as u64).map(|i| (i + 1) % 4).collect();
    let ct = cl.encrypt(&encode(&x));
    println!("fresh budget   : {:.1} bits", cl.noise_budget(&ct));
    let r = dot(&ct, &w, &ek);
    let got = decode(&cl.decrypt(&r))[0];
    println!("dot  enc={got} plain={}", dot_plain(&x, &w));
    println!("after dot      : {:.1} bits", cl.noise_budget(&r));

    let db: Vec<u64> =
        (0..4 * N as u64).map(|i| (i * 13 + 5) % T).collect();
    let srv = PirServer::new(&db);
    let (q, row) = pir_query(&mut cl, 42);
    let ans = srv.answer(&q, &ek);
    println!("PIR  db[42]={} got={}", db[42], pir_decode(&cl, &ans, row));

    let one = cl.encrypt(&encode(&x));
    let sq = bfv::mul(&one, &one, &ek);
    println!("after 1 mul    : {:.1} bits", cl.noise_budget(&sq));
    let c = [5u64, 1, 0, 3, 0, 0, 2, 0, 1];
    let v: Vec<u64> = (0..N as u64).collect();
    let xe = cl.encrypt(&encode(&v));
    for (name, e) in [
        ("horner", horner(&xe, &c, &ek)),
        ("tree  ", power_tree(&xe, &c, &ek)),
    ] {
        let ok = decode(&cl.decrypt(&e.ct))
            == v.iter().map(|&a| eval_plain(a, &c, T)).collect::<Vec<_>>();
        println!(
            "{name} depth {} muls {} budget {:4.1} correct {ok}",
            e.depth,
            e.muls,
            cl.noise_budget(&e.ct)
        );
    }
}
