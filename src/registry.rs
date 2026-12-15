//! The few HKEY_CURRENT_USER operations the app needs. Errors name the value and the Windows code.

use crate::wide;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_sys::Win32::System::Registry::*;

fn check(code: u32, what: &str, name: &str) -> Result<(), String> {
    if code == 0 { Ok(()) } else { Err(format!("Could not {what} the registry value {name} (Windows error {code}).")) }
}

pub fn set_string(key: &str, name: &str, s: &str) -> Result<(), String> {
    let w = wide(s);
    let code = unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), REG_SZ,
            w.as_ptr() as *const _, (w.len() * 2) as u32)
    };
    check(code, "write", name)
}

pub fn has_value(key: &str, name: &str) -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_ANY,
            null_mut(), null_mut(), null_mut()) == 0
    }
}

pub fn delete(key: &str, name: &str) -> Result<(), String> {
    let code = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr()) };
    if code == ERROR_FILE_NOT_FOUND { Ok(()) } else { check(code, "delete", name) }
}
