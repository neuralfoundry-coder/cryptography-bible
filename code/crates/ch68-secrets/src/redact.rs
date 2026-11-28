//! secrecy: 비밀이 로그·디버그 출력으로 새지 않게
use secrecy::{ExposeSecret, SecretBox, SecretString};

pub struct DbConfig {
    pub host: String,
    pub password: SecretString,
}

impl core::fmt::Debug for DbConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // SecretString 의 Debug 는 내용을 감춘다.
        f.debug_struct("DbConfig")
            .field("host", &self.host)
            .field("password", &self.password)
            .finish()
    }
}

/// 비밀을 꺼내는 곳은 expose_secret() 한 군데로 모인다.
pub fn connect_string(c: &DbConfig) -> usize {
    let pw: &str = c.password.expose_secret();
    // 실제로는 드라이버에 넘긴다. 여기서는 길이만 쓴다.
    c.host.len() + pw.len()
}

/// 고정 크기 키를 힙에 두고 드롭 시 지운다.
pub fn new_key(bytes: [u8; 32]) -> SecretBox<[u8; 32]> {
    SecretBox::new(Box::new(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_is_redacted() {
        let c = DbConfig {
            host: "db.internal".into(),
            password: SecretString::from("hunter2".to_string()),
        };
        let s = format!("{c:?}");
        assert!(s.contains("db.internal"));
        assert!(!s.contains("hunter2"));
        assert!(s.contains("REDACTED"));
        assert_eq!(connect_string(&c), 11 + 7);
    }

    #[test]
    fn secret_box_key() {
        let k = new_key([3; 32]);
        assert_eq!(k.expose_secret()[0], 3);
        let d = format!("{k:?}");
        assert!(d.contains("REDACTED") && !d.contains("3, 3"));
    }
}
