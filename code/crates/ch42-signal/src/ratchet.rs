//! 더블 래칫 (Signal 명세의 RatchetEncrypt/Decrypt 축약판).
use crate::kdf::{kdf_ck, kdf_rk};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::ChaCha20Poly1305;
use rand_core::OsRng;
use std::collections::HashMap;
use x25519_dalek::{PublicKey, StaticSecret};

/// 한 세션에서 건너뛸 수 있는 메시지 수 상한.
pub const MAX_SKIP: u32 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub dh: [u8; 32],
    pub pn: u32,
    pub n: u32,
}

impl Header {
    fn encode(&self) -> Vec<u8> {
        let mut v = self.dh.to_vec();
        v.extend_from_slice(&self.pn.to_be_bytes());
        v.extend_from_slice(&self.n.to_be_bytes());
        v
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    TooManySkipped,
    Decrypt,
}

pub struct Session {
    dhs: StaticSecret,
    dhr: Option<PublicKey>,
    rk: [u8; 32],
    cks: Option<[u8; 32]>,
    ckr: Option<[u8; 32]>,
    ns: u32,
    nr: u32,
    pn: u32,
    skipped: HashMap<([u8; 32], u32), [u8; 32]>,
}

fn seal(mk: &[u8; 32], ad: &[u8], pt: &[u8]) -> Vec<u8> {
    // 메시지 키는 한 번만 쓰이므로 고정 논스가 안전하다.
    let c = ChaCha20Poly1305::new(mk.into());
    let p = Payload { msg: pt, aad: ad };
    c.encrypt(&[0u8; 12].into(), p).unwrap()
}

fn open(mk: &[u8; 32], ad: &[u8], ct: &[u8]) -> Result<Vec<u8>, Error> {
    let c = ChaCha20Poly1305::new(mk.into());
    let p = Payload { msg: ct, aad: ad };
    c.decrypt(&[0u8; 12].into(), p).map_err(|_| Error::Decrypt)
}

impl Session {
    /// 앨리스: X3DH 의 SK 와 밥의 래칫 공개키(SPK)로 시작.
    pub fn init_alice(sk: [u8; 32], bob_pub: PublicKey) -> Self {
        let dhs = StaticSecret::random_from_rng(OsRng);
        let dh = dhs.diffie_hellman(&bob_pub).to_bytes();
        let (rk, cks) = kdf_rk(&sk, &dh);
        Session {
            dhs,
            dhr: Some(bob_pub),
            rk,
            cks: Some(cks),
            ckr: None,
            ns: 0,
            nr: 0,
            pn: 0,
            skipped: HashMap::new(),
        }
    }

    /// 밥: SK 와 자신의 래칫 키 쌍(SPK)으로 시작.
    pub fn init_bob(sk: [u8; 32], spk: StaticSecret) -> Self {
        Session {
            dhs: spk,
            dhr: None,
            rk: sk,
            cks: None,
            ckr: None,
            ns: 0,
            nr: 0,
            pn: 0,
            skipped: HashMap::new(),
        }
    }

    pub fn encrypt(&mut self, pt: &[u8], ad: &[u8]) -> (Header, Vec<u8>) {
        let ck = self.cks.expect("송신 체인 없음");
        let (ck2, mk) = kdf_ck(&ck);
        self.cks = Some(ck2);
        let h = Header {
            dh: PublicKey::from(&self.dhs).to_bytes(),
            pn: self.pn,
            n: self.ns,
        };
        self.ns += 1;
        let mut full_ad = ad.to_vec();
        full_ad.extend(h.encode());
        (h, seal(&mk, &full_ad, pt))
    }

    pub fn decrypt(
        &mut self,
        h: &Header,
        ct: &[u8],
        ad: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let mut full_ad = ad.to_vec();
        full_ad.extend(h.encode());
        // 1. 건너뛴 메시지 키 저장소부터 확인
        if let Some(mk) = self.skipped.remove(&(h.dh, h.n)) {
            return open(&mk, &full_ad, ct);
        }
        // 상태를 복사해 두고, 실패하면 되돌린다.
        let backup = self.snapshot();
        let r = self.decrypt_inner(h, ct, &full_ad);
        if r.is_err() {
            self.restore(backup);
        }
        r
    }

    fn decrypt_inner(
        &mut self,
        h: &Header,
        ct: &[u8],
        ad: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let new_dh = self.dhr.map(|k| k.to_bytes()) != Some(h.dh);
        if new_dh {
            self.skip_until(h.pn)?;
            self.dh_ratchet(h);
        }
        self.skip_until(h.n)?;
        let (ck2, mk) = kdf_ck(&self.ckr.unwrap());
        self.ckr = Some(ck2);
        self.nr += 1;
        open(&mk, ad, ct)
    }

    fn skip_until(&mut self, until: u32) -> Result<(), Error> {
        if self.nr + MAX_SKIP < until {
            return Err(Error::TooManySkipped);
        }
        if let (Some(mut ck), Some(dhr)) = (self.ckr, self.dhr) {
            while self.nr < until {
                let (ck2, mk) = kdf_ck(&ck);
                self.skipped.insert((dhr.to_bytes(), self.nr), mk);
                ck = ck2;
                self.nr += 1;
            }
            self.ckr = Some(ck);
        }
        Ok(())
    }

    fn dh_ratchet(&mut self, h: &Header) {
        self.pn = self.ns;
        self.ns = 0;
        self.nr = 0;
        let dhr = PublicKey::from(h.dh);
        self.dhr = Some(dhr);
        let d1 = self.dhs.diffie_hellman(&dhr).to_bytes();
        let (rk, ckr) = kdf_rk(&self.rk, &d1);
        self.dhs = StaticSecret::random_from_rng(OsRng);
        let d2 = self.dhs.diffie_hellman(&dhr).to_bytes();
        let (rk2, cks) = kdf_rk(&rk, &d2);
        self.rk = rk2;
        self.ckr = Some(ckr);
        self.cks = Some(cks);
    }

    /// 저장된 건너뛴 키 개수 (테스트·관찰용).
    pub fn skipped_len(&self) -> usize {
        self.skipped.len()
    }

    fn snapshot(&self) -> Snap {
        Snap {
            dhs: self.dhs.to_bytes(),
            dhr: self.dhr,
            rk: self.rk,
            cks: self.cks,
            ckr: self.ckr,
            ns: self.ns,
            nr: self.nr,
            pn: self.pn,
            skipped: self.skipped.clone(),
        }
    }

    fn restore(&mut self, s: Snap) {
        self.dhs = StaticSecret::from(s.dhs);
        self.dhr = s.dhr;
        self.rk = s.rk;
        self.cks = s.cks;
        self.ckr = s.ckr;
        self.ns = s.ns;
        self.nr = s.nr;
        self.pn = s.pn;
        self.skipped = s.skipped;
    }
}

struct Snap {
    dhs: [u8; 32],
    dhr: Option<PublicKey>,
    rk: [u8; 32],
    cks: Option<[u8; 32]>,
    ckr: Option<[u8; 32]>,
    ns: u32,
    nr: u32,
    pn: u32,
    skipped: HashMap<([u8; 32], u32), [u8; 32]>,
}
