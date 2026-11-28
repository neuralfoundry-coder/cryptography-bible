//! HMAC-DRBG (NIST SP 800-90A Rev.1, 10.1.2) 학습용 구현.
use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::Zeroize;

type HmacSha256 = Hmac<Sha256>;
const OUTLEN: usize = 32;
/// 재시드 없이 허용하는 최대 generate 호출 수 (2^48).
pub const RESEED_INTERVAL: u64 = 1 << 48;
/// 한 번의 generate 요청 최대 바이트 (2^19 비트).
pub const MAX_REQUEST: usize = (1 << 19) / 8;

#[derive(Debug, PartialEq, Eq)]
pub enum DrbgError {
    /// 재시드 카운터 초과: 새 엔트로피가 필요하다.
    ReseedRequired,
    /// 요청 길이가 한도를 넘었다.
    RequestTooLarge,
}

pub struct HmacDrbg {
    key: [u8; OUTLEN],
    v: [u8; OUTLEN],
    reseed_counter: u64,
}

fn hmac(key: &[u8], parts: &[&[u8]]) -> [u8; OUTLEN] {
    let mut m = HmacSha256::new_from_slice(key).unwrap();
    for p in parts {
        m.update(p);
    }
    m.finalize().into_bytes().into()
}

impl HmacDrbg {
    /// Instantiate: seed = entropy || nonce || pers.
    pub fn new(entropy: &[u8], nonce: &[u8], pers: &[u8]) -> Self {
        let mut d = HmacDrbg {
            key: [0x00; OUTLEN],
            v: [0x01; OUTLEN],
            reseed_counter: 1,
        };
        d.update(&[entropy, nonce, pers]);
        d
    }

    /// HMAC_DRBG_Update (10.1.2.2).
    fn update(&mut self, data: &[&[u8]]) {
        let empty = data.iter().all(|d| d.is_empty());
        let mut parts: Vec<&[u8]> = vec![&self.v, &[0x00]];
        parts.extend_from_slice(data);
        self.key = hmac(&self.key, &parts);
        self.v = hmac(&self.key, &[&self.v]);
        if empty {
            return;
        }
        let mut parts: Vec<&[u8]> = vec![&self.v, &[0x01]];
        parts.extend_from_slice(data);
        self.key = hmac(&self.key, &parts);
        self.v = hmac(&self.key, &[&self.v]);
    }

    /// Reseed: 새 엔트로피를 섞고 카운터를 1로 되돌린다.
    pub fn reseed(&mut self, entropy: &[u8], add: &[u8]) {
        self.update(&[entropy, add]);
        self.reseed_counter = 1;
    }

    /// Generate (10.1.2.5). `add`는 추가 입력.
    pub fn generate(
        &mut self,
        out: &mut [u8],
        add: &[u8],
    ) -> Result<(), DrbgError> {
        if self.reseed_counter > RESEED_INTERVAL {
            return Err(DrbgError::ReseedRequired);
        }
        if out.len() > MAX_REQUEST {
            return Err(DrbgError::RequestTooLarge);
        }
        if !add.is_empty() {
            self.update(&[add]);
        }
        for chunk in out.chunks_mut(OUTLEN) {
            self.v = hmac(&self.key, &[&self.v]);
            chunk.copy_from_slice(&self.v[..chunk.len()]);
        }
        self.update(&[add]);
        self.reseed_counter += 1;
        Ok(())
    }
}

impl Drop for HmacDrbg {
    fn drop(&mut self) {
        self.key.zeroize();
        self.v.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex::decode as h;

    /// CAVP 방식: generate 두 번, 두 번째 출력을 비교.
    fn cavp(
        ent: &str,
        nonce: &str,
        reseed: Option<&str>,
        add1: &str,
        add2: &str,
        expect: &str,
    ) {
        let mut d =
            HmacDrbg::new(&h(ent).unwrap(), &h(nonce).unwrap(), &[]);
        if let Some(r) = reseed {
            d.reseed(&h(r).unwrap(), &[]);
        }
        let mut out = [0u8; 128];
        d.generate(&mut out, &h(add1).unwrap()).unwrap();
        d.generate(&mut out, &h(add2).unwrap()).unwrap();
        assert_eq!(hex::encode(out), expect);
    }

    #[test]
    fn cavp_no_reseed_count0() {
        cavp(
            "ca851911349384bffe89de1cbdc46e68\
             31e44d34a4fb935ee285dd14b71a7488",
            "659ba96c601dc69fc902940805ec0ca8",
            None,
            "",
            "",
            "e528e9abf2dece54d47c7e75e5fe3021\
             49f817ea9fb4bee6f4199697d04d5b89\
             d54fbb978a15b5c443c9ec21036d2460\
             b6f73ebad0dc2aba6e624abf07745bc1\
             07694bb7547bb0995f70de25d6b29e2d\
             3011bb19d27676c07162c8b5ccde0668\
             961df86803482cb37ed6d5c0bb8d50cf\
             1f50d476aa0458bdaba806f48be9dcb8",
        );
    }

    #[test]
    fn cavp_additional_input_count0() {
        cavp(
            "d3cc4d1acf3dde0c4bd2290d26233704\
             2dc632948223d3a2eaab87da44295fbd",
            "0109b0e729f457328aa18569a9224921",
            None,
            "3c311848183c9a212a26f27f8c6647e4\
             0375e466a0857cc39c4e47575d53f1f6",
            "fcb9abd19ccfbccef88c9c39bfb3dd7b\
             1c12266c9808992e305bc3cff566e4e4",
            "9c7b758b212cd0fcecd5daa489821712\
             e3cdea4467b560ef5ddc24ab47749a1f\
             1ffdbbb118f4e62fcfca3371b8fbfc5b\
             0646b83e06bfbbab5fac30ea09ea2bc7\
             6f1ea568c9be0444b2cc90517b20ca82\
             5f2d0eccd88e7175538b85d90ab39018\
             3ca6395535d34473af6b5a5b88f5a59e\
             e7561573337ea819da0dcc3573a22974",
        );
    }

    #[test]
    fn cavp_reseed_count0() {
        cavp(
            "06032cd5eed33f39265f49ecb142c511\
             da9aff2af71203bffaf34a9ca5bd9c0d",
            "0e66f71edc43e42a45ad3c6fc6cdc4df",
            Some(
                "01920a4e669ed3a85ae8a33b35a74ad7\
                 fb2a6bb4cf395ce00334a9c9a5a5d552",
            ),
            "",
            "",
            "76fc79fe9b50beccc991a11b5635783a\
             83536add03c157fb30645e611c2898bb\
             2b1bc215000209208cd506cb28da2a51\
             bdb03826aaf2bd2335d576d519160842\
             e7158ad0949d1a9ec3e66ea1b1a064b0\
             05de914eac2e9d4f2d72a8616a802254\
             22918250ff66a41bd2f864a6a38cc5b6\
             499dc43f7f2bd09e1e0f8f5885935124",
        );
    }

    #[test]
    fn rejects_huge_request() {
        let mut d = HmacDrbg::new(&[1; 32], &[2; 16], b"");
        let mut big = vec![0u8; MAX_REQUEST + 1];
        assert_eq!(
            d.generate(&mut big, &[]),
            Err(DrbgError::RequestTooLarge)
        );
    }
}
