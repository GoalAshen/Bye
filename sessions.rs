//! Which user is at the console, and forced logoff (works from the SYSTEM service).
use windows_sys::Win32::System::RemoteDesktop::{
    WTSFreeMemory, WTSGetActiveConsoleSessionId, WTSLogoffSession, WTSQuerySessionInformationW, WTSUserName,
};

fn console_id() -> Option<u32> {
    let id = unsafe { WTSGetActiveConsoleSessionId() };
    if id == 0xFFFF_FFFF { None } else { Some(id) }
}

/// Name of the user logged in at the console (None at the sign-in screen).
pub fn console_user() -> Option<String> {
    let id = console_id()?;
    let mut p: *mut u16 = std::ptr::null_mut();
    let mut len: u32 = 0;
    let ok = unsafe { WTSQuerySessionInformationW(0, id, WTSUserName, &mut p, &mut len) };
    if ok == 0 || p.is_null() { return None; }
    let name = unsafe {
        let mut n = 0usize;
        while *p.add(n) != 0 { n += 1; }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    };
    unsafe { WTSFreeMemory(p as *mut _) };
    if name.is_empty() { None } else { Some(name) }
}

pub fn logoff_console() {
    if let Some(id) = console_id() { unsafe { WTSLogoffSession(0, id, 0); } }
}
