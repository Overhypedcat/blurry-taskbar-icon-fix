# Ante spec: Blurry Taskbar Icon Fix
<!-- ante-format 3 -->

> Written in Ante for the builder. Conventions:
> - Parts form a tree. `in` names the containing part; `-` means top level.
> - `kind` gives the part's category and, in parentheses, what that category means.
> - Other fields are the author's answers. A missing field is unanswered: choose sensibly and state the choice.
> - `tech.<key>: decide` leaves that technical choice to you.
> - Links read `from -> to: what passes between them`.
> - Flow steps run in listed order. A `question` jumps along its branches; an `end` stops. `by` names the part doing the step.
> - Values are single lines; `\n` is a line break. `[Name]` after an id is a reminder of that part's name.
> - `## Style` is the look of the software; `decide` leaves a value to you.
> - `## Screens` sketches each page on a frame of `frame` pixels: shapes at `x,y` with size `WxH`, later ones drawn on top, a shape inside another listed under it. The sketch is a reference: build the page responsive, as each shape's text and `note` say.
> - In a screen, `-> P5` goes to page P5, or opens it if it is a dialog, sheet or pop-up; `=> P7` sends to part P7; `-> close` closes the dialog it is on.

## Overview
Keeps the icons on the Windows 11 taskbar sharp. Windows leaves them blurry after a monitor is connected, disconnected or rescaled, and after the PC sleeps and wakes; this program makes the taskbar draw them again.

Requirements:
- Works on any Windows 11 PC, with any monitors and scaling; nothing to configure.
- Starts with Windows, without administrator rights.
- Uses almost no resources: it sleeps until Windows announces a change and never polls.
- Invisible: the taskbar does not resize or flicker, File Explorer is not restarted and no Windows setting is changed.
- Task Manager shows a name that says plainly what the program does.
- Installed, updated, started and removed by opening one exe.
- Failures are shown to the user and clear by themselves once a retry succeeds.
- Public and free to reuse (MIT licence): github.com/Overhypedcat/blurry-taskbar-icon-fix

## Style
- theme: both
- background: decide
- surface: decide
- text: decide
- accent: decide
- font: Segoe UI
- corners: rounded
- density: comfortable

## Parts
### P1: PC user
- kind: user (a person or role who uses or is affected by the software; context only, nothing to build)
- in: -
- does: Uses Windows 11 with monitors of different scaling, often a laptop that is docked
- wants: Sharp taskbar icons without having to think about it

### P2: Windows the user sees
- kind: frontend (the user-facing application: a web app, desktop app or mobile app; its pages go inside it)
- in: -
- does: The few moments the program shows itself: setup questions and failure warnings
- users: Anyone with a blurry Windows 11 taskbar
- tech.platform: Windows 11 desktop, 64-bit
- tech.framework: Windows' own message boxes and notification area

### P3: Setup question
- kind: page (one page, screen or window of a frontend)
- in: P2 [Windows the user sees]
- does: Opening the exe asks the one question that fits the current state
- shows: Install, replace the installed version, start it again, or remove it
- actions: Yes does it, No closes without changes

### P4: Result
- kind: page (one page, screen or window of a frontend)
- in: P2 [Windows the user sees]
- does: Confirms what was done, or says what failed and why
- shows: Running, removed, or the error with its Windows error code
- actions: OK closes it

### P5: Failure warning
- kind: page (one page, screen or window of a frontend)
- in: P2 [Windows the user sees]
- does: Tells the user that refreshing the icons failed
- shows: A warning icon in the notification area with the reason; gone once a retry succeeds
- actions: None

### P6: Watcher
- kind: job (work that runs on its own, on a schedule, a queue or an event, with no user waiting for it)
- in: -
- does: Waits in the background for anything that can blur the taskbar, then has the icons refreshed
- trigger: Start, display or scaling change, screen turning on, resume from sleep, unlock, File Explorer restarting
- result: Four refreshes, 1.5, 5.5, 20.5 and 60.5 seconds after the last sign; on failure a warning and retries from 5 seconds up to 5 minutes apart
- tech.runtime: One hidden window in a Rust exe, one copy at a time

### P7: Installer
- kind: module (a piece of code with one job inside a frontend or backend: a component, library or service class)
- in: -
- does: Installs, updates, starts and removes the program for the current user
- trigger: A Yes in the setup question, or --install and --uninstall
- result: A copy in %LOCALAPPDATA%\\BlurryTaskbarIconFix and a startup entry, or neither
- tech.language: Rust
- tech.runtime: Same exe

### P8: Taskbar refresh
- kind: module (a piece of code with one job inside a frontend or backend: a component, library or service class)
- in: -
- does: Makes every taskbar load and place its icons again
- trigger: A request from the watcher
- result: Sharp icons with no visible change, or an error when the taskbar does not respond within 3 seconds
- tech.language: Rust
- tech.runtime: Same exe

