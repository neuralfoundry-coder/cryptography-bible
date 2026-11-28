//! mlock 과 코어 덤프 차단 (유닉스)
use std::io;

/// 페이지 정렬된 비밀 버퍼. 스왑되지 않게 잠그고,
/// 드롭 시 지운 뒤 잠금을 푼다.
pub struct LockedBuf {
    ptr: *mut u8,
    len: usize,
    locked: bool,
}

fn page_size() -> usize {
    unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize }
}

impl LockedBuf {
    pub fn new(len: usize) -> io::Result<Self> {
        let ps = page_size();
        let size = len.div_ceil(ps).max(1) * ps;
        let ptr = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                size,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANON,
                -1,
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let locked = unsafe { libc::mlock(ptr, size) } == 0;
        #[cfg(target_os = "linux")]
        unsafe {
            // 코어 덤프에서 이 영역을 빼 달라고 요청한다.
            libc::madvise(ptr, size, libc::MADV_DONTDUMP);
        }
        Ok(LockedBuf {
            ptr: ptr as *mut u8,
            len: size,
            locked,
        })
    }

    /// mlock 이 RLIMIT_MEMLOCK 등으로 실패했을 수 있다.
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    pub fn as_mut(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for LockedBuf {
    fn drop(&mut self) {
        crate::wipe::volatile_wipe(self.as_mut());
        unsafe {
            let p = self.ptr as *mut libc::c_void;
            if self.locked {
                libc::munlock(p, self.len);
            }
            libc::munmap(p, self.len);
        }
    }
}

/// 이 프로세스의 코어 덤프 크기 한도를 0 으로.
pub fn disable_core_dumps() -> io::Result<()> {
    let r = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &r) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_buffer_roundtrip() {
        let mut b = LockedBuf::new(64).unwrap();
        assert!(b.as_mut().len() >= 64);
        b.as_mut()[..4].copy_from_slice(b"key!");
        assert_eq!(&b.as_mut()[..4], b"key!");
        // 작은 버퍼는 보통 잠긴다(한도 내).
        println!("mlock 성공: {}", b.is_locked());
    }

    #[test]
    fn core_limit() {
        disable_core_dumps().unwrap();
        let mut r = libc::rlimit {
            rlim_cur: 1,
            rlim_max: 1,
        };
        unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut r) };
        assert_eq!(r.rlim_cur, 0);
    }
}
