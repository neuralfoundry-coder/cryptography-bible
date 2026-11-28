//! RFC 9420 부록 C 의 배열 표현 트리 산술.
//! 잎 i 는 노드 2i, 중간 노드는 홀수 번호다.

/// x 의 레벨: 아래쪽 연속 1 비트 수 (잎 = 0).
pub fn level(x: usize) -> u32 {
    (!x).trailing_zeros()
}

/// 잎 n 개(2의 거듭제곱)인 트리의 노드 수 2n − 1.
pub fn node_width(n: usize) -> usize {
    2 * n - 1
}

/// 뿌리 노드 번호.
pub fn root(n: usize) -> usize {
    (1 << (node_width(n).ilog2())) - 1
}

pub fn left(x: usize) -> usize {
    let k = level(x);
    assert!(k > 0, "잎에는 자식이 없다");
    x ^ (1 << (k - 1))
}

pub fn right(x: usize) -> usize {
    let k = level(x);
    assert!(k > 0, "잎에는 자식이 없다");
    x ^ (3 << (k - 1))
}

/// 부모: 레벨 k 노드에서 비트 k 를 보고 좌우를 정한다.
pub fn parent(x: usize) -> usize {
    let k = level(x);
    let b = (x >> (k + 1)) & 1;
    (x | (1 << k)) ^ (b << (k + 1))
}

pub fn sibling(x: usize) -> usize {
    let p = parent(x);
    if x < p {
        right(p)
    } else {
        left(p)
    }
}

/// 직계 경로: x 의 부모부터 뿌리까지.
pub fn direct_path(x: usize, n: usize) -> Vec<usize> {
    let r = root(n);
    let mut v = Vec::new();
    let mut cur = x;
    while cur != r {
        cur = parent(cur);
        v.push(cur);
    }
    v
}

/// 공동 경로(copath): 직계 경로 각 노드의 다른 쪽 자식.
pub fn copath(x: usize, n: usize) -> Vec<usize> {
    let mut path = vec![x];
    path.extend(direct_path(x, n));
    path.pop(); // 뿌리 제외
    path.into_iter().map(sibling).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_leaves() {
        assert_eq!(root(8), 7);
        assert_eq!(left(7), 3);
        assert_eq!(right(7), 11);
        assert_eq!(parent(0), 1);
        assert_eq!(parent(5), 3);
        assert_eq!(parent(11), 7);
        assert_eq!(direct_path(4, 8), vec![5, 3, 7]);
        assert_eq!(copath(4, 8), vec![6, 1, 11]);
    }
}
