use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, GetLastError, SetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS,
};
use windows::Win32::System::Threading::CreateMutexW;

const RETRY_INTERVAL: Duration = Duration::from_millis(200);
const RETRY_TIMEOUT: Duration = Duration::from_secs(5);

pub fn acquire(retry: bool) -> bool {
    match mutex_name() {
        Some(name) => acquire_named(&name, retry),
        None => true,
    }
}

pub fn mutex_name() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let path = exe.to_string_lossy().to_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    Some(format!("Orbital-{:016x}", hash))
}

pub fn acquire_named(name: &str, retry: bool) -> bool {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let pcwstr = windows::core::PCWSTR(wide.as_ptr());
    let deadline = if retry {
        Some(Instant::now() + RETRY_TIMEOUT)
    } else {
        None
    };
    loop {
        let held = unsafe {
            SetLastError(ERROR_SUCCESS);
            match CreateMutexW(None, false, pcwstr) {
                Ok(handle) => {
                    if GetLastError() == ERROR_ALREADY_EXISTS {
                        let _ = CloseHandle(handle);
                        true
                    } else {
                        false
                    }
                }
                Err(_) => return true,
            }
        };
        if !held {
            return true;
        }
        match deadline {
            Some(d) if Instant::now() < d => std::thread::sleep(RETRY_INTERVAL),
            _ => return false,
        }
    }
}