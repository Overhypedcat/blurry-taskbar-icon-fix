//! Makes the taskbar lay out and load its icons again.

use crate::wide;
use std::ptr::null;
use windows_sys::Win32::UI::{
    Shell::{SHChangeNotify, SHCNE_UPDATEIMAGE, SHCNF_DWORD, SHCNF_FLUSHNOWAIT},
    WindowsAndMessaging::*,
};

pub fn exists() -> bool {
    unsafe { !FindWindowW(wide("Shell_TrayWnd").as_ptr(), null()).is_null() }
}

/// Makes the taskbar load and place its icons again, without any visible change.
/// Two notices are needed: the first covers app icons, the second the Task View button.
pub fn refresh() -> Result<(), String> {
    const ALL_IMAGES: usize = usize::MAX;
    unsafe { SHChangeNotify(SHCNE_UPDATEIMAGE as i32, SHCNF_DWORD | SHCNF_FLUSHNOWAIT, ALL_IMAGES as *const _, null()) };
    let text = wide("ImmersiveColorSet");
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let class = wide(class);
        let mut h = std::ptr::null_mut();
        // Bounded: there are never anywhere near 32 taskbars.
        for _ in 0..32 {
            h = unsafe { FindWindowExW(std::ptr::null_mut(), h, class.as_ptr(), null()) };
            if h.is_null() { break; }
            let mut r = 0;
            let ok = unsafe { SendMessageTimeoutW(h, WM_SETTINGCHANGE, 0, text.as_ptr() as isize, SMTO_ABORTIFHUNG, 3000, &mut r) };
            if ok == 0 { return Err("The taskbar did not respond, so its icons could not be refreshed.".into()); }
        }
    }
    Ok(())
}
