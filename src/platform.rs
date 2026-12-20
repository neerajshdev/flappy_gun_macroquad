//! ==============================================================================
//! Module: platform.rs
//! Role: Generic OS-level platform actions requested from the UI — currently
//!       opens the in-app Privacy Policy URL in the system browser (GDPR/CCPA
//!       disclosure entry point required by Google Play and Appodeal).
//! Architecture: System / Platform Worker (command-queue JNI bridge on Android,
//!               direct process spawn on desktop)
//! Dependencies: std::process (desktop), std::sync::{Mutex, OnceLock},
//!               std::collections::VecDeque
//! ==============================================================================

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

/// Publisher-hosted privacy policy surfaced on the ready screen and required
/// by Google Play + Appodeal (see specs/monetization_revive.md §6.1).
/// Mirrored by PlatformManager.PRIVACY_POLICY_URL in Java — keep in sync.
pub const PRIVACY_POLICY_URL: &str = "https://www.chikuapps.com/privacy/flappygun";

// ── Rust -> Java Command Queue (Android) ──────────────────────────────────────
// Mirrors src/ads.rs: `PlatformManager` (Java) polls `takeCommand()` every
// ~100 ms and executes the action on the main thread, avoiding Rust->Java
// JNI upcalls entirely.

const CMD_NONE: u8 = 0;

#[cfg(target_os = "android")]
const CMD_OPEN_PRIVACY_POLICY: u8 = 1;

static CMD_QUEUE: OnceLock<Mutex<VecDeque<u8>>> = OnceLock::new();

fn cmd_queue() -> &'static Mutex<VecDeque<u8>> {
    CMD_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

#[cfg(target_os = "android")]
fn queue_cmd(cmd: u8) {
    if let Ok(mut q) = cmd_queue().lock() {
        q.push_back(cmd);
    }
}

/// Open the privacy policy page in the system browser. Fire-and-forget: never
/// blocks or panics the frame loop (zero-unhandled-panic policy).
pub fn open_privacy_policy() {
    #[cfg(target_os = "android")]
    queue_cmd(CMD_OPEN_PRIVACY_POLICY);

    #[cfg(not(target_os = "android"))]
    open_in_system_browser(PRIVACY_POLICY_URL);
}

/// Desktop fallback: spawn the platform's default URL handler. Spawn failures
/// (e.g. headless environments without a browser) are logged, never panicked.
#[cfg(not(target_os = "android"))]
fn open_in_system_browser(url: &str) {
    let (program, args): (&str, Vec<&str>) = if cfg!(target_os = "macos") {
        ("open", vec![url])
    } else if cfg!(target_os = "windows") {
        // `start` treats the first quoted argument as the window title.
        ("cmd", vec!["/C", "start", "", url])
    } else {
        ("xdg-open", vec![url])
    };

    if let Err(err) = std::process::Command::new(program).args(args).spawn() {
        eprintln!("[platform] failed to open browser for {}: {}", url, err);
    }
}

// ── JNI Entrypoints (Java -> Rust) ────────────────────────────────────────────
// Implemented as plain `extern "C"` symbols; harmless (unused) on desktop, but
// compiled everywhere so `cargo check` validates them on any target.

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_chikuapps_game_flappygun_PlatformNative_takeCommand(
    _env: *mut std::os::raw::c_void,
    _class: *mut std::os::raw::c_void,
) -> i32 {
    if let Ok(mut q) = cmd_queue().lock() {
        q.pop_front().map(|c| c as i32).unwrap_or(CMD_NONE as i32)
    } else {
        CMD_NONE as i32
    }
}
