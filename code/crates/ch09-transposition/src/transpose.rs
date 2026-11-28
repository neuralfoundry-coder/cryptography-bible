//! 스키테일, 레일 펜스, 열 전치.

/// 스키테일: 둘레 `turns` 칸 막대에 감아 쓴 글을 푼다.
/// (행 우선으로 쓰고 열 우선으로 읽는 것과 같다.)
pub fn scytale_encrypt(m: &str, turns: usize) -> String {
    let c: Vec<char> = m.chars().collect();
    let rows = c.len().div_ceil(turns);
    let mut out = String::new();
    for col in 0..turns {
        for row in 0..rows {
            if let Some(&ch) = c.get(row * turns + col) {
                out.push(ch);
            }
        }
    }
    out
}

/// 레일 펜스 패턴: i 번째 글자가 놓이는 레일 번호.
fn rail_of(i: usize, rails: usize) -> usize {
    let cycle = 2 * (rails - 1);
    let r = i % cycle;
    if r < rails {
        r
    } else {
        cycle - r
    }
}

pub fn rail_encrypt(m: &str, rails: usize) -> String {
    let c: Vec<char> = m.chars().collect();
    let mut out = String::new();
    for r in 0..rails {
        for (i, &ch) in c.iter().enumerate() {
            if rail_of(i, rails) == r {
                out.push(ch);
            }
        }
    }
    out
}

pub fn rail_decrypt(c: &str, rails: usize) -> String {
    let c: Vec<char> = c.chars().collect();
    let n = c.len();
    // 지그재그 순서를 먼저 만들고 그 자리에 채운다.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| (rail_of(i, rails), i));
    let mut out = vec![' '; n];
    for (k, &pos) in order.iter().enumerate() {
        out[pos] = c[k];
    }
    out.into_iter().collect()
}

/// 키워드 → 열 읽기 순서. 같은 글자는 왼쪽부터.
pub fn key_order(key: &str) -> Vec<usize> {
    let k: Vec<char> = key.chars().collect();
    let mut idx: Vec<usize> = (0..k.len()).collect();
    idx.sort_by_key(|&i| (k[i], i));
    idx
}

/// 열 전치(불완전 칸 허용). 행 우선으로 쓰고
/// 키 알파벳 순서로 열을 읽는다.
pub fn columnar_encrypt(m: &str, key: &str) -> String {
    let c: Vec<char> = m.chars().collect();
    let w = key.chars().count();
    let mut out = String::new();
    for col in key_order(key) {
        let mut i = col;
        while i < c.len() {
            out.push(c[i]);
            i += w;
        }
    }
    out
}

pub fn columnar_decrypt(ct: &str, key: &str) -> String {
    let c: Vec<char> = ct.chars().collect();
    let (n, w) = (c.len(), key.chars().count());
    let mut out = vec![' '; n];
    let mut k = 0;
    for col in key_order(key) {
        let mut i = col;
        while i < n {
            out[i] = c[k];
            k += 1;
            i += w;
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const M: &str = "WEAREDISCOVEREDFLEEATONCE";

    #[test]
    fn rail_fence_vector() {
        let c = rail_encrypt(M, 3);
        assert_eq!(c, "WECRLTEERDSOEEFEAOCAIVDEN");
        assert_eq!(rail_decrypt(&c, 3), M);
    }

    #[test]
    fn columnar_vector() {
        // 위키백과 예: 키 ZEBRAS, 패딩 QKJEU
        let m = format!("{M}QKJEU");
        let c = columnar_encrypt(&m, "ZEBRAS");
        assert_eq!(c, "EVLNEACDTKESEAQROFOJDEECUWIREE");
        assert_eq!(columnar_decrypt(&c, "ZEBRAS"), m);
    }

    #[test]
    fn double_columnar_roundtrip() {
        let c1 = columnar_encrypt(M, "ZEBRAS");
        let c2 = columnar_encrypt(&c1, "STRIPE");
        let d = columnar_decrypt(&c2, "STRIPE");
        assert_eq!(columnar_decrypt(&d, "ZEBRAS"), M);
    }

    #[test]
    fn scytale_is_columnar_with_identity_key() {
        assert_eq!(scytale_encrypt(M, 5), columnar_encrypt(M, "ABCDE"));
    }
}
