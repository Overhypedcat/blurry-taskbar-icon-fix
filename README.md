# Blurry Taskbar Icon Fix

Fixes the blurry pinned icons on the Windows 11 taskbar that appear after connecting a monitor whose scaling differs from the laptop's own screen.

## Features

- Makes the taskbar icons sharp again about two seconds after a monitor is connected, disconnected or rescaled.
- Works with any monitors and any scaling percentages; there is nothing to configure.
- Does not restart File Explorer, resize the taskbar or change any Windows setting.
- Starts with Windows and sleeps until the displays change.
- Stays invisible. If something goes wrong, a warning icon appears in the notification area, and it disappears once a retry succeeds.

## How it works

When the monitors or their scaling change, the Windows 11 taskbar can keep icons it loaded for the previous scaling and place them between pixels. Both make them look soft.

The program waits for Windows to announce a display change. Once the displays have been quiet for 1.5 seconds, it sends the taskbar two standard Windows notices: "icon images have changed" and "the colour theme has changed". The taskbar then loads and places its icons again, with no visible movement. No Windows setting is changed. The same refresh runs once at sign-in and after File Explorer restarts.

It is a single Rust executable that calls the Windows API directly.

## Requirements

Windows 11 (64-bit).

### Install

1. Download `BlurryTaskbarIconFix.exe` from the [latest release](../../releases/latest).
2. Open it and choose Yes.

It copies itself to `%LOCALAPPDATA%\BlurryTaskbarIconFix` and adds a startup entry for the current user. No administrator rights are needed. Task Manager lists it as "Blurry Taskbar Icon Fix".

To remove it, open the downloaded file again and choose Yes. Opening a newer version offers to update instead, and opening it while the program is switched off offers to start it. `BlurryTaskbarIconFix.exe --uninstall` always removes it.

### Build

With [Rust](https://rustup.rs) installed:

```
git clone https://github.com/Overhypedcat/blurry-taskbar-icon-fix
cd blurry-taskbar-icon-fix
cargo test
cargo build --release
```

The program is written to `target\release\BlurryTaskbarIconFix.exe`.

## Notes

- The executable is not code-signed, so Windows SmartScreen may warn when it is first opened.
- Some desktop apps' icons may be drawn from a slightly different source image than after a fresh sign-in. They are equally sharp.
- Licensed under the [MIT License](LICENSE).
