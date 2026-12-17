//! Installing and removing: a copy in LocalAppData plus a sign-in entry.

use crate::{logic::{offer, Offer}, registry as reg, wide, CLASS};
use std::{fs, path::PathBuf, process::Command, ptr::{null, null_mut}, thread::sleep, time::Duration};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Task Manager keeps its own "disabled" mark for startup entries.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "BlurryTaskbarIconFix";

pub fn message(text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide(crate::TITLE).as_ptr(), style | MB_SETFOREGROUND) }
}

pub fn folder() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join(NAME)).ok_or("LOCALAPPDATA is not set.".into())
}

fn stop_watcher() -> Result<(), String> {
    let class = wide(CLASS);
    for _ in 0..50 {
        let h = unsafe { FindWindowW(class.as_ptr(), null()) };
        if h.is_null() { sleep(Duration::from_millis(200)); return Ok(()); }
        unsafe { PostMessageW(h, WM_CLOSE, 0, 0) };
        sleep(Duration::from_millis(200));
    }
    Err("The running Blurry Taskbar Icon Fix did not close within 10 seconds.".into())
}

pub fn install() -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| format!("Could not find this program's own file: {e}"))?;
    let dir = folder()?;
    let target = dir.join("BlurryTaskbarIconFix.exe");
    stop_watcher()?;
    if me != target {
        fs::create_dir_all(&dir).and_then(|_| fs::read(&me)).and_then(|bytes| fs::write(&target, bytes))
            .map_err(|e| format!("Could not copy Blurry Taskbar Icon Fix to {}: {e}", target.display()))?;
    }
    reg::set_string(RUN, NAME, &format!("\"{}\" --watch", target.display()))?;
    reg::delete(APPROVED, NAME)?;
    // Its own folder as working directory, so the folder it was installed from is not kept in use.
    Command::new(&target).arg("--watch").current_dir(&dir).spawn().map_err(|e| format!("Could not start {}: {e}", target.display()))?;
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    stop_watcher()?;
    reg::delete(RUN, NAME)?;
    reg::delete(APPROVED, NAME)?;
    let dir = folder()?;
    if !dir.exists() { return Ok(()); }
    if std::env::current_exe().is_ok_and(|me| me.starts_with(&dir)) {
        return Err(format!("Blurry Taskbar Icon Fix is switched off. Windows cannot delete a running program, so delete this folder yourself: {}", dir.display()));
    }
    fs::remove_dir_all(&dir).map_err(|e| format!("Could not delete {}: {e}", dir.display()))
}

/// Started by double-click.
pub fn ask() -> Result<(), String> {
    let target = folder()?.join("BlurryTaskbarIconFix.exe");
    let me = std::env::current_exe().and_then(fs::read).map_err(|e| format!("Could not read this program's own file: {e}"))?;
    let same = fs::read(&target).is_ok_and(|installed| installed == me);
    let running = unsafe { !FindWindowW(wide(CLASS).as_ptr(), null()).is_null() };
    let question = match offer(reg::has_value(RUN, NAME), same, running) {
        Offer::Install => "Install Blurry Taskbar Icon Fix and start it with Windows?",
        Offer::Update => "Replace the installed Blurry Taskbar Icon Fix with this version?",
        Offer::Start => "Blurry Taskbar Icon Fix is installed but not running. Start it?",
        Offer::Remove => {
            if message("Blurry Taskbar Icon Fix is running. Remove it?", MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
                uninstall()?;
                message("Blurry Taskbar Icon Fix was removed.", MB_ICONINFORMATION);
            }
            return Ok(());
        }
    };
    if message(question, MB_YESNO | MB_ICONQUESTION) == IDYES {
        install()?;
        message("Blurry Taskbar Icon Fix is running.", MB_ICONINFORMATION);
    }
    Ok(())
}
