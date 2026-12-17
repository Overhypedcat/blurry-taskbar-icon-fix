# Blurry Taskbar Icon Fix

Background program that refreshes Windows 11 taskbar icons after display changes, waking and unlocking. Public repo: Overhypedcat/blurry-taskbar-icon-fix. Local: C:\Apps\BlurryTaskbarIconFix.

## Build, test, install
- `cargo test`, `cargo build --release`. `build.rs` embeds the icon and version info (needs windres or rc.exe).
- `BlurryTaskbarIconFix.exe` asks to install or remove; `--install`, `--uninstall` do it without asking; `--watch` is the background mode; `--watch --log` also writes log.txt beside the installed exe.

## Architecture
- `src/logic.rs`: pure decisions, unit tested.
- `src/taskbar.rs`: sends the two refresh notices.
- `src/main.rs`: hidden window, events, debounce timer, error tray icon.
- `src/log.rs`: optional diagnostic log.
- `ante.md`: the Ante spec; keep it matching the code.
- `src/setup.rs`: install, remove. `src/registry.rs`: HKCU access.

## Decisions
- The fix must be invisible and leave Windows settings alone: no Explorer restart, no scaling change, no flipping of the small-buttons setting.
- Event driven, no polling; almost no footprint. No hard-coded DPI or monitor.
- The name shown in Task Manager must say plainly what the program does.

## Facts learned
- After Modern Standby the monitors can look unchanged while the icons are blurred, so every display, wake and unlock event triggers a refresh; never skip one because the displays look the same.
- Explorer's system DPI is fixed when its process starts. After docking at a lower scaling, desktop apps' icons therefore come from another source image than after an Explorer restart, but they are sharp after the refresh.
- `SHCNE_UPDATEIMAGE` (-1) sharpens app icons but not Task View; `ImmersiveColorSet` sharpens Task View and Store apps only. Both are needed.
- The network, sound and battery icons can still be blurred (drawn a fraction of a pixel off) 40 seconds after waking, when the 1.5 s and 5.5 s refreshes should be over. `ImmersiveColorSet` sent about a minute after waking sharpened them, and it does not change icons that are already sharp. What blurs them, and when, is not known; the late refreshes (20.5 s and 60.5 s) are there to cover it.
- `SHCNE_ASSOCCHANGED` and the `WindowMetrics` broadcast do not fix the blur. Flipping `IconSizePreference` does, but visibly, and unreliably when flipped back at once.
- To reproduce: show only on the laptop screen, restart Explorer there, then extend to a monitor with lower scaling.
- Broadcasts do not reach message-only windows, so the watcher uses a hidden top-level window.
- Rust embeds toolchain paths, including the Windows user name, in the exe. Build releases with `RUSTFLAGS` containing `--remap-path-prefix` for `.rustup`, `.cargo` and the project folder, and search the exe for the user name before uploading.
