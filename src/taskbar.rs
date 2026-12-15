//! Reads the displays and makes the taskbar lay out and load its icons again.

use crate::{logic::Displays, wide};
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{LPARAM, POINT, RECT},
    Graphics::Gdi::{EnumDisplayMonitors, MonitorFromPoint, HDC, HMONITOR, MONITOR_DEFAULTTOPRIMARY},
    UI::{
        HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
        Shell::{SHChangeNotify, SHCNE_UPDATEIMAGE, SHCNF_DWORD, SHCNF_FLUSHNOWAIT},
        WindowsAndMessaging::*,
    },
};

fn dpi(m: HMONITOR) -> Result<u32, String> {
    let (mut x, mut y) = (0, 0);
    let hr = unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y) };
    if hr != 0 { return Err(format!("Could not read a monitor's scaling (Windows error {hr:#x}).")); }
    Ok(x)
}

unsafe extern "system" fn collect(m: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> i32 {
    (*(list as *mut Vec<HMONITOR>)).push(m);
    1
}

pub fn displays() -> Result<Displays, String> {
    let mut list: Vec<HMONITOR> = Vec::new();
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), null(), Some(collect), &mut list as *mut _ as LPARAM) };
    let primary = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    Ok(Displays { primary_dpi: dpi(primary)?, all_dpi: list.into_iter().map(dpi).collect::<Result<_, _>>()? })
}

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
