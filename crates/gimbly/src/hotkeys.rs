//! System-wide keyboard shortcuts.
//!
//! On Windows a dedicated thread registers the shortcuts with
//! `RegisterHotKey` and waits for `WM_HOTKEY` messages, so they work while
//! Gimbly is minimised or unfocused. Linux and macOS use native services.
//!
//! Every press is reported; releases are reported for
//! [`HotkeyAction::held`] actions, which act while the keys are down.

use crate::settings::{HotkeyAction, KeyCombo};
use std::sync::mpsc::{Receiver, channel};

/// An action and whether its keys went down (`true`) or up.
pub type HotkeyEvent = (HotkeyAction, bool);

pub struct GlobalHotkeys {
    events: Receiver<HotkeyEvent>,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    errors: Receiver<String>,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    _platform: Option<imp::Platform>,
    #[cfg(windows)]
    thread: Option<(u32, std::thread::JoinHandle<()>)>,
}

impl GlobalHotkeys {
    /// Registers `bindings`. Returns the handle and a message for each
    /// shortcut that could not be registered (usually because another app
    /// already owns it).
    pub fn start(
        bindings: Vec<(HotkeyAction, KeyCombo)>,
        _wayland: bool,
        notify: impl Fn() + Send + 'static,
    ) -> (Self, Vec<String>) {
        #[cfg(target_os = "linux")]
        return imp::start(bindings, _wayland, notify);
        #[cfg(not(target_os = "linux"))]
        imp::start(bindings, notify)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub fn take_error(&self) -> Option<String> {
        self.errors.try_recv().ok()
    }

    /// Presses and releases since the last call, oldest first.
    pub fn poll(&self) -> Vec<HotkeyEvent> {
        self.events.try_iter().collect()
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::settings::Key;
    use std::time::Duration;
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
        MOD_WIN, RegisterHotKey, UnregisterHotKey,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetMessageW, MSG, PM_NOREMOVE, PM_REMOVE, PeekMessageW, PostThreadMessageW, WM_HOTKEY,
        WM_QUIT,
    };

    /// How often a held shortcut's key is checked for release. Windows
    /// reports no release for `RegisterHotKey`, so it is polled, and only
    /// while a held action runs.
    const RELEASE_POLL: Duration = Duration::from_millis(15);

    /// Windows virtual-key code of `key`.
    fn virtual_key(key: Key) -> u32 {
        match key {
            Key::Letter(c) => c as u32,
            Key::Digit(d) => 0x30 + d as u32,
            Key::F(n) => 0x70 + (n as u32 - 1),
            Key::Up => 0x26,
            Key::Down => 0x28,
            Key::Left => 0x25,
            Key::Right => 0x27,
            Key::Space => 0x20,
            Key::Home => 0x24,
            Key::End => 0x23,
            Key::PageUp => 0x21,
            Key::PageDown => 0x22,
            Key::Insert => 0x2D,
            Key::Delete => 0x2E,
            Key::Plus => 0xBB,
            Key::Minus => 0xBD,
            Key::Quote => 0xDE,
            Key::BracketLeft => 0xDB,
            Key::BracketRight => 0xDD,
            Key::Period => 0xBE,
        }
    }

    fn modifiers(c: &KeyCombo) -> HOT_KEY_MODIFIERS {
        let mut m = MOD_NOREPEAT;
        for (on, flag) in [
            (c.ctrl, MOD_CONTROL),
            (c.alt, MOD_ALT),
            (c.shift, MOD_SHIFT),
            (c.win, MOD_WIN),
        ] {
            if on {
                m |= flag;
            }
        }
        m
    }

    pub fn start(
        bindings: Vec<(HotkeyAction, KeyCombo)>,
        notify: impl Fn() + Send + 'static,
    ) -> (GlobalHotkeys, Vec<String>) {
        let (event_tx, events) = channel();
        let (ready_tx, ready) = channel();
        let thread = std::thread::Builder::new()
            .name("global-hotkeys".into())
            .spawn(move || {
                // SAFETY: Win32 calls on this thread's own message queue; every
                // registered id is unregistered before the thread ends.
                unsafe {
                    let mut msg = MSG::default();
                    // Create the message queue before anyone posts to it.
                    let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                    let mut registered = Vec::new();
                    let mut failures = Vec::new();
                    for (id, (action, combo)) in bindings.iter().enumerate() {
                        let id = id as i32 + 1;
                        match RegisterHotKey(None, id, modifiers(combo), virtual_key(combo.key)) {
                            Ok(()) => registered.push(id),
                            Err(_) => failures.push(format!(
                                "{} ({}) is already used by another app",
                                combo,
                                action.label().replace('\n', " / ")
                            )),
                        }
                    }
                    let _ = ready_tx.send((GetCurrentThreadId(), failures));
                    // Indexes into `bindings` of held actions still down.
                    let mut held: Vec<usize> = Vec::new();
                    let on_message = |msg: &MSG, held: &mut Vec<usize>| {
                        if msg.message != WM_HOTKEY {
                            return;
                        }
                        let index = msg.wParam.0.wrapping_sub(1);
                        if let Some((action, _)) = bindings.get(index) {
                            let _ = event_tx.send((*action, true));
                            notify();
                            if action.held() && !held.contains(&index) {
                                held.push(index);
                            }
                        }
                    };
                    'run: loop {
                        if held.is_empty() {
                            if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                                break;
                            }
                            on_message(&msg, &mut held);
                            continue;
                        }
                        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                            if msg.message == WM_QUIT {
                                break 'run;
                            }
                            on_message(&msg, &mut held);
                        }
                        held.retain(|&index| {
                            let Some((action, combo)) = bindings.get(index) else {
                                return false;
                            };
                            // The high bit is set while the key is down.
                            let down = GetAsyncKeyState(virtual_key(combo.key) as i32) < 0;
                            if !down {
                                let _ = event_tx.send((*action, false));
                                notify();
                            }
                            down
                        });
                        std::thread::sleep(RELEASE_POLL);
                    }
                    for id in registered {
                        let _ = UnregisterHotKey(None, id);
                    }
                }
            });
        let (thread, failures) = match thread.ok().zip(ready.recv().ok()) {
            Some((handle, (thread_id, failures))) => (Some((thread_id, handle)), failures),
            None => (
                None,
                vec!["Could not start the global hotkey thread".into()],
            ),
        };
        (GlobalHotkeys { events, thread }, failures)
    }

    impl Drop for GlobalHotkeys {
        fn drop(&mut self) {
            if let Some((thread_id, handle)) = self.thread.take() {
                // SAFETY: posting WM_QUIT to a thread we own ends its loop.
                let _ = unsafe {
                    PostThreadMessageW(thread_id, WM_QUIT, Default::default(), Default::default())
                };
                let _ = handle.join();
            }
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "hotkeys/unix.rs"]
mod imp;

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod imp {
    use super::*;

    pub fn start(
        _bindings: Vec<(HotkeyAction, KeyCombo)>,
        _notify: impl Fn() + Send + 'static,
    ) -> (GlobalHotkeys, Vec<String>) {
        let (_tx, events) = channel();
        (
            GlobalHotkeys { events },
            vec!["Global hotkeys are only implemented on Windows so far".into()],
        )
    }
}
