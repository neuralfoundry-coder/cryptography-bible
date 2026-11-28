//! 암호 민첩성: 알고리즘을 식별자로 다루고
//! 정책으로 고른다. 코드는 알고리즘 이름을 모른다.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KemId {
    X25519,
    P256,
    MlKem768,
    X25519MlKem768,
    XWing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// 권장
    Preferred,
    /// 허용하되 경고
    Deprecated,
    /// 거부
    Disallowed,
}

/// 양자 내성 여부
pub fn pq_safe(k: KemId) -> bool {
    matches!(k, KemId::MlKem768 | KemId::X25519MlKem768 | KemId::XWing)
}

/// 연도별 정책: 정책 파일만 바꾸면 동작이 바뀐다.
pub struct Policy {
    pub table: BTreeMap<KemId, Status>,
    pub order: Vec<KemId>,
}

impl Policy {
    /// 예시 정책: 2030년 이후 고전 단독은 폐기 예정,
    /// 2035년 이후 금지 (NIST IR 8547 일정을 단순화).
    pub fn for_year(year: u32) -> Policy {
        use KemId::*;
        let classic = if year >= 2035 {
            Status::Disallowed
        } else if year > 2030 {
            Status::Deprecated
        } else {
            Status::Preferred
        };
        let mut t = BTreeMap::new();
        t.insert(X25519, classic);
        t.insert(P256, classic);
        t.insert(MlKem768, Status::Preferred);
        t.insert(X25519MlKem768, Status::Preferred);
        t.insert(XWing, Status::Preferred);
        let order = vec![X25519MlKem768, XWing, MlKem768, X25519, P256];
        Policy { table: t, order }
    }

    /// 상대가 지원하는 목록에서 정책상 가장 좋은 것을 고른다.
    pub fn negotiate(&self, peer: &[KemId]) -> Option<KemId> {
        self.order.iter().copied().find(|k| {
            peer.contains(k)
                && self.table.get(k) != Some(&Status::Disallowed)
        })
    }
}

/// 자기 기술(self-describing) 암호문: 식별자를 앞에 붙여
/// 나중에 알고리즘을 바꿔도 옛 데이터를 읽을 수 있게 한다.
pub fn tag(id: KemId, body: &[u8]) -> Vec<u8> {
    let mut v = vec![id as u8];
    v.extend_from_slice(body);
    v
}

pub fn untag(data: &[u8]) -> Option<(KemId, &[u8])> {
    use KemId::*;
    let id = match *data.first()? {
        0 => X25519,
        1 => P256,
        2 => MlKem768,
        3 => X25519MlKem768,
        4 => XWing,
        _ => return None,
    };
    Some((id, &data[1..]))
}
