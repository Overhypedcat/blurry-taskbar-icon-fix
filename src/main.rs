#![windows_subsystem = "windows"]
//! Keeps taskbar icons sharp: refreshes them whenever the screens change or wake up.

mod log;
mod logic;
mod registry;
mod setup;
mod taskbar;

use logic::{is_wake, next_pass_ms, retry_delay_ms};
use std::{cell::RefCell, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::*,
    System::{
        LibraryLoader::GetModuleHandleW,
        Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING},
        RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION},
        SystemServices::GUID_CONSOLE_DISPLAY_STATE,
        Threading::CreateMutexW,
    },
    UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
};

pub const CLASS: &str = "BlurryTaskbarIconFixWatcher";
pub const TITLE: &str = "Blurry Taskbar Icon Fix";
const TIMER: usize = 1;

/// `passes` counts the refreshes since the last sign of a change.
#[derive(Default)]
struct State { passes: u32, failures: u32, warned: bool, taskbar_created: u32 }
thread_local!(static STATE: RefCell<State> = RefCell::default());

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// Something may have blurred the taskbar: refresh once things are quiet. Repeated signs restart the wait.
fn changed(h: HWND, why: &str) {
    log::write(why);
    STATE.with_borrow_mut(|s| s.passes = 0);
    schedule(h);
}

fn schedule(h: HWND) {
    if let Some(ms) = next_pass_ms(STATE.with_borrow(|s| s.passes)) {
        unsafe { SetTimer(h, TIMER, ms, None) };
    }
}

fn check() -> Result<(), String> {
    // Explorer is restarting: its TaskbarCreated message brings us back here.
    if !taskbar::exists() { return Ok(()); }
    taskbar::refresh()
}

/// The tray icon exists only while something is wrong. Returns whether it is now shown.
fn show_error(hwnd: HWND, text: Option<&str>) -> bool {
    let mut n: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = hwnd;
    n.uID = 1;
    unsafe {
        let Some(text) = text else { Shell_NotifyIconW(NIM_DELETE, &n); return false };
        n.uFlags = NIF_ICON | NIF_TIP | NIF_INFO;
        n.hIcon = LoadIconW(null_mut(), IDI_WARNING);
        n.dwInfoFlags = NIIF_WARNING;
        let copy = |dst: &mut [u16], s: &str| {
            let max = dst.len() - 1;
            for (d, c) in dst[..max].iter_mut().zip(s.encode_utf16()) { *d = c; }
        };
        copy(&mut n.szTip, &format!("{TITLE}: {text}"));
        copy(&mut n.szInfoTitle, TITLE);
        copy(&mut n.szInfo, text);
        Shell_NotifyIconW(NIM_ADD, &n) != 0 || Shell_NotifyIconW(NIM_MODIFY, &n) != 0
    }
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_DISPLAYCHANGE | WM_DPICHANGED => changed(h, "display change"),
        WM_POWERBROADCAST => {
            let screen = (w == PBT_POWERSETTINGCHANGE as usize && l != 0)
                .then(|| (*(l as *const POWERBROADCAST_SETTING)).Data[0] as u32);
            if is_wake(w as u32, screen) { changed(h, "wake") } else { log::write(&format!("power event {w:#x} screen {screen:?}")) }
            return 1;
        }
        WM_WTSSESSION_CHANGE if w == WTS_SESSION_UNLOCK as usize => changed(h, "unlock"),
        WM_TIMER => {
            KillTimer(h, TIMER);
            // Counted first: a change arriving during the refresh resets the count and stays noted.
            STATE.with_borrow_mut(|s| s.passes += 1);
            match check() {
                Ok(()) => {
                    log::write("refreshed");
                    // Also when the icon was reported as not added: a busy taskbar can add it late.
                    let failed = STATE.with_borrow_mut(|s| { s.warned = false; std::mem::take(&mut s.failures) > 0 });
                    if failed { show_error(h, None); }
                    schedule(h);
                }
                Err(e) => {
                    let n = STATE.with_borrow_mut(|s| { s.passes = 0; s.failures = s.failures.saturating_add(1); s.failures });
                    log::write(&format!("failed: {e}"));
                    if !STATE.with_borrow(|s| s.warned) {
                        let shown = show_error(h, Some(&e));
                        STATE.with_borrow_mut(|s| s.warned = shown);
                    }
                    SetTimer(h, TIMER, retry_delay_ms(n), None);
                }
            }
        }
        WM_CLOSE => { DestroyWindow(h); }
        WM_DESTROY => { show_error(h, None); PostQuitMessage(0); }
        _ if msg != 0 && msg == STATE.with_borrow(|s| s.taskbar_created) => {
            // It starts without tray icons, so a standing warning must be added again.
            STATE.with_borrow_mut(|s| s.warned = false);
            changed(h, "taskbar created");
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}

fn watch() -> Result<(), String> {
    unsafe {
        CreateMutexW(null(), 0, wide("BlurryTaskbarIconFixWatcherMutex").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS { return Ok(()); }
        let class = wide(CLASS);
        let inst = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        STATE.with_borrow_mut(|s| s.taskbar_created = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
        // A hidden top-level window: message-only windows do not receive broadcasts.
        let h = CreateWindowExW(WS_EX_TOOLWINDOW, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 0, 0,
            null_mut(), null_mut(), inst, null());
        if h.is_null() { return Err(format!("Could not start watching the monitors (Windows error {}).", GetLastError())); }
        // Monitors can look unchanged after sleep, so waking and unlocking are signs of their own.
        if RegisterPowerSettingNotification(h, &GUID_CONSOLE_DISPLAY_STATE, 0) == 0 {
            return Err(format!("Could not watch for the screen waking up (Windows error {}).", GetLastError()));
        }
        if WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION) == 0 {
            return Err(format!("Could not watch for the PC being unlocked (Windows error {}).", GetLastError()));
        }
        changed(h, "started");
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { DispatchMessageW(&m); }
    }
    Ok(())
}

fn main() {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let result = match std::env::args().nth(1).as_deref() {
        Some("--watch") => {
            let log = std::env::args().nth(2).as_deref() == Some("--log");
            (if log { log::open() } else { Ok(()) }).and_then(|_| watch())
        }
        Some("--install") => setup::install(),
        Some("--uninstall") => setup::uninstall(),
        _ => setup::ask(),
    };
    if let Err(e) = result {
        setup::message(&e, MB_ICONERROR);
        std::process::exit(1);
    }
}
