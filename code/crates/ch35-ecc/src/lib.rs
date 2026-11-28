//! 35장: 작은 소수체 위 타원곡선의 군 연산.
pub mod curve;
pub mod ecdlp;
pub mod field;
pub mod jacobian;

#[cfg(test)]
mod tests {
    use crate::curve::{Curve, Point};
    use crate::ecdlp::bsgs;
    use crate::field::{legendre, pow};

    /// 교과서 곡선 y^2 = x^3 + 2x + 2 (mod 17), G = (5, 1)
    fn toy() -> (Curve, Point) {
        (Curve::new(2, 2, 17).unwrap(), Point::Aff(5, 1))
    }

    #[test]
    fn group_order_is_19() {
        let (c, g) = toy();
        assert_eq!(c.order(), 19);
        assert_eq!(c.points().len(), 19);
        assert_eq!(c.point_order(g), 19);
        assert_eq!(c.mul(19, g), Point::Inf);
    }

    #[test]
    fn known_multiples() {
        let (c, g) = toy();
        assert_eq!(c.add(g, g), Point::Aff(6, 3));
        assert_eq!(c.mul(3, g), Point::Aff(10, 6));
        assert_eq!(c.mul(18, g), Point::Aff(5, 16));
    }

    #[test]
    fn group_axioms() {
        let (c, _) = toy();
        let pts = c.points();
        for &a in &pts {
            assert_eq!(c.add(a, c.neg(a)), Point::Inf);
            for &b in &pts {
                let ab = c.add(a, b);
                assert!(c.on_curve(ab));
                assert_eq!(ab, c.add(b, a));
                for &d in pts.iter().step_by(3) {
                    let l = c.add(ab, d);
                    let r = c.add(a, c.add(b, d));
                    assert_eq!(l, r);
                }
            }
        }
    }

    #[test]
    fn ladder_and_jacobian_agree() {
        let (c, g) = toy();
        for k in 0..60 {
            let r = c.mul(k, g);
            assert_eq!(c.ladder(k, g), r);
            assert_eq!(c.jmul(k, g), r);
        }
    }

    #[test]
    fn singular_curve_rejected() {
        // y^2 = x^3 (a = b = 0) 은 첨점을 가진다
        assert!(Curve::new(0, 0, 17).is_none());
    }

    #[test]
    fn hasse_bound_and_bsgs() {
        // 조금 더 큰 곡선: p = 10007
        let c = Curve::new(3, 7, 10007).unwrap();
        let n = c.order();
        let p = c.p as f64;
        assert!((n as f64 - p - 1.0).abs() <= 2.0 * p.sqrt());
        // p = 3 mod 4 이므로 sqrt(r) = r^((p+1)/4)
        let x = (1..).find(|&x| legendre(c.rhs(x), c.p) == 1);
        let x = x.unwrap();
        let y = pow(c.rhs(x), (c.p + 1) / 4, c.p);
        let g = Point::Aff(x, y);
        assert!(c.on_curve(g));
        let ord = c.point_order(g);
        let k = 4321 % ord;
        let q = c.mul(k, g);
        assert_eq!(bsgs(&c, g, q, ord), Some(k));
    }
}
