use ch33_dh::arith::*;
use ch33_dh::smallsub::*;

fn main() {
    let (p, q) = next_safe_prime(1 << 40);
    println!("safe p = {p}, q = {q}");
    let wp = weak_prime();
    println!("weak p = {wp}, p-1 = {:?}", wp - 1);
    let v = Victim::new(wp, 0x0123_4567_89AB_CDEF % (wp - 1));
    let (x, m, n) = attack(&v);
    println!("x mod M = {x:#x}, M = {m}, 질의 {n}회");
}
