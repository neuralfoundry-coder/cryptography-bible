//! 힐 암호: Z_26 위의 n×n 행렬 곱셈.
//! 평문 블록 p(열벡터)에 대해 c = K p (mod 26).

pub type Mat = Vec<Vec<i64>>;

fn md(a: i64) -> i64 {
    a.rem_euclid(26)
}

/// 26 에 대한 역원 (없으면 None).
pub fn inv26(a: i64) -> Option<i64> {
    (1..26).find(|&x| md(a * x) == 1)
}

fn minor(m: &Mat, r: usize, c: usize) -> Mat {
    m.iter()
        .enumerate()
        .filter(|(i, _)| *i != r)
        .map(|(_, row)| {
            row.iter()
                .enumerate()
                .filter(|(j, _)| *j != c)
                .map(|(_, &v)| v)
                .collect()
        })
        .collect()
}

/// 라플라스 전개 행렬식 (작은 n 용).
pub fn det(m: &Mat) -> i64 {
    if m.len() == 1 {
        return md(m[0][0]);
    }
    let mut s = 0;
    for j in 0..m.len() {
        let sign = if j % 2 == 0 { 1 } else { -1 };
        s += sign * m[0][j] * det(&minor(m, 0, j));
    }
    md(s)
}

/// 수반행렬로 구한 역행렬 mod 26.
pub fn inverse(m: &Mat) -> Option<Mat> {
    let n = m.len();
    let di = inv26(det(m))?;
    if n == 1 {
        return Some(vec![vec![di]]);
    }
    let mut r = vec![vec![0; n]; n];
    for (i, row) in r.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            let sign = if (i + j) % 2 == 0 { 1 } else { -1 };
            // 전치: (i,j) 자리에 (j,i) 여인수
            *v = md(sign * det(&minor(m, j, i)) * di);
        }
    }
    Some(r)
}

pub fn mul(a: &Mat, b: &Mat) -> Mat {
    let (n, k, p) = (a.len(), b.len(), b[0].len());
    let mut r = vec![vec![0; p]; n];
    for i in 0..n {
        for j in 0..p {
            r[i][j] = md((0..k).map(|t| a[i][t] * b[t][j]).sum());
        }
    }
    r
}

/// 키워드(길이 n²)를 행 우선 행렬로.
pub fn key_from_str(s: &str) -> Mat {
    let v: Vec<i64> = s.bytes().map(|b| (b - b'A') as i64).collect();
    let n = (v.len() as f64).sqrt() as usize;
    v.chunks(n).map(|r| r.to_vec()).collect()
}

fn apply(k: &Mat, text: &str) -> String {
    let n = k.len();
    let v: Vec<i64> = text.bytes().map(|b| (b - b'A') as i64).collect();
    let mut out = String::new();
    for blk in v.chunks(n) {
        for row in k {
            let s: i64 = row.iter().zip(blk).map(|(a, b)| a * b).sum();
            out.push((b'A' + md(s) as u8) as char);
        }
    }
    out
}

pub fn encrypt(k: &Mat, m: &str) -> String {
    apply(k, m)
}

pub fn decrypt(k: &Mat, c: &str) -> Option<String> {
    Some(apply(&inverse(k)?, c))
}

/// 기지 평문 공격: n 개 블록 P, C 로 K = C P^(-1).
/// 블록들은 열벡터로 모은다.
pub fn recover_key(m: &str, c: &str, n: usize) -> Option<Mat> {
    let cols = |s: &str| -> Mat {
        let v: Vec<i64> = s.bytes().map(|b| (b - b'A') as i64).collect();
        (0..n)
            .map(|i| (0..n).map(|j| v[j * n + i]).collect())
            .collect()
    };
    let p = cols(&m[..n * n]);
    let cm = cols(&c[..n * n]);
    Some(mul(&cm, &inverse(&p)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_vector() {
        // 위키백과 예: 키 GYBNQKURP, ACT → POH
        let k = key_from_str("GYBNQKURP");
        assert_eq!(encrypt(&k, "ACT"), "POH");
        assert_eq!(decrypt(&k, "POH").unwrap(), "ACT");
    }

    #[test]
    fn non_invertible_key_rejected() {
        // det = 2·... 짝수이면 역원이 없다
        let k = vec![vec![2, 4], vec![6, 8]];
        assert!(inverse(&k).is_none());
    }

    #[test]
    fn known_plaintext_attack() {
        let k = key_from_str("HILL");
        let m = "THENATTACKXX";
        let c = encrypt(&k, m);
        assert_eq!(recover_key(m, &c, 2).unwrap(), k);
    }
}
