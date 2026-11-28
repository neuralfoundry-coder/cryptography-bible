//! 바이어슈트라스 곡선 y^2 = x^3 + a x + b (mod p) 의
//! 아핀 좌표 군 법칙.
use crate::field::{add, inv, legendre, mul, sub};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    /// 무한원점 O (항등원)
    Inf,
    Aff(u64, u64),
}

#[derive(Clone, Copy, Debug)]
pub struct Curve {
    pub a: u64,
    pub b: u64,
    pub p: u64,
}

impl Curve {
    /// 판별식 4a^3 + 27b^2 != 0 인지 확인한다.
    pub fn new(a: u64, b: u64, p: u64) -> Option<Self> {
        let d = add(
            mul(4, mul(a, mul(a, a, p), p), p),
            mul(27, mul(b, b, p), p),
            p,
        );
        (d != 0).then_some(Curve { a, b, p })
    }

    /// 우변 x^3 + a x + b
    pub fn rhs(&self, x: u64) -> u64 {
        let p = self.p;
        let x3 = mul(x, mul(x, x, p), p);
        add(add(x3, mul(self.a, x, p), p), self.b, p)
    }

    pub fn on_curve(&self, pt: Point) -> bool {
        match pt {
            Point::Inf => true,
            Point::Aff(x, y) => mul(y, y, self.p) == self.rhs(x),
        }
    }

    pub fn neg(&self, pt: Point) -> Point {
        match pt {
            Point::Inf => Point::Inf,
            Point::Aff(x, y) => Point::Aff(x, sub(0, y, self.p)),
        }
    }

    /// 현-접선 법칙에 따른 점 덧셈 P + Q
    pub fn add(&self, pt: Point, q: Point) -> Point {
        let p = self.p;
        let (x1, y1, x2, y2) = match (pt, q) {
            (Point::Inf, _) => return q,
            (_, Point::Inf) => return pt,
            (Point::Aff(a, b), Point::Aff(c, d)) => (a, b, c, d),
        };
        // 수직선: P + (-P) = O (y=0 인 점의 두 배 포함)
        if x1 == x2 && add(y1, y2, p) == 0 {
            return Point::Inf;
        }
        let lam = if x1 == x2 {
            // 접선 기울기 (3x^2 + a) / 2y
            let num = add(mul(3, mul(x1, x1, p), p), self.a, p);
            mul(num, inv(mul(2, y1, p), p).unwrap(), p)
        } else {
            // 현의 기울기 (y2 - y1) / (x2 - x1)
            let den = inv(sub(x2, x1, p), p).unwrap();
            mul(sub(y2, y1, p), den, p)
        };
        let x3 = sub(sub(mul(lam, lam, p), x1, p), x2, p);
        let y3 = sub(mul(lam, sub(x1, x3, p), p), y1, p);
        Point::Aff(x3, y3)
    }

    /// 왼쪽부터 읽는 두 배-덧셈 스칼라 곱 [k]P
    pub fn mul(&self, k: u64, pt: Point) -> Point {
        let mut r = Point::Inf;
        for i in (0..64).rev() {
            r = self.add(r, r);
            if (k >> i) & 1 == 1 {
                r = self.add(r, pt);
            }
        }
        r
    }

    /// 몽고메리 래더: 비트마다 덧셈 1번, 두 배 1번
    pub fn ladder(&self, k: u64, pt: Point) -> Point {
        let (mut r0, mut r1) = (Point::Inf, pt);
        for i in (0..64).rev() {
            if (k >> i) & 1 == 0 {
                r1 = self.add(r0, r1);
                r0 = self.add(r0, r0);
            } else {
                r0 = self.add(r0, r1);
                r1 = self.add(r1, r1);
            }
        }
        r0
    }

    /// 모든 점을 나열한다 (작은 p 전용).
    pub fn points(&self) -> Vec<Point> {
        let mut v = vec![Point::Inf];
        for x in 0..self.p {
            for y in 0..self.p {
                if self.on_curve(Point::Aff(x, y)) {
                    v.push(Point::Aff(x, y));
                }
            }
        }
        v
    }

    /// 르장드르 기호로 #E 를 센다: p + 1 + sum chi(rhs)
    pub fn order(&self) -> u64 {
        let mut n = 1; // 무한원점
        for x in 0..self.p {
            let r = self.rhs(x);
            n += match legendre(r, self.p) {
                0 => 1,
                1 => 2,
                _ => 0,
            };
        }
        n
    }

    /// 점의 위수: [n]P = O 인 가장 작은 n
    pub fn point_order(&self, pt: Point) -> u64 {
        let mut q = pt;
        let mut n = 1;
        while q != Point::Inf {
            q = self.add(q, pt);
            n += 1;
        }
        n
    }
}
