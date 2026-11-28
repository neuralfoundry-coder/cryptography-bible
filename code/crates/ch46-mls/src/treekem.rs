//! TreeKEM: 경로 갱신(UpdatePath)으로 그룹 비밀을 바꾼다.
//! 단순화: 서명·전사본 해시·미병합 잎(unmerged leaves)·
//! 키 스케줄 대부분을 생략했다. HPKE 대신 X25519+HKDF+AEAD.
use crate::tree::*;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use hkdf::Hkdf;
use rand_core::{OsRng, RngCore};
use sha2::Sha256;
use std::collections::HashMap;
use x25519_dalek::{PublicKey, StaticSecret};

pub type Secret = [u8; 32];

/// DeriveSecret(s, label) 의 축약판 (HKDF-Expand).
pub fn derive(s: &Secret, label: &str) -> Secret {
    let hk = Hkdf::<Sha256>::from_prk(s).expect("32바이트 PRK");
    let mut out = [0u8; 32];
    hk.expand(label.as_bytes(), &mut out).unwrap();
    out
}

/// 경로 비밀 → 노드 키 쌍 (결정적으로 유도).
pub fn node_keypair(ps: &Secret) -> (StaticSecret, PublicKey) {
    let sk = StaticSecret::from(derive(ps, "node"));
    let pk = PublicKey::from(&sk);
    (sk, pk)
}

/// 단일 수신자 공개키 암호(HPKE 흉내).
pub struct Sealed {
    pub eph: PublicKey,
    pub ct: Vec<u8>,
}

pub fn seal(to: &PublicKey, msg: &Secret) -> Sealed {
    let e = StaticSecret::random_from_rng(OsRng);
    let eph = PublicKey::from(&e);
    let dh = e.diffie_hellman(to);
    let key = derive(dh.as_bytes(), "seal");
    let aead = ChaCha20Poly1305::new(Key::from_slice(&key));
    let ct = aead.encrypt(&Nonce::default(), &msg[..]).unwrap();
    Sealed { eph, ct }
}

pub fn open(sk: &StaticSecret, s: &Sealed) -> Option<Secret> {
    let dh = sk.diffie_hellman(&s.eph);
    let key = derive(dh.as_bytes(), "seal");
    let aead = ChaCha20Poly1305::new(Key::from_slice(&key));
    let pt = aead.decrypt(&Nonce::default(), &s.ct[..]).ok()?;
    pt.try_into().ok()
}

/// 커밋 메시지: 경로의 새 공개키와, 공동 경로 해상도마다 암호문.
pub struct UpdatePath {
    pub sender: usize,
    /// (노드 번호, 새 공개키) — 잎부터 뿌리까지
    pub keys: Vec<(usize, PublicKey)>,
    /// 직계 경로 노드마다 (받는 노드, 암호문) 목록
    pub cts: Vec<Vec<(usize, Sealed)>>,
}

/// 모든 멤버가 공유하는 공개 트리.
pub struct Group {
    pub n: usize,
    pub nodes: Vec<Option<PublicKey>>,
    pub epoch: u64,
}

/// 한 멤버의 비밀 상태: 자기 직계 경로의 개인키들.
pub struct Member {
    pub leaf: usize,
    pub keys: HashMap<usize, StaticSecret>,
    pub commit_secret: Option<Secret>,
}

impl Group {
    pub fn new(n: usize) -> Group {
        Group {
            n,
            nodes: vec![None; node_width(n)],
            epoch: 0,
        }
    }

    /// 해상도: 비어 있지 않은 노드를 덮는 최소 집합.
    pub fn resolution(&self, x: usize) -> Vec<usize> {
        if self.nodes[x].is_some() {
            vec![x]
        } else if level(x) == 0 {
            vec![]
        } else {
            let mut v = self.resolution(left(x));
            v.extend(self.resolution(right(x)));
            v
        }
    }

    /// 잎 i 에 새 멤버 추가 (그 잎의 직계 경로는 비운다).
    pub fn add(&mut self, i: usize) -> Member {
        let sk = StaticSecret::random_from_rng(OsRng);
        self.nodes[2 * i] = Some(PublicKey::from(&sk));
        for p in direct_path(2 * i, self.n) {
            self.nodes[p] = None;
        }
        let mut keys = HashMap::new();
        keys.insert(2 * i, sk);
        Member {
            leaf: 2 * i,
            keys,
            commit_secret: None,
        }
    }

    /// 잎 i 제거: 잎과 직계 경로를 모두 공백으로.
    pub fn remove(&mut self, i: usize) {
        self.nodes[2 * i] = None;
        for p in direct_path(2 * i, self.n) {
            self.nodes[p] = None;
        }
    }

