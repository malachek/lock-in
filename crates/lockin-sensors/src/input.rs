//! Keystroke and pointer **counts**, never which key or where (ADR-0004).
//!
//! * **macOS:** reads the system's running event counters
//!   (`CGEventSourceCounterForEventType`) once per sample and takes the delta.
//!   No event tap, no callback: the app never receives an event, let alone a
//!   key code. Counters may need Input Monitoring permission, so access is
//!   reported via `CGPreflightListenEventAccess`.
//! * **Windows:** low-level keyboard/mouse hooks on a dedicated thread whose
//!   callbacks only bump an atomic counter. They check the message type
//!   (key-down, button-down, wheel) and never read the event struct, so the
//!   key code is not looked at. This is the only `unsafe` in the workspace.
//! * **Other OSes:** unsupported; counts stay 0 and the score falls back to
//!   idle time.

use crate::InputAccess;

/// Running input counter. Create once and call [`InputCounter::take`] each
/// sample to get the counts since the previous call.
#[derive(Debug)]
pub struct InputCounter {
    last: (u32, u32),
    seen_input: bool,
}

impl Default for InputCounter {
    fn default() -> Self {
        Self::start()
    }
}

impl InputCounter {
    pub fn start() -> Self {
        platform::start();
        Self {
            last: platform::totals(),
            seen_input: false,
        }
    }

    /// (key-downs, clicks + scroll ticks) since the last call, saturated to u16.
    pub fn take(&mut self) -> (u16, u16) {
        let now = platform::totals();
        let d = delta(self.last, now);
        self.last = now;
        if d != (0, 0) {
            self.seen_input = true;
        }
        d
    }

    /// Whether counts are flowing. Counts seen at all means access works,
    /// whatever the permission preflight says.
    pub fn access(&self) -> InputAccess {
        if self.seen_input {
            InputAccess::Granted
        } else {
            platform::access()
        }
    }
}

/// Ask the OS for permission where it has a prompt (macOS). Returns the
/// access state afterwards; the user may still need to flip a toggle in
/// System Settings and restart the app.
pub fn request_access() -> InputAccess {
    platform::request();
    platform::access()
}

/// Counter delta, tolerant of wrap-around, saturated to u16.
fn delta(last: (u32, u32), now: (u32, u32)) -> (u16, u16) {
    let sat = |v: u32| u16::try_from(v).unwrap_or(u16::MAX);
    (
        sat(now.0.wrapping_sub(last.0)),
        sat(now.1.wrapping_sub(last.1)),
    )
}

#[cfg(all(feature = "os", target_os = "macos"))]
mod platform {
    use crate::InputAccess;
    use objc2_core_graphics::{
        CGEventSource, CGEventSourceStateID, CGEventType, CGPreflightListenEventAccess,
        CGRequestListenEventAccess,
    };

    pub fn start() {}

    pub fn totals() -> (u32, u32) {
        let count = |t| {
            CGEventSource::counter_for_event_type(CGEventSourceStateID::CombinedSessionState, t)
        };
        let keys = count(CGEventType::KeyDown);
        let pointer = [
            CGEventType::LeftMouseDown,
            CGEventType::RightMouseDown,
            CGEventType::OtherMouseDown,
            CGEventType::ScrollWheel,
        ]
        .into_iter()
        .fold(0u32, |acc, t| acc.wrapping_add(count(t)));
        (keys, pointer)
    }

    pub fn access() -> InputAccess {
        if CGPreflightListenEventAccess() {
            InputAccess::Granted
        } else {
            InputAccess::NeedsPermission
        }
    }

    pub fn request() {
        CGRequestListenEventAccess();
    }
}

#[cfg(all(feature = "os", target_os = "windows"))]
#[allow(unsafe_code)] // ADR-0004: Win32 hooks have no safe wrapper we trust.
mod platform {
    use crate::InputAccess;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
    use std::sync::Once;
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetMessageW, SetWindowsHookExW, HC_ACTION, MSG, WH_KEYBOARD_LL,
        WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_MOUSEHWHEEL, WM_MOUSEWHEEL,
        WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_XBUTTONDOWN,
    };

    static KEYS: AtomicU32 = AtomicU32::new(0);
    static POINTER: AtomicU32 = AtomicU32::new(0);
    static HOOKED: AtomicBool = AtomicBool::new(false);
    static START: Once = Once::new();

    // Callbacks look only at `code` and the message id in `wparam`. `lparam`
    // (which points at the key code / cursor position) is passed straight on
    // to the next hook without being read.
    unsafe extern "system" fn keyboard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let msg = wparam as u32;
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                KEYS.fetch_add(1, Relaxed);
            }
        }
        // SAFETY: forwarding the unmodified arguments we were given.
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    unsafe extern "system" fn mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let msg = wparam as u32;
            if matches!(
                msg,
                WM_LBUTTONDOWN
                    | WM_RBUTTONDOWN
                    | WM_MBUTTONDOWN
                    | WM_XBUTTONDOWN
                    | WM_MOUSEWHEEL
                    | WM_MOUSEHWHEEL
            ) {
                POINTER.fetch_add(1, Relaxed);
            }
        }
        // SAFETY: forwarding the unmodified arguments we were given.
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    pub fn start() {
        START.call_once(|| {
            let _ = std::thread::Builder::new()
                .name("lockin-input-counts".into())
                .spawn(|| {
                    // SAFETY: plain Win32 calls with valid function pointers.
                    // Low-level hooks are called on this thread, which must
                    // pump messages for as long as the hooks are installed.
                    unsafe {
                        let module = GetModuleHandleW(std::ptr::null());
                        let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0);
                        let ms = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), module, 0);
                        HOOKED.store(!kb.is_null() && !ms.is_null(), Relaxed);
                        let mut msg: MSG = std::mem::zeroed();
                        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
                    }
                });
        });
    }

    pub fn totals() -> (u32, u32) {
        (KEYS.load(Relaxed), POINTER.load(Relaxed))
    }

    pub fn access() -> InputAccess {
        if HOOKED.load(Relaxed) {
            InputAccess::Granted
        } else {
            InputAccess::Unsupported
        }
    }

    pub fn request() {}
}

#[cfg(not(all(feature = "os", any(target_os = "macos", target_os = "windows"))))]
mod platform {
    use crate::InputAccess;

    pub fn start() {}

    pub fn totals() -> (u32, u32) {
        (0, 0)
    }

    pub fn access() -> InputAccess {
        InputAccess::Unsupported
    }

    pub fn request() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_counts_since_last() {
        assert_eq!(delta((10, 5), (13, 9)), (3, 4));
    }

    #[test]
    fn delta_survives_counter_wrap() {
        assert_eq!(delta((u32::MAX - 1, 0), (2, 0)), (4, 0));
    }

    #[test]
    fn delta_saturates() {
        assert_eq!(delta((0, 0), (100_000, 0)), (u16::MAX, 0));
    }

    #[test]
    fn counter_starts_at_zero() {
        let mut c = InputCounter::start();
        let _ = c.access();
        // No OS probes in tests: nothing to count.
        #[cfg(not(feature = "os"))]
        assert_eq!(c.take(), (0, 0));
        #[cfg(feature = "os")]
        let _ = c.take();
    }
}
