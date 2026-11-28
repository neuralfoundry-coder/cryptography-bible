//! 스펀지 구성: 흡수(absorb)와 짜내기(squeeze).
use crate::keccak::keccak_p;

/// 바이트 지향 스펀지. rate는 바이트 단위.
#[derive(Clone)]
pub struct Sponge {
    st: [u64; 25],
    rate: usize,
    pos: usize,
    rounds: usize,
    ds: u8,
    squeezing: bool,
}

impl Sponge {
    /// rate 바이트, 도메인 구분 바이트 ds, 라운드 수.
    pub fn new(rate: usize, ds: u8, rounds: usize) -> Self {
        assert!(rate > 0 && rate < 200 && rate % 8 == 0);
        Sponge {
            st: [0; 25],
            rate,
            pos: 0,
            rounds,
            ds,
            squeezing: false,
        }
    }

    fn xor_byte(&mut self, i: usize, v: u8) {
        // 레인은 리틀 엔디언으로 바이트를 담는다.
        self.st[i / 8] ^= (v as u64) << (8 * (i % 8));
    }

    fn get_byte(&self, i: usize) -> u8 {
        (self.st[i / 8] >> (8 * (i % 8))) as u8
    }

    /// 메시지를 흡수한다. 짜내기 시작 후엔 금지.
    pub fn absorb(&mut self, data: &[u8]) {
        assert!(!self.squeezing, "absorb after squeeze");
        for &b in data {
            self.xor_byte(self.pos, b);
            self.pos += 1;
            if self.pos == self.rate {
                keccak_p(&mut self.st, self.rounds);
                self.pos = 0;
            }
        }
    }

    /// 도메인 바이트 + pad10*1 을 적용.
    fn finish(&mut self) {
        self.xor_byte(self.pos, self.ds);
        self.xor_byte(self.rate - 1, 0x80);
        keccak_p(&mut self.st, self.rounds);
        self.pos = 0;
        self.squeezing = true;
    }

    /// 원하는 만큼 출력을 짜낸다 (XOF).
    pub fn squeeze(&mut self, out: &mut [u8]) {
        if !self.squeezing {
            self.finish();
        }
        for o in out.iter_mut() {
            if self.pos == self.rate {
                keccak_p(&mut self.st, self.rounds);
                self.pos = 0;
            }
            *o = self.get_byte(self.pos);
            self.pos += 1;
        }
    }
}

/// SHA3-d: 용량 c = 2d, 도메인 비트 01 -> 0x06.
pub fn sha3<const N: usize>(msg: &[u8]) -> [u8; N] {
    let mut s = Sponge::new(200 - 2 * N, 0x06, 24);
    s.absorb(msg);
    let mut out = [0u8; N];
    s.squeeze(&mut out);
    out
}

/// SHAKE128: rate 168, 도메인 비트 1111 -> 0x1f.
pub fn shake128(msg: &[u8], out: &mut [u8]) {
    let mut s = Sponge::new(168, 0x1f, 24);
    s.absorb(msg);
    s.squeeze(out);
}

/// SHAKE256: rate 136.
pub fn shake256(msg: &[u8], out: &mut [u8]) {
    let mut s = Sponge::new(136, 0x1f, 24);
    s.absorb(msg);
    s.squeeze(out);
}

/// 원조 Keccak-256 (이더리움): 패딩 바이트 0x01.
pub fn keccak256(msg: &[u8]) -> [u8; 32] {
    let mut s = Sponge::new(136, 0x01, 24);
    s.absorb(msg);
    let mut out = [0u8; 32];
    s.squeeze(&mut out);
    out
}

/// TurboSHAKE128 (RFC 9861): 12라운드, D는 0x01..=0x7f.
pub fn turboshake128(msg: &[u8], d: u8, out: &mut [u8]) {
    assert!((0x01..=0x7f).contains(&d));
    let mut s = Sponge::new(168, d, 12);
    s.absorb(msg);
    s.squeeze(out);
}

/// SP 800-185 left_encode / right_encode.
pub fn left_encode(x: u64) -> Vec<u8> {
    let b = x.to_be_bytes();
    let skip = b.iter().take_while(|&&v| v == 0).count().min(7);
    let mut v = vec![(8 - skip) as u8];
    v.extend_from_slice(&b[skip..]);
    v
}

/// encode_string(S) = left_encode(len(S) 비트) || S
pub fn encode_string(s: &[u8]) -> Vec<u8> {
    let mut v = left_encode(8 * s.len() as u64);
    v.extend_from_slice(s);
    v
}

/// bytepad(X, w): left_encode(w) || X 를 w 배수로 0 채움.
pub fn bytepad(x: &[u8], w: usize) -> Vec<u8> {
    let mut v = left_encode(w as u64);
    v.extend_from_slice(x);
    while v.len() % w != 0 {
        v.push(0);
    }
    v
}

/// cSHAKE128(X, L, N, S). N, S 가 모두 비면 SHAKE128.
pub fn cshake128(x: &[u8], n: &[u8], s: &[u8], out: &mut [u8]) {
    if n.is_empty() && s.is_empty() {
        return shake128(x, out);
    }
    let mut pre = encode_string(n);
    pre.extend(encode_string(s));
    let mut sp = Sponge::new(168, 0x04, 24);
    sp.absorb(&bytepad(&pre, 168));
    sp.absorb(x);
    sp.squeeze(out);
}
