//! goto fail 재현: 검사 하나가 건너뛰어지는 구조.
#[derive(Debug, PartialEq, Eq)]
pub enum Err {
    BadHash,
    BadSig,
}

fn check_hash(ok: bool) -> Result<(), Err> {
    if ok {
        Ok(())
    } else {
        Err(Err::BadHash)
    }
}
fn check_sig(ok: bool) -> Result<(), Err> {
    if ok {
        Ok(())
    } else {
        Err(Err::BadSig)
    }
}

/// C 코드를 흉내 낸 버전: 상태 코드 변수 + 조기 탈출.
/// 두 번째 `goto fail` 이 조건 없이 실행되는 상황을
/// `duplicated` 플래그로 모사한다.
pub fn verify_c_style(
    hash_ok: bool,
    sig_ok: bool,
    duplicated: bool,
) -> i32 {
    let mut err = 0;
    'fail: {
        if !hash_ok {
            err = -1;
            break 'fail;
        }
        if duplicated {
            // err 는 여전히 0 인 채로 탈출한다.
            break 'fail;
        }
        if !sig_ok {
            err = -2;
            break 'fail;
        }
    }
    err
}

/// Rust 식: 모든 검사가 `?` 로 연결되고 성공 값은
/// 마지막에만 만들어진다.
pub fn verify_rust(hash_ok: bool, sig_ok: bool) -> Result<(), Err> {
    check_hash(hash_ok)?;
    check_sig(sig_ok)?;
    Ok(())
}
