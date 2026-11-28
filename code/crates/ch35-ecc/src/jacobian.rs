//! 야코비안 사영좌표 (X:Y:Z) ~ (X/Z^2, Y/Z^3).
//! 덧셈·두 배에서 역원 계산을 없앤다.
use crate::curve::{Curve, Point};
use crate::field::{add, inv, mul, sub};

#[derive(Clone, Copy, Debug)]
pub struct Jac(pub u64, pub u64, pub u64);

impl Curve {
    pub fn to_jac(&self, pt: Point) -> Jac {
        match pt {
            Point::Inf => Jac(1, 1, 0),
            Point::Aff(x, y) => Jac(x, y, 1),
        }
    }

    /// 마지막에 역원 한 번으로 아핀 좌표로 돌아온다.
    pub fn from_jac(&self, j: Jac) -> Point {
        let p = self.p;
        if j.2 == 0 {
            return Point::Inf;
        }
        let zi = inv(j.2, p).unwrap();
        let zi2 = mul(zi, zi, p);
        Point::Aff(mul(j.0, zi2, p), mul(j.1, mul(zi2, zi, p), p))
    }

    /// 두 배: 일반 a 용 공식 (곱셈 약 10회)
    pub fn jdouble(&self, j: Jac) -> Jac {
        let p = self.p;
        let Jac(x, y, z) = j;
        if z == 0 || y == 0 {
            return Jac(1, 1, 0);
        }
        let yy = mul(y, y, p);
        let s = mul(4, mul(x, yy, p), p);
        let z2 = mul(z, z, p);
        let m =
            add(mul(3, mul(x, x, p), p), mul(self.a, mul(z2, z2, p), p), p);
        let x3 = sub(mul(m, m, p), mul(2, s, p), p);
        let y3 =
            sub(mul(m, sub(s, x3, p), p), mul(8, mul(yy, yy, p), p), p);
        let z3 = mul(2, mul(y, z, p), p);
        Jac(x3, y3, z3)
    }

    /// 덧셈: 역원 없이 곱셈만 (약 16회)
    pub fn jadd(&self, j1: Jac, j2: Jac) -> Jac {
        let p = self.p;
        if j1.2 == 0 {
            return j2;
        }
        if j2.2 == 0 {
            return j1;
        }
        let (z1s, z2s) = (mul(j1.2, j1.2, p), mul(j2.2, j2.2, p));
        let u1 = mul(j1.0, z2s, p);
        let u2 = mul(j2.0, z1s, p);
        let s1 = mul(j1.1, mul(z2s, j2.2, p), p);
        let s2 = mul(j2.1, mul(z1s, j1.2, p), p);
        if u1 == u2 {
            return if s1 == s2 {
                self.jdouble(j1)
            } else {
                Jac(1, 1, 0)
            };
        }
        let h = sub(u2, u1, p);
        let r = sub(s2, s1, p);
        let hh = mul(h, h, p);
        let hhh = mul(hh, h, p);
        let v = mul(u1, hh, p);
        let x3 = sub(sub(mul(r, r, p), hhh, p), mul(2, v, p), p);
        let y3 = sub(mul(r, sub(v, x3, p), p), mul(s1, hhh, p), p);
        let z3 = mul(h, mul(j1.2, j2.2, p), p);
        Jac(x3, y3, z3)
    }

    /// 야코비안 좌표로 두 배-덧셈
    pub fn jmul(&self, k: u64, pt: Point) -> Point {
        let base = self.to_jac(pt);
        let mut r = Jac(1, 1, 0);
        for i in (0..64).rev() {
            r = self.jdouble(r);
            if (k >> i) & 1 == 1 {
                r = self.jadd(r, base);
            }
        }
        self.from_jac(r)
    }
}
