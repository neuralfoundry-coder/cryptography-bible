//! 56B장: 장난감 TFHE. 32비트 토러스 위의 LWE/GLWE/GGSW,
//! 외부곱, CMux, 블라인드 회전, 표본 추출, 키 전환으로
//! 프로그래머블 부트스트래핑(PBS)을 직접 구현한다.
//! 매개변수는 학습용이며 안전하지 않다.
pub mod glwe;
pub mod integer;
pub mod lwe;
pub mod pbs;
pub mod torus;

#[cfg(test)]
mod tests {
    use crate::glwe::*;
    use crate::integer::*;
    use crate::pbs::*;
    use crate::torus::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    fn keys() -> (StdRng, ClientKey, ServerKey) {
        let mut rng = StdRng::seed_from_u64(56);
        let ck = ClientKey::new(&mut rng, TOY);
        let sk = ck.server_key(&mut rng);
        (rng, ck, sk)
    }

    #[test]
    fn encode_roundtrip() {
        for m in 0..8 {
            let x = encode(m, 8).wrapping_add(1 << 20);
            assert_eq!(decode(x, 8), m);
        }
    }

    #[test]
    fn decompose_recomposes() {
        let g = Gadget {
            base_log: 8,
            level: 3,
        };
        let mut rng = StdRng::seed_from_u64(1);
        for _ in 0..1000 {
            let x: u32 = rng.gen();
            let r = g.decompose(x).iter().enumerate().fold(
                0u32,
                |a, (j, &d)| {
                    a.wrapping_add((d as u32).wrapping_mul(g.factor(j)))
                },
            );
            // 버린 하위 8비트만큼만 다르다.
            assert!(signed(r.wrapping_sub(x)).abs() <= 128);
        }
    }

    #[test]
    fn external_product_and_cmux() {
        let mut rng = StdRng::seed_from_u64(2);
        let k = GlweKey::generate(&mut rng, 256);
        let m: Poly = (0..256).map(|i| encode(i % 4, 4)).collect();
        let c = k.encrypt(&mut rng, &m, TOY.glwe_sigma);
        let z: Poly = vec![encode(3, 4); 256];
        let cz = k.encrypt(&mut rng, &z, TOY.glwe_sigma);
        for bit in 0..2 {
            let g = k.encrypt_ggsw(&mut rng, bit, TOY.pbs, TOY.glwe_sigma);
            let ep = k.phase(&external_product(&g, &c));
            let mx = k.phase(&cmux(&g, &cz, &c));
            for i in 0..256 {
                assert_eq!(decode(ep[i], 4), bit as u64 * (i as u64 % 4));
                let want = if bit == 1 { i as u64 % 4 } else { 3 };
                assert_eq!(decode(mx[i], 4), want);
            }
        }
    }

    #[test]
    fn rotation_is_negacyclic() {
        let p: Poly = vec![1, 2, 3, 4];
        assert_eq!(rotate(&p, 1), vec![4u32.wrapping_neg(), 1, 2, 3]);
        assert_eq!(
            rotate(&p, 4),
            p.iter().map(|x| x.wrapping_neg()).collect::<Vec<_>>()
        );
        assert_eq!(rotate(&p, 8), p);
    }

    #[test]
    fn pbs_evaluates_any_3bit_lut() {
        let (mut rng, ck, sk) = keys();
        // 임의의 표: 순열이 아닌 함수도 된다.
        let table = [5u64, 0, 7, 7, 2, 1, 6, 3];
        for m in 0..8 {
            let c = ck.encrypt(&mut rng, m, 8);
            let r = sk.apply(&c, 8, |x| table[x as usize]);
            assert_eq!(ck.decrypt(&r, 8), table[m as usize]);
        }
    }

    #[test]
    fn nand_truth_table_and_chain() {
        let (mut rng, ck, sk) = keys();
        for a in 0..2 {
            for b in 0..2 {
                let ca = ck.encrypt(&mut rng, a, BIT_SPACE);
                let cb = ck.encrypt(&mut rng, b, BIT_SPACE);
                let r = sk.nand(&ca, &cb);
                assert_eq!(ck.decrypt(&r, BIT_SPACE), 1 - (a & b));
                let x = sk.xor(&ca, &cb);
                assert_eq!(ck.decrypt(&x, BIT_SPACE), a ^ b);
                let n = sk.not(&ca);
                assert_eq!(ck.decrypt(&n, BIT_SPACE), 1 - a);
            }
        }
        // PBS 출력은 다시 PBS 입력이 된다: 깊이 20 의 NAND 사슬.
        let mut c = ck.encrypt(&mut rng, 1, BIT_SPACE);
        let one = ck.encrypt(&mut rng, 1, BIT_SPACE);
        let mut want = 1;
        for _ in 0..20 {
            c = sk.nand(&c, &one);
            want = 1 - want;
            assert_eq!(ck.decrypt(&c, BIT_SPACE), want);
        }
    }

    #[test]
    fn pbs_resets_noise() {
        let (mut rng, ck, sk) = keys();
        // 같은 암호문을 64번 더해 잡음을 키운다(값 0 유지).
        let z = ck.encrypt(&mut rng, 0, 8);
        let mut big = z.clone();
        for _ in 0..63 {
            big = big.add(&z);
        }
        let e_big = signed(ck.lwe.phase(&big)).abs();
        let fresh = sk.apply(&big, 8, |x| x);
        let e_new = signed(ck.lwe.phase(&fresh)).abs();
        assert_eq!(ck.decrypt(&fresh, 8), 0);
        assert!(e_new < (1 << 26), "PBS 후 잡음 {e_new}");
        let _ = e_big;
    }

    #[test]
    fn bivariate_lut() {
        let (mut rng, ck, sk) = keys();
        for x in 0..4 {
            for y in 0..4 {
                let cx = ck.encrypt(&mut rng, x, 16);
                let cy = ck.encrypt(&mut rng, y, 16);
                let r = sk.bivariate(&cx, &cy, 4, |a, b| a.max(b));
                assert_eq!(ck.decrypt(&r, 16), x.max(y));
            }
        }
    }

    #[test]
    fn radix_8bit_addition() {
        let (mut rng, ck, sk) = keys();
        let enc = |rng: &mut StdRng, v: u64| {
            RadixCt(
                (0..4)
                    .map(|i| {
                        ck.encrypt(rng, (v >> (2 * i)) & 3, BLOCK_SPACE)
                    })
                    .collect(),
            )
        };
        let dec = |c: &RadixCt| {
            c.0.iter()
                .enumerate()
                .map(|(i, b)| ck.decrypt(b, BLOCK_SPACE) << (2 * i))
                .sum::<u64>()
        };
        for (a, b) in [(200u64, 99u64), (255, 1), (37, 141)] {
            let s = sk.radix_add(&enc(&mut rng, a), &enc(&mut rng, b));
            assert_eq!(dec(&s), (a + b) % 256);
        }
    }
}
