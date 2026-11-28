//! BLAKE3 해시 모드(키 없음)의 학습용 구현.
//! 1 KiB 청크 -> 이진 머클 트리. 압축 함수 7라운드.

pub const IV: [u32; 8] = [
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C,
    0x1F83D9AB, 0x5BE0CD19,
];
const MSG_PERM: [usize; 16] =
    [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];

pub const CHUNK_START: u32 = 1;
pub const CHUNK_END: u32 = 2;
pub const PARENT: u32 = 4;
pub const ROOT: u32 = 8;
pub const CHUNK_LEN: usize = 1024;

/// G: BLAKE2s 와 같은 회전량 16, 12, 8, 7.
fn g(
    s: &mut [u32; 16],
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    x: u32,
    y: u32,
) {
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(x);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(12);
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(y);
    s[d] = (s[d] ^ s[a]).rotate_right(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(7);
}

fn round(s: &mut [u32; 16], m: &[u32; 16]) {
    g(s, 0, 4, 8, 12, m[0], m[1]);
    g(s, 1, 5, 9, 13, m[2], m[3]);
    g(s, 2, 6, 10, 14, m[4], m[5]);
    g(s, 3, 7, 11, 15, m[6], m[7]);
    g(s, 0, 5, 10, 15, m[8], m[9]);
    g(s, 1, 6, 11, 12, m[10], m[11]);
    g(s, 2, 7, 8, 13, m[12], m[13]);
    g(s, 3, 4, 9, 14, m[14], m[15]);
}

/// 압축 함수: 16워드 전체 출력(XOF 루트용).
pub fn compress(
    cv: &[u32; 8],
    m: &[u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
) -> [u32; 16] {
    let mut s = [0u32; 16];
    s[..8].copy_from_slice(cv);
    s[8..12].copy_from_slice(&IV[..4]);
    s[12] = counter as u32;
    s[13] = (counter >> 32) as u32;
    s[14] = block_len;
    s[15] = flags;
    let mut m = *m;
    for r in 0..7 {
        round(&mut s, &m);
        if r < 6 {
            // 라운드마다 메시지 워드를 고정 순열로 섞는다.
            let old = m;
            for i in 0..16 {
                m[i] = old[MSG_PERM[i]];
            }
        }
    }
    for i in 0..8 {
        s[i] ^= s[i + 8];
        s[i + 8] ^= cv[i];
    }
    s
}

fn words(block: &[u8]) -> [u32; 16] {
    let mut b = [0u8; 64];
    b[..block.len()].copy_from_slice(block);
    let mut m = [0u32; 16];
    for i in 0..16 {
        m[i] = u32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap());
    }
    m
}

fn first8(x: [u32; 16]) -> [u32; 8] {
    x[..8].try_into().unwrap()
}

/// 루트 노드를 만들기 직전의 입력(지연 평가).
struct Output {
    cv: [u32; 8],
    m: [u32; 16],
    counter: u64,
    len: u32,
    flags: u32,
}

impl Output {
    fn chaining_value(&self) -> [u32; 8] {
        first8(compress(
            &self.cv,
            &self.m,
            self.counter,
            self.len,
            self.flags,
        ))
    }
    fn root_bytes(&self, out: &mut [u8]) {
        // 루트는 카운터를 바꿔 가며 64바이트씩 출력한다.
        for (i, chunk) in out.chunks_mut(64).enumerate() {
            let w = compress(
                &self.cv,
                &self.m,
                i as u64,
                self.len,
                self.flags | ROOT,
            );
            let mut bytes = [0u8; 64];
            for j in 0..16 {
                bytes[4 * j..4 * j + 4]
                    .copy_from_slice(&w[j].to_le_bytes());
            }
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
    }
}

/// 청크 하나(최대 1024바이트)를 블록 16개로 압축.
fn chunk_output(chunk: &[u8], index: u64) -> Output {
    let mut cv = IV;
    let blocks: Vec<&[u8]> = if chunk.is_empty() {
        vec![&[][..]]
    } else {
        chunk.chunks(64).collect()
    };
    let n = blocks.len();
    for (i, b) in blocks.iter().enumerate() {
        let mut f = 0;
        if i == 0 {
            f |= CHUNK_START;
        }
        if i == n - 1 {
            f |= CHUNK_END;
            return Output {
                cv,
                m: words(b),
                counter: index,
                len: b.len() as u32,
                flags: f,
            };
        }
        cv = first8(compress(&cv, &words(b), index, 64, f));
    }
    unreachable!()
}

fn parent_output(l: [u32; 8], r: [u32; 8]) -> Output {
    let mut m = [0u32; 16];
    m[..8].copy_from_slice(&l);
    m[8..].copy_from_slice(&r);
    Output {
        cv: IV,
        m,
        counter: 0,
        len: 64,
        flags: PARENT,
    }
}

/// 청크 범위 [lo, lo+n)의 서브트리. 왼쪽은 2의 거듭제곱 크기.
fn subtree(input: &[u8], lo: u64, n: u64) -> Output {
    if n == 1 {
        let s = (lo as usize) * CHUNK_LEN;
        let e = (s + CHUNK_LEN).min(input.len());
        return chunk_output(&input[s..e], lo);
    }
    let left = 1u64 << (63 - (n - 1).leading_zeros());
    let l = subtree(input, lo, left).chaining_value();
    let r = subtree(input, lo + left, n - left).chaining_value();
    parent_output(l, r)
}

/// BLAKE3 해시. out 길이는 자유(XOF).
pub fn blake3_xof(input: &[u8], out: &mut [u8]) {
    let n = (input.len().max(1) as u64).div_ceil(CHUNK_LEN as u64);
    subtree(input, 0, n).root_bytes(out);
}

pub fn blake3(input: &[u8]) -> [u8; 32] {
    let mut o = [0u8; 32];
    blake3_xof(input, &mut o);
    o
}
