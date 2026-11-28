//! Wycheproof JSON 을 읽어 결과를 집계하는 범용 하네스.
use serde_json::Value;

/// 구현이 내린 판정.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Verdict {
    Accept,
    Reject,
    /// 이 구현이 지원하지 않는 매개변수
    Skip,
}

#[derive(Debug, Default)]
pub struct Report {
    pub passed: usize,
    pub skipped: usize,
    /// (tcId, 기대 결과, 주석)
    pub failures: Vec<(u64, String, String)>,
}

/// 파일의 모든 그룹·테스트에 `check` 를 돌린다.
/// "acceptable" 은 어느 판정이든 통과로 본다.
pub fn run<F>(json: &str, mut check: F) -> Report
where
    F: FnMut(&Value, &Value) -> Verdict,
{
    let doc: Value = serde_json::from_str(json).expect("JSON");
    let mut rep = Report::default();
    for g in doc["testGroups"].as_array().unwrap() {
        for t in g["tests"].as_array().unwrap() {
            let want = t["result"].as_str().unwrap();
            let got = check(g, t);
            let ok = match (want, got) {
                (_, Verdict::Skip) => {
                    rep.skipped += 1;
                    continue;
                }
                ("valid", Verdict::Accept) => true,
                ("invalid", Verdict::Reject) => true,
                ("acceptable", _) => true,
                _ => false,
            };
            if ok {
                rep.passed += 1;
            } else {
                rep.failures.push((
                    t["tcId"].as_u64().unwrap(),
                    want.to_string(),
                    t["comment"].as_str().unwrap_or("").into(),
                ));
            }
        }
    }
    rep
}

/// 16진 문자열 필드를 바이트로.
pub fn hx(v: &Value, k: &str) -> Vec<u8> {
    hex::decode(v[k].as_str().unwrap()).unwrap()
}