### P9: Windows 11
- kind: external (a third-party API or platform the software uses but does not build, such as payments, email, maps, AI or sign-in)
- in: -
- does: Announces display, power and session changes, and draws the taskbar
- which: Windows 11 and its File Explorer taskbar
- account: None
- tech.api: Win32

### P10: Diagnostic log
- kind: files (files and media kept on disk or in object storage, such as uploads, exports or backups)
- in: -
- does: Records each event and refresh with its time, only when started with --watch --log
- lifetime: Started anew each time logging is switched on; removed with the program
- access: The user, to report a problem
- tech.storage: log.txt beside the installed exe

## Links
- L1: P1 [PC user] -> P2 [Windows the user sees]: opens the exe and answers
- L2: P2 [Windows the user sees] -> P7 [Installer]: install, update, start or remove
- L3: P7 [Installer] -> P6 [Watcher]: starts and stops it
- L4: P7 [Installer] -> P9 [Windows 11]: adds or removes the startup entry
- L5: P9 [Windows 11] -> P6 [Watcher]: display, wake, unlock and taskbar events
- L6: P6 [Watcher] -> P8 [Taskbar refresh]: asks for a refresh
- L7: P8 [Taskbar refresh] -> P9 [Windows 11]: "icon images changed" and "colour theme changed" notices
- L8: P6 [Watcher] -> P2 [Windows the user sees]: failure text, or all clear
- L9: P6 [Watcher] -> P10 [Diagnostic log]: events and results

## Screens
> - rect: a box: an area of the page or a control in it; its text and note say which
> - text: text as it reads on the page; its note says what it is, such as a title, a label or a paragraph

### P3: Setup question
- variant: dialog
- entry: yes
- frame: 420x180
- E1 text 20,14 380x20: "Blurry Taskbar Icon Fix" | note: window title
- E2 text 70,60 330x40: "Install Blurry Taskbar Icon Fix and start it with Windows?" | note: the question changes with the state: install, replace, start or remove
- E3 rect 210,130 90x30: "Yes" -> P4 [Result] | note: does it, then shows the result
- E4 rect 310,130 90x30: "No" -> close | note: preselected when the question is to remove

### P4: Result
- variant: dialog
- frame: 420x180
- E5 text 20,14 380x20: "Blurry Taskbar Icon Fix" | note: window title
- E6 text 70,60 330x40: "Blurry Taskbar Icon Fix is running." | note: or that it was removed, or what failed and why
- E7 rect 310,130 90x30: "OK" -> close

### P5: Failure warning
- variant: popup
- entry: yes
- frame: 360x120
- E8 text 60,16 280x20: "Blurry Taskbar Icon Fix" | note: title of the notification from the warning icon
- E9 text 60,44 280x60: "The taskbar did not respond, so its icons could not be refreshed." | note: the actual reason; the warning disappears by itself once a retry succeeds

## Flows
### F1: Install
- S1 step by P3 [Setup question]: The user opens the exe and chooses Yes
- S2 step by P7 [Installer]: Copies the exe, adds the startup entry and starts the watcher
- S3 question by P7 [Installer]: Did every step work?
  - "yes" -> S4
  - "no" -> S5
- S4 end by P4 [Result]: Says the program is running
- S5 end by P4 [Result]: Says which step failed and why

### F2: Sharpen after a monitor change or waking up
- S6 step by P9 [Windows 11]: Announces a display change, the screen turning on, a resume, an unlock or a new taskbar
- S7 step by P6 [Watcher]: Waits until nothing more is announced for 1.5 seconds
- S8 step by P8 [Taskbar refresh]: Sends both notices to every taskbar
- S9 question by P6 [Watcher]: Did the taskbar respond?
  - "yes" -> S10
  - "no" -> S12
- S10 step by P6 [Watcher]: Clears any warning and refreshes three more times within about a minute, for monitors and icons that settle slowly
- S11 end by P9 [Windows 11]: The icons are sharp
- S12 step by P5 [Failure warning]: Shows the reason
- S13 step by P6 [Watcher]: Waits 5 seconds, doubling up to 5 minutes, then tries again
- S14 question by P6 [Watcher]: Did the taskbar respond this time?
  - "yes" -> S10
  - "no" -> S13

### F3: Remove
- S15 step by P3 [Setup question]: The user opens the exe while the program is running and chooses Yes
- S16 step by P7 [Installer]: Stops the watcher and deletes the startup entry and the installed folder
- S17 end by P4 [Result]: Says the program was removed

<!-- ante-layout {"P1":[0,0],"P10":[460,440],"P2":[460,0],"P3":[0,0],"P4":[460,0],"P5":[0,220],"P6":[920,220],"P7":[920,0],"P8":[920,440],"P9":[1380,220]} -->
