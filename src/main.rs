#![windows_subsystem = "windows"]
//! Keeps taskbar icons sharp: refreshes them whenever the monitors or the main scaling change.

mod logic;
mod registry;
mod setup;
mod taskbar;

use logic::{retry_delay_ms, Tracker};
use std::{cell::RefCell, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
};

pub const CLASS: &str = "BlurryTaskbarIconFixWatcher";
pub const TITLE: &str = "Blurry Taskbar Icon Fix";
const TIMER: usize = 1;
/// Monitors report several changes in a row while connecting; act once they are quiet.
const SETTLE_MS: u32 = 1500;

#[derive(Default)]
struct State { seen: Tracker, failures: u32, warned: bool, taskbar_created: u32 }
thread_local!(static STATE: RefCell<State> = RefCell::default());

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

fn check() -> Result<(), String> {
    // Explorer is restarting: its TaskbarCreated message brings us back here.
    if !taskbar::exists() { return Ok(()); }
    let now = taskbar::displays()?;
    STATE.with_borrow_mut(|s| s.seen.observe(&now));
    if STATE.with_borrow(|s| s.seen.due()) {
        // Marked first: a display change arriving during the refresh must stay noted.
        STATE.with_borrow_mut(|s| s.seen.refreshed(now));
        if let Err(e) = taskbar::refresh() {
            STATE.with_borrow_mut(|s| s.seen.invalidate());
            return Err(e);
        }
    }
    Ok(())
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
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            // If the displays cannot be read right now, the check after the pause reports it.
            if let Ok(now) = taskbar::displays() { STATE.with_borrow_mut(|s| s.seen.observe(&now)); }
            SetTimer(h, TIMER, SETTLE_MS, None);
        }
        WM_TIMER => {
            KillTimer(h, TIMER);
            match check() {
                Ok(()) => {
                    // Also when the icon was reported as not added: a busy taskbar can add it late.
                    let failed = STATE.with_borrow_mut(|s| { s.warned = false; std::mem::take(&mut s.failures) > 0 });
                    if failed { show_error(h, None); }
                }
                Err(e) => {
                    let n = STATE.with_borrow_mut(|s| { s.failures = s.failures.saturating_add(1); s.failures });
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
            // A new taskbar may have been built while the monitors were still changing.
            // It also starts without tray icons, so a standing warning must be added again.
            STATE.with_borrow_mut(|s| { s.seen.invalidate(); s.warned = false; });
            SetTimer(h, TIMER, SETTLE_MS, None);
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
        SetTimer(h, TIMER, SETTLE_MS, None);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { DispatchMessageW(&m); }
    }
    Ok(())
}

fn main() {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let result = match std::env::args().nth(1).as_deref() {
        Some("--watch") => watch(),
        Some("--install") => setup::install(),
        Some("--uninstall") => setup::uninstall(),
        _ => setup::ask(),
    };
    if let Err(e) = result {
        setup::message(&e, MB_ICONERROR);
        std::process::exit(1);
    }
}
