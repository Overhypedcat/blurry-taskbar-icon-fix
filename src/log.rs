//! Optional diagnostic log, written only when started with `--watch --log`.

use std::{fs::File, io::Write, sync::{Mutex, OnceLock}};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

static FILE: OnceLock<Mutex<File>> = OnceLock::new();

pub fn open() -> Result<(), String> {
    let path = crate::setup::folder()?.join("log.txt");
    let file = File::create(&path).map_err(|e| format!("Could not create the log {}: {e}", path.display()))?;
    let _ = FILE.set(Mutex::new(file));
    Ok(())
}

pub fn write(text: &str) {
    let Some(file) = FILE.get() else { return };
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    if let Ok(mut f) = file.lock() {
        // A full disk must not stop the program from doing its job.
        let _ = writeln!(f, "{:02}-{:02} {:02}:{:02}:{:02}.{:03} {text}", t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds);
    }
}
