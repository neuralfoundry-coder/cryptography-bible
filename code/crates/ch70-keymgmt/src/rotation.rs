//! 버전이 붙은 KEK 링과 키 순환(rewrap).
use crate::envelope::{
    open_record, random, seal_record, unwrap, wrap, EnvError, Envelope,
};
use crate::lifecycle::{KeyState, Op};
use hkdf::Hkdf;
use sha2::Sha256;
use std::collections::BTreeMap;
use zeroize::Zeroizing;

pub struct KekEntry {
    key: Zeroizing<[u8; 32]>,
    pub state: KeyState,
}

/// 간이 KMS: 키 재료는 밖으로 나가지 않고 연산만 제공한다.
pub struct KeyRing {
    name: String,
    keys: BTreeMap<u32, KekEntry>,
    primary: u32,
}

impl KeyRing {
    pub fn new(name: &str) -> Self {
        let mut r = KeyRing {
            name: name.into(),
            keys: BTreeMap::new(),
            primary: 0,
        };
        r.rotate();
        r
    }

    fn id(&self, v: u32) -> String {
        format!("{}/v{}", self.name, v)
    }

    fn parse(&self, id: &str) -> Option<u32> {
        let rest = id.strip_prefix(&self.name)?.strip_prefix("/v")?;
        rest.parse().ok()
    }

    /// 새 버전을 만들어 primary 로 삼고, 이전 primary 는
    /// Deactivated(복호화 전용)로 내린다.
    pub fn rotate(&mut self) -> u32 {
        if let Some(old) = self.keys.get_mut(&self.primary) {
            old.state = KeyState::Deactivated;
        }
        let v = self.primary + 1;
        let e = KekEntry {
            key: Zeroizing::new(random::<32>()),
            state: KeyState::Active,
        };
        self.keys.insert(v, e);
        self.primary = v;
        v
    }

    fn get(&self, id: &str, op: Op) -> Result<&KekEntry, EnvError> {
        let v = self.parse(id).ok_or(EnvError::UnknownKek)?;
        let e = self.keys.get(&v).ok_or(EnvError::UnknownKek)?;
        if e.state.allows(op) {
            Ok(e)
        } else {
            Err(EnvError::KekNotUsable)
        }
    }

    pub fn encrypt(&self, aad: &[u8], msg: &[u8]) -> Envelope {
        let id = self.id(self.primary);
        let e = &self.keys[&self.primary];
        seal_record(&e.key, &id, aad, msg)
    }

    pub fn decrypt(
        &self,
        env: &Envelope,
        aad: &[u8],
    ) -> Result<Vec<u8>, EnvError> {
        let e = self.get(&env.kek_id, Op::Process)?;
        open_record(&e.key, env, aad)
    }

    /// 데이터는 건드리지 않고 DEK 만 새 primary 로 다시 감싼다.
    pub fn rewrap(&self, env: &mut Envelope) -> Result<(), EnvError> {
        let old = self.get(&env.kek_id, Op::Process)?;
        let dek = unwrap(
            &old.key,
            &env.kek_id,
            &env.wrap_nonce,
            &env.wrapped_dek,
        )?;
        let id = self.id(self.primary);
        let (n, w) = wrap(&self.keys[&self.primary].key, &id, &dek);
        env.kek_id = id;
        env.wrap_nonce = n;
        env.wrapped_dek = w;
        Ok(())
    }

    /// 아무 봉투도 참조하지 않는 버전을 파기한다.
    pub fn destroy(&mut self, v: u32) {
        if let Some(e) = self.keys.get_mut(&v) {
            if e.state.can_move_to(KeyState::Destroyed) {
                e.state = KeyState::Destroyed;
                *e.key = [0u8; 32];
            }
        }
    }

    pub fn state(&self, v: u32) -> Option<KeyState> {
        self.keys.get(&v).map(|e| e.state)
    }
}

/// 루트 키 하나에서 테넌트별 KEK 를 유도한다 (HKDF).
pub fn derive_tenant_kek(
    root: &[u8; 32],
    tenant: &str,
) -> Zeroizing<[u8; 32]> {
    let hk = Hkdf::<Sha256>::new(Some(b"kek-derivation-v1"), root);
    let mut out = Zeroizing::new([0u8; 32]);
    hk.expand(tenant.as_bytes(), &mut *out).unwrap();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_then_rewrap_then_destroy() {
        let mut ring = KeyRing::new("orders");
        let mut env = ring.encrypt(b"id=1", b"card");
        assert_eq!(env.kek_id, "orders/v1");
        let ct_before = env.ciphertext.clone();

        ring.rotate();
        assert_eq!(ring.state(1), Some(KeyState::Deactivated));
        // 순환 직후에도 옛 데이터는 읽힌다.
        assert_eq!(ring.decrypt(&env, b"id=1").unwrap(), b"card");

        ring.rewrap(&mut env).unwrap();
        assert_eq!(env.kek_id, "orders/v2");
        assert_eq!(env.ciphertext, ct_before); // 본문 불변
        ring.destroy(1);
        assert_eq!(ring.decrypt(&env, b"id=1").unwrap(), b"card");
    }

    #[test]
    fn destroyed_key_is_unusable() {
        let mut ring = KeyRing::new("logs");
        let env = ring.encrypt(b"", b"old");
        ring.rotate();
        ring.destroy(1);
        assert_eq!(ring.decrypt(&env, b""), Err(EnvError::KekNotUsable));
    }

    #[test]
    fn hkdf_rfc5869_case1() {
        // RFC 5869 A.1 로 HKDF 사용법 자체를 검증.
        let ikm = [0x0bu8; 22];
        let salt = hex::decode("000102030405060708090a0b0c").unwrap();
        let info = hex::decode("f0f1f2f3f4f5f6f7f8f9").unwrap();
        let hk = Hkdf::<Sha256>::new(Some(&salt), &ikm);
        let mut okm = [0u8; 42];
        hk.expand(&info, &mut okm).unwrap();
        assert_eq!(
            hex::encode(okm),
            "3cb25f25faacd57a90434f64d0362f2a\
             2d2d0a90cf1a5a4c5db02d56ecc4c5bf\
             34007208d5b887185865"
        );
    }

    #[test]
    fn tenants_get_distinct_keks() {
        let root = [5u8; 32];
        let a = derive_tenant_kek(&root, "tenant-a");
        let b = derive_tenant_kek(&root, "tenant-b");
        assert_ne!(*a, *b);
    }
}
