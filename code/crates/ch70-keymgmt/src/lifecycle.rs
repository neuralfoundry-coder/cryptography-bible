//! NIST SP 800-57 식 키 상태 기계 (단순화).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    PreActivation,
    Active,
    /// 새 데이터 보호는 금지, 기존 데이터 처리만 허용.
    Deactivated,
    Compromised,
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Protect, // 암호화·서명
    Process, // 복호화·검증
}

use KeyState::*;

impl KeyState {
    /// 허용되는 상태 전이인가?
    pub fn can_move_to(self, next: KeyState) -> bool {
        matches!(
            (self, next),
            (PreActivation, Active)
                | (PreActivation, Destroyed)
                | (PreActivation, Compromised)
                | (Active, Deactivated)
                | (Active, Compromised)
                | (Deactivated, Destroyed)
                | (Deactivated, Compromised)
                | (Compromised, Destroyed)
        )
    }

    /// 이 상태에서 연산이 허용되는가?
    pub fn allows(self, op: Op) -> bool {
        match (self, op) {
            (Active, _) => true,
            (Deactivated, Op::Process) => true,
            // 침해된 키로 복호화는 사고 조사 중에만, 여기선 거부.
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions() {
        assert!(PreActivation.can_move_to(Active));
        assert!(Active.can_move_to(Deactivated));
        assert!(!Destroyed.can_move_to(Active));
        assert!(!Deactivated.can_move_to(Active));
    }

    #[test]
    fn usage() {
        assert!(Active.allows(Op::Protect));
        assert!(!Deactivated.allows(Op::Protect));
        assert!(Deactivated.allows(Op::Process));
        assert!(!Compromised.allows(Op::Process));
    }
}
