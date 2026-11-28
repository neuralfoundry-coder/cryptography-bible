//! 프로그래머블 부트스트래핑: 법 전환 → 블라인드 회전
//! → 표본 추출 → 키 전환.
use crate::glwe::{cmux, Gadget, GgswCt, GlweCt, GlweKey, Poly};
use crate::lwe::{LweCt, LweKey};
use crate::torus::{encode, Torus};
use rand::Rng;

/// 장난감 매개변수(안전하지 않음!).
#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub n: usize,        // LWE 차원
    pub big_n: usize,    // 다항식 크기 N (2의 거듭제곱)
    pub lwe_sigma: f64,  // LWE·키 전환 키 잡음
    pub glwe_sigma: f64, // 부트스트래핑 키 잡음
    pub pbs: Gadget,     // 외부곱 분해
    pub ks: Gadget,      // 키 전환 분해
}

pub const TOY: Params = Params {
    n: 64,
    big_n: 256,
    lwe_sigma: 1.0 / (1u64 << 20) as f64,
    glwe_sigma: 1.0 / (1u64 << 25) as f64,
    pbs: Gadget {
        base_log: 8,
        level: 3,
    },
    ks: Gadget {
        base_log: 4,
        level: 5,
    },
};

pub struct ClientKey {
    pub p: Params,
    pub lwe: LweKey,
    pub glwe: GlweKey,
}

/// 서버가 받는 공개 평가 키.
pub struct ServerKey {
    pub p: Params,
    pub bsk: Vec<GgswCt>,     // GGSW(s_i), i < n
    pub ksk: Vec<Vec<LweCt>>, // LWE_s(S_i * g_j)
}

impl ClientKey {
    pub fn new<R: Rng>(rng: &mut R, p: Params) -> Self {
        ClientKey {
            p,
            lwe: LweKey::generate(rng, p.n),
            glwe: GlweKey::generate(rng, p.big_n),
        }
    }

    pub fn server_key<R: Rng>(&self, rng: &mut R) -> ServerKey {
        let p = self.p;
        let bsk = self
            .lwe
            .0
            .iter()
            .map(|&s| {
                self.glwe.encrypt_ggsw(rng, s as i32, p.pbs, p.glwe_sigma)
            })
            .collect();
        let ksk = self
            .glwe
            .0
            .iter()
            .map(|&s| {
                (0..p.ks.level)
                    .map(|j| {
                        let mu = (s as u32).wrapping_mul(p.ks.factor(j));
                        self.lwe.encrypt(rng, mu, p.lwe_sigma)
                    })
                    .collect()
            })
            .collect();
        ServerKey { p, bsk, ksk }
    }

    /// 메시지 m < msg_space 를 암호화(패딩 비트 포함).
    pub fn encrypt<R: Rng>(&self, rng: &mut R, m: u64, sp: u64) -> LweCt {
        self.lwe.encrypt(rng, encode(m, sp), self.p.lwe_sigma)
    }

    pub fn decrypt(&self, c: &LweCt, sp: u64) -> u64 {
        crate::torus::decode(self.lwe.phase(c), sp) % sp
    }
}

/// 법 전환: 토러스 원소를 Z_{2N} 으로 반올림.
pub fn mod_switch(x: Torus, big_n: usize) -> usize {
    let log2n = (2 * big_n).trailing_zeros();
    let sh = 32 - log2n;
    let v = ((x as u64) + (1u64 << (sh - 1))) >> sh;
    (v as usize) % (2 * big_n)
}

/// 함수 f: Z_p → Z_p 의 테스트 다항식(LUT).
/// 계수 j 는 위상 j/(2N) 에 해당. 칸마다 N/p 개 계수를 쓰고
/// 반 칸 앞당겨 반올림을 대신한다. 맨 끝 반 칸은 -f(0):
/// 음의 잡음으로 0 아래로 내려간 위상이 음순환으로 읽힌다.
pub fn test_poly<F: Fn(u64) -> u64>(f: F, sp: u64, big_n: usize) -> Poly {
    let bx = big_n as u64 / sp;
    (0..big_n as u64)
        .map(|j| {
            let m = (j + bx / 2) / bx;
            if m < sp {
                encode(f(m) % sp, sp)
            } else {
                encode(f(0) % sp, sp).wrapping_neg()
            }
        })
        .collect()
}

/// 블라인드 회전: ACC = X^{-phase~} * v (위상은 모른 채).
pub fn blind_rotate(sk: &ServerKey, c: &LweCt, v: &Poly) -> GlweCt {
    let nn = sk.p.big_n;
    let b = mod_switch(c.b, nn);
    let mut acc = GlweCt::trivial(v.clone()).rotate(2 * nn - b);
    for (ai, bk) in c.a.iter().zip(&sk.bsk) {
        let a = mod_switch(*ai, nn);
        if a == 0 {
            continue;
        }
        // s_i = 1 이면 X^{a_i} 를 곱한다.
        let rot = acc.rotate(a);
        acc = cmux(bk, &acc, &rot);
    }
    acc
}

/// 표본 추출: GLWE 의 상수항을 차원 N 의 LWE 로 꺼낸다.
pub fn sample_extract(c: &GlweCt) -> LweCt {
    let n = c.a.len();
    let mut a = vec![0u32; n];
    a[0] = c.a[0];
    for j in 1..n {
        a[j] = c.a[n - j].wrapping_neg();
    }
    LweCt { a, b: c.b[0] }
}

/// 키 전환: 키 S(차원 N) 아래 LWE → 키 s(차원 n) 아래 LWE.
pub fn key_switch(sk: &ServerKey, c: &LweCt) -> LweCt {
    let mut out = LweCt::trivial(sk.p.n, c.b);
    for (ai, row) in c.a.iter().zip(&sk.ksk) {
        for (d, k) in sk.p.ks.decompose(*ai).into_iter().zip(row) {
            if d != 0 {
                out = out.sub(&k.scale(d as u32));
            }
        }
    }
    out
}

impl ServerKey {
    /// PBS: 잡음을 초기화하며 f 를 계산한다.
    pub fn pbs(&self, c: &LweCt, v: &Poly) -> LweCt {
        let acc = blind_rotate(self, c, v);
        key_switch(self, &sample_extract(&acc))
    }

    pub fn apply<F: Fn(u64) -> u64>(
        &self,
        c: &LweCt,
        sp: u64,
        f: F,
    ) -> LweCt {
        self.pbs(c, &test_poly(f, sp, self.p.big_n))
    }

    /// 이변수 LUT: x, y < r, 공간 r*r 에서 g(x, y).
    pub fn bivariate<F: Fn(u64, u64) -> u64>(
        &self,
        x: &LweCt,
        y: &LweCt,
        r: u64,
        g: F,
    ) -> LweCt {
        let packed = x.scale(r as u32).add(y); // r*x + y
        self.apply(&packed, r * r, |t| g(t / r, t % r))
    }
}
