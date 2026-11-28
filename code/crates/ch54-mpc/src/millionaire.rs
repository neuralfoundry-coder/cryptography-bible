//! 야오의 백만장자 문제: 앨리스(가블러)의 x 와
//! 밥(평가자)의 y 를 비교해 [x > y] 만 알아낸다.
use crate::garble::{evaluate, garble, Circuit, Gate, Op};
use crate::ot::run_ot;
use crate::Rng;

/// n비트 비교 회로 x > y.
/// 선 배치: x_i = i, y_i = n + i, 상수 0 = 2n (가블러 소유).
/// 하위 비트부터 c <- (x xor c) and (y xor c) xor x 를
/// 반복한다(올림수 형태 비교기, AND 는 비트당 하나).
pub fn greater_than(n: usize) -> Circuit {
    let mut gates = Vec::new();
    let mut next = 2 * n + 1;
    let mut c = 2 * n; // 처음 c = 0
    for i in 0..n {
        let (x, y) = (i, n + i);
        let t1 = next;
        let t2 = next + 1;
        let t3 = next + 2;
        let t4 = next + 3;
        next += 4;
        gates.push(Gate {
            op: Op::Xor,
            a: x,
            b: c,
            out: t1,
        });
        gates.push(Gate {
            op: Op::Xor,
            a: y,
            b: c,
            out: t2,
        });
        gates.push(Gate {
            op: Op::And,
            a: t1,
            b: t2,
            out: t3,
        });
        gates.push(Gate {
            op: Op::Xor,
            a: t3,
            b: x,
            out: t4,
        });
        c = t4;
    }
    Circuit {
        wires: next,
        gates,
        outputs: vec![c],
    }
}

/// 전체 프로토콜. 밥의 입력 라벨은 비트마다 OT 로 받는다.
pub fn millionaire(x: u64, y: u64, n: usize, seed: u64) -> bool {
    let c = greater_than(n);
    let mut rng = Rng(seed);
    let (lab, gc) = garble(&c, &mut rng);
    let mut inputs = Vec::new();
    for i in 0..n {
        // 앨리스는 자기 비트의 라벨을 그냥 보낸다.
        inputs.push((i, lab[i][((x >> i) & 1) as usize]));
        // 밥은 OT 로 자기 비트의 라벨 하나만 받는다.
        let bit = ((y >> i) & 1) as u8;
        let (a, b) = (rng.next_u64(), rng.next_u64());
        let got = run_ot(lab[n + i], bit, a, b);
        inputs.push((n + i, got));
    }
    inputs.push((2 * n, lab[2 * n][0]));
    evaluate(&c, &gc, &inputs)[0] == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_4bit() {
        for x in 0..16 {
            for y in 0..16 {
                let s = 1000 + 16 * x + y;
                assert_eq!(millionaire(x, y, 4, s), x > y, "{x} {y}");
            }
        }
    }

    #[test]
    fn millionaires_32bit() {
        let (alice, bob) = (3_500_000_000u64, 2_100_000_000u64);
        assert!(millionaire(alice, bob, 32, 54));
        assert!(!millionaire(bob, alice, 32, 55));
        assert!(!millionaire(alice, alice, 32, 56));
    }
}
