//! 간이 암호 인벤토리: 소스 텍스트에서 양자 취약
//! 알고리즘의 흔적을 찾는다. 실제 도구(CBOM 생성기)의
//! 아주 작은 모형이다.

#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub algo: &'static str,
    pub quantum_vulnerable: bool,
}

const RULES: &[(&str, &str, bool)] = &[
    ("rsa", "RSA", true),
    ("ecdsa", "ECDSA", true),
    ("p256", "ECC P-256", true),
    ("x25519", "X25519", true),
    ("ed25519", "Ed25519", true),
    ("ml_kem", "ML-KEM", false),
    ("mlkem", "ML-KEM", false),
    ("ml_dsa", "ML-DSA", false),
    ("aes", "AES", false),
    ("sha1", "SHA-1 (고전적으로도 취약)", true),
];

pub fn scan(src: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for (i, line) in src.lines().enumerate() {
        let l = line.to_ascii_lowercase();
        for (pat, algo, qv) in RULES {
            if l.contains(pat) {
                out.push(Finding {
                    line: i + 1,
                    algo,
                    quantum_vulnerable: *qv,
                });
            }
        }
    }
    out
}