    /// 보내는 쪽: 새 잎 비밀에서 경로 비밀 사슬을 만든다.
    pub fn commit(&mut self, m: &mut Member) -> UpdatePath {
        let mut leaf_secret = [0u8; 32];
        OsRng.fill_bytes(&mut leaf_secret);
        let mut path = vec![m.leaf];
        path.extend(direct_path(m.leaf, self.n));
        let cop = copath(m.leaf, self.n);

        let mut ps = leaf_secret;
        let mut keys = Vec::new();
        let mut secrets = Vec::new();
        for &x in &path {
            let (sk, pk) = node_keypair(&ps);
            m.keys.insert(x, sk);
            keys.push((x, pk));
            secrets.push(ps);
            ps = derive(&ps, "path");
        }
        // ps 는 이제 뿌리 위의 '한 칸 더' 비밀 = commit_secret
        m.commit_secret = Some(ps);

        // 직계 경로 j 번째 노드의 경로 비밀을 공동 경로
        // j 번째 노드의 해상도에 속한 공개키로 암호화한다.
        // (공개 트리를 갱신하기 전의 키를 쓴다)
        let mut cts = Vec::new();
        for (j, &c) in cop.iter().enumerate() {
            let mut row = Vec::new();
            for r in self.resolution(c) {
                let pk = self.nodes[r].unwrap();
                row.push((r, seal(&pk, &secrets[j + 1])));
            }
            cts.push(row);
        }
        for (x, pk) in &keys {
            self.nodes[*x] = Some(*pk);
        }
        self.epoch += 1;
        UpdatePath {
            sender: m.leaf,
            keys,
            cts,
        }
    }

    /// 받는 쪽: 자신이 풀 수 있는 암호문 하나만 연다.
    /// 반환값: 연 암호문 수(항상 0 또는 1).
    pub fn process(&self, m: &mut Member, up: &UpdatePath) -> usize {
        let path: Vec<usize> = up.keys.iter().map(|(x, _)| *x).collect();
        // 보낸 이의 경로와 내 경로가 처음 만나는 노드 찾기
        let mine = direct_path(m.leaf, self.n);
        let Some(pos) = path.iter().position(|x| mine.contains(x)) else {
            return 0;
        };
        let mut ps = None;
        for (r, s) in &up.cts[pos - 1] {
            if let Some(sk) = m.keys.get(r) {
                ps = open(sk, s);
                if ps.is_some() {
                    break;
                }
            }
        }
        let Some(mut ps) = ps else {
            m.commit_secret = None;
            return 0;
        };
        // 만난 노드부터 뿌리까지 같은 사슬을 따라간다
        for &x in &path[pos..] {
            let (sk, pk) = node_keypair(&ps);
            assert_eq!(pk, up.keys.iter().find(|k| k.0 == x).unwrap().1);
            m.keys.insert(x, sk);
            ps = derive(&ps, "path");
        }
        // 보낸 이 경로 밖으로 밀려난 옛 키는 버린다
        m.keys.retain(|x, _| {
            *x == m.leaf || path.contains(x) || mine.contains(x)
        });
        m.commit_secret = Some(ps);
        1
    }

    /// 이 커밋이 담은 암호문 총수.
    pub fn ct_count(up: &UpdatePath) -> usize {
        up.cts.iter().map(|r| r.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_group(n: usize) -> (Group, Vec<Member>) {
        let mut g = Group::new(n);
        let mut ms: Vec<Member> = (0..n).map(|i| g.add(i)).collect();
        // 모든 잎이 차례로 커밋하면 트리가 가득 찬다
        for i in 0..n {
            let (a, rest) = ms.split_at_mut(i);
            let (me, b) = rest.split_first_mut().unwrap();
            let up = g.commit(me);
            for o in a.iter_mut().chain(b.iter_mut()) {
                g.process(o, &up);
            }
        }
        (g, ms)
    }

    fn agree(ms: &[Member]) -> bool {
        let s = ms[0].commit_secret;
        s.is_some() && ms.iter().all(|m| m.commit_secret == s)
    }

    #[test]
    fn everyone_agrees() {
        let (_, ms) = full_group(8);
        assert!(agree(&ms));
    }

    #[test]
    fn full_tree_commit_is_logarithmic() {
        let (mut g, mut ms) = full_group(8);
        let up = g.commit(&mut ms[2]);
        assert_eq!(Group::ct_count(&up), 3); // log2(8)
        for (i, m) in ms.iter_mut().enumerate() {
            if i != 2 {
                assert_eq!(g.process(m, &up), 1);
            }
        }
        assert!(agree(&ms));
    }

    #[test]
    fn removed_member_is_locked_out() {
        let (mut g, mut ms) = full_group(8);
        g.remove(5);
        let up = g.commit(&mut ms[0]);
        // 공백 때문에 해상도가 커져 암호문이 늘어난다
        assert!(Group::ct_count(&up) > 3);
        for (i, m) in ms.iter_mut().enumerate() {
            if i != 0 {
                g.process(m, &up);
            }
        }
        assert!(ms[5].commit_secret.is_none());
        let live: Vec<Member> = ms
            .into_iter()
            .enumerate()
            .filter(|(i, _)| *i != 5)
            .map(|(_, m)| m)
            .collect();
        assert!(agree(&live));
    }

    #[test]
    fn post_compromise_security() {
        let (mut g, mut ms) = full_group(4);
        // 공격자가 잎 1 의 상태를 통째로 복사했다고 하자
        let stolen: Vec<(usize, Secret)> =
            ms[1].keys.iter().map(|(x, k)| (*x, k.to_bytes())).collect();
        // 잎 1 이 스스로 갱신하고 모두가 처리한다
        let up = g.commit(&mut ms[1]);
        for (i, m) in ms.iter_mut().enumerate() {
            if i != 1 {
                g.process(m, &up);
            }
        }
        // 훔친 키로는 새 암호문을 하나도 열 수 없다
        for row in &up.cts {
            for (_, s) in row {
                for (_, k) in &stolen {
                    let sk = StaticSecret::from(*k);
                    assert!(open(&sk, s).is_none());
                }
            }
        }
        assert!(agree(&ms));
    }
}
