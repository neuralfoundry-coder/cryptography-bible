//! 야오 가블드 회로. 선마다 라벨 두 개(0, 1)를 두고,
//! 라벨 마지막 비트를 색 비트로 쓰는 point-and-permute.
use crate::Rng;
use sha2::{Digest, Sha256};

pub type Label = [u8; 16];

#[derive(Clone, Copy, Debug)]
pub enum Op {
    And,
    Xor,
}

/// 게이트: 입력 선 a, b → 출력 선 out.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub op: Op,
    pub a: usize,
    pub b: usize,
    pub out: usize,
}

pub struct Circuit {
    pub wires: usize,
    pub gates: Vec<Gate>,
    pub outputs: Vec<usize>,
}

/// 가블러가 넘기는 것: 게이트마다 암호문 4개 +
/// 출력 선의 디코딩 정보(0 라벨의 색 비트).
pub struct Garbled {
    pub tables: Vec<[Label; 4]>,
    pub decode: Vec<u8>,
}

pub fn color(l: &Label) -> usize {
    (l[15] & 1) as usize
}

/// H(ka, kb, gate) 로 만든 일회용 패드.
fn pad(ka: &Label, kb: &Label, g: usize) -> Label {
    let mut h = Sha256::new();
    h.update(ka);
    h.update(kb);
    h.update((g as u64).to_le_bytes());
    let d = h.finalize();
    let mut p = [0u8; 16];
    p.copy_from_slice(&d[..16]);
    p
}

fn xor(a: &Label, b: &Label) -> Label {
    let mut r = [0u8; 16];
    for i in 0..16 {
        r[i] = a[i] ^ b[i];
    }
    r
}

/// 모든 선의 (라벨0, 라벨1) 을 만들고 표를 암호화한다.
pub fn garble(c: &Circuit, rng: &mut Rng) -> (Vec<[Label; 2]>, Garbled) {
    let mut lab = Vec::with_capacity(c.wires);
    for _ in 0..c.wires {
        let mut l0 = rng.label();
        let mut l1 = rng.label();
        // 두 라벨의 색 비트는 서로 반대여야 한다.
        let r = (rng.next_u64() & 1) as u8;
        l0[15] = (l0[15] & !1) | r;
        l1[15] = (l1[15] & !1) | (r ^ 1);
        lab.push([l0, l1]);
    }
    let mut tables = Vec::new();
    for (gi, g) in c.gates.iter().enumerate() {
        let mut t = [[0u8; 16]; 4];
        for va in 0..2 {
            for vb in 0..2 {
                let v = match g.op {
                    Op::And => va & vb,
                    Op::Xor => va ^ vb,
                };
                let (ka, kb) = (&lab[g.a][va], &lab[g.b][vb]);
                let row = 2 * color(ka) + color(kb);
                t[row] = xor(&pad(ka, kb, gi), &lab[g.out][v]);
            }
        }
        tables.push(t);
    }
    let decode = c.outputs.iter().map(|&w| color(&lab[w][0]) as u8);
    let decode = decode.collect();
    (lab, Garbled { tables, decode })
}

/// 평가자: 입력 라벨만 가지고 게이트마다 한 줄씩 복호.
pub fn evaluate(
    c: &Circuit,
    gc: &Garbled,
    inputs: &[(usize, Label)],
) -> Vec<u8> {
    let mut w: Vec<Option<Label>> = vec![None; c.wires];
    for &(i, l) in inputs {
        w[i] = Some(l);
    }
    for (gi, g) in c.gates.iter().enumerate() {
        let ka = w[g.a].expect("입력 라벨 없음");
        let kb = w[g.b].expect("입력 라벨 없음");
        let row = 2 * color(&ka) + color(&kb);
        w[g.out] = Some(xor(&pad(&ka, &kb, gi), &gc.tables[gi][row]));
    }
    c.outputs
        .iter()
        .zip(&gc.decode)
        .map(|(&o, &d)| color(&w[o].unwrap()) as u8 ^ d)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_and_gate_truth_table() {
        let c = Circuit {
            wires: 3,
            gates: vec![Gate {
                op: Op::And,
                a: 0,
                b: 1,
                out: 2,
            }],
            outputs: vec![2],
        };
        for a in 0..2 {
            for b in 0..2 {
                let mut rng = Rng(100 + 2 * a as u64 + b as u64);
                let (lab, gc) = garble(&c, &mut rng);
                let inp = [(0, lab[0][a]), (1, lab[1][b])];
                assert_eq!(evaluate(&c, &gc, &inp), vec![(a & b) as u8]);
            }
        }
    }
}
