//! 암호문 연산: 덧셈, 키 스위칭, 곱셈, 재스케일, 회전.
use crate::ckks::{automorph_int, Ckks, Ct, Keys, Ksk};
use crate::encoding::C;
use crate::ring::{to_mod, Poly};

impl Ckks {
    pub fn add(&self, a: &Ct, b: &Ct) -> Ct {
        assert_eq!(a.level, b.level);
        let mods = self.par.mods(a.level);
        Ct {
            c0: a.c0.add(&b.c0, mods),
            c1: a.c1.add(&b.c1, mods),
            ..a.clone()
        }
    }

    /// 상수 c 를 모든 슬롯에 더한다.
    pub fn add_const(&self, a: &Ct, c: f64) -> Ct {
        let mods = self.par.mods(a.level);
        let mut r = a.clone();
        let v = (c * a.scale).round() as i128;
        for (k, &q) in mods.iter().enumerate() {
            r.c0.c[k][0] = (r.c0.c[k][0] + to_mod(v, q)) % q;
        }
        r
    }

    /// 핵심: d 를 RNS 자리로 쪼개 키와 곱하고 P 로 나눈다.
    /// 결과 (u0, u1) 는 u0 + u1 s ~ d s'.
    pub fn key_switch(&self, d: &Poly, l: usize, k: &Ksk) -> (Poly, Poly) {
        let n = self.par.n;
        let ext = self.par.ext(l);
        let lmax = self.par.max_level();
        let pick = |x: &Poly| {
            let mut c = x.c[..=l].to_vec();
            c.push(x.c[lmax + 1].clone());
            Poly { c }
        };
        let mut u0 = Poly::zero(n, l + 2);
        let mut u1 = Poly::zero(n, l + 2);
        for j in 0..=l {
            // 자리 d_j = [d]_{q_j} 를 모든 법으로 올린다.
            let dj: Vec<i128> = d.c[j].iter().map(|&x| x as i128).collect();
            let dp = Poly::from_signed(&dj, &ext);
            u0 = u0.add(&dp.mul(&pick(&k.b[j]), &ext), &ext);
            u1 = u1.add(&dp.mul(&pick(&k.a[j]), &ext), &ext);
        }
        (u0.divide_last(&ext), u1.divide_last(&ext))
    }

    /// 텐서곱 후 재선형화. 척도는 곱해진다(재스케일 전).
    pub fn mul(&self, a: &Ct, b: &Ct, keys: &Keys) -> Ct {
        assert_eq!(a.level, b.level);
        let l = a.level;
        let mods = self.par.mods(l);
        let d0 = a.c0.mul(&b.c0, mods);
        let d1 = a.c0.mul(&b.c1, mods).add(&a.c1.mul(&b.c0, mods), mods);
        let d2 = a.c1.mul(&b.c1, mods);
        let (u0, u1) = self.key_switch(&d2, l, &keys.rlk);
        Ct {
            c0: d0.add(&u0, mods),
            c1: d1.add(&u1, mods),
            level: l,
            scale: a.scale * b.scale,
        }
    }

    /// 재스케일: q_l 로 나누고 레벨을 하나 내린다.
    pub fn rescale(&self, a: &Ct) -> Ct {
        let mods = self.par.mods(a.level);
        Ct {
            c0: a.c0.divide_last(mods),
            c1: a.c1.divide_last(mods),
            level: a.level - 1,
            scale: a.scale / mods[a.level] as f64,
        }
    }

    /// 나누지 않고 레벨만 낮춘다 (척도 유지).
    pub fn drop_to(&self, a: &Ct, l: usize) -> Ct {
        let mut r = a.clone();
        while r.level > l {
            r.c0 = r.c0.drop_last();
            r.c1 = r.c1.drop_last();
            r.level -= 1;
        }
        r
    }

    /// 평문 벡터와 슬롯별 곱 (척도 q_l 로 인코딩 후 재스케일).
    pub fn mul_plain(&self, a: &Ct, z: &[C]) -> Ct {
        let l = a.level;
        let ql = self.par.q[l] as f64;
        let pt = self.encode_pt(z, ql, l);
        let mods = self.par.mods(l);
        let r = Ct {
            c0: a.c0.mul(&pt, mods),
            c1: a.c1.mul(&pt, mods),
            level: l,
            scale: a.scale * ql,
        };
        self.rescale(&r)
    }

    pub fn mul_const(&self, a: &Ct, c: f64) -> Ct {
        let z = vec![C::new(c, 0.0); self.par.n / 2];
        self.mul_plain(a, &z)
    }

    /// 왼쪽 회전: 슬롯 j <- 슬롯 j+k.
    pub fn rotate(&self, a: &Ct, k: usize, keys: &Keys) -> Ct {
        let g = self.galois(k);
        if g == 1 {
            return a.clone();
        }
        let mods = self.par.mods(a.level);
        let c0 = a.c0.automorph(g, mods);
        let c1 = a.c1.automorph(g, mods);
        let ksk = keys.rot.get(&g).expect("회전 키 없음");
        let (u0, u1) = self.key_switch(&c1, a.level, ksk);
        Ct {
            c0: c0.add(&u0, mods),
            c1: u1,
            ..a.clone()
        }
    }

    /// 켤레: X -> X^{2N-1}. 키는 rots 에 n 을 넣으면 생기지 않으므로
    /// 별도 생성한다.
    pub fn conj_key(&mut self, keys: &mut Keys) {
        let g = 2 * self.par.n - 1;
        let sg = automorph_int(&keys.s, g);
        let s = keys.s.clone();
        let k = self.gen_ksk(&s, &sg);
        keys.rot.insert(g, k);
    }

    pub fn conjugate(&self, a: &Ct, keys: &Keys) -> Ct {
        let g = 2 * self.par.n - 1;
        let mods = self.par.mods(a.level);
        let c0 = a.c0.automorph(g, mods);
        let c1 = a.c1.automorph(g, mods);
        let (u0, u1) = self.key_switch(&c1, a.level, &keys.rot[&g]);
        Ct {
            c0: c0.add(&u0, mods),
            c1: u1,
            ..a.clone()
        }
    }
}
