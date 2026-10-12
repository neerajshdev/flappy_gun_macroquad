//! ==============================================================================
//! Module: ads.rs
//! Role: Provider-agnostic rewarded-ad bridge that gates run revives. Decouples
//!       game logic from the concrete Appodeal SDK behind an `AdProvider` trait
//!       and a non-blocking `mpsc` event channel.
//! Architecture: System / Network Worker (command-queue JNI bridge on Android,
//!               auto-reward mock on desktop)
//! Dependencies: std::sync::{mpsc, Mutex, OnceLock}, std::collections::VecDeque
//! ==============================================================================

use std::collections::VecDeque;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};

/// Duration (seconds) of the simulated rewarded ad on desktop/debug builds.
/// `0.0` grants an instant auto-reward, keeping the desktop revive flow instant.
pub const SIMULATED_AD_SECONDS: f32 = 0.0;

// ── UI-Observable Ad Status ───────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdStatus {
    /// No ad flow active; REVIVE button shows "▶ REVIVE (X LEFT)".
    Idle,
    /// Ad being cached; REVIVE button shows "LOADING AD…".
    Loading,
    /// Ad on screen; world simulation suspended and BGM muted.
    Showing,
    /// No ad available after retry; REVIVE button shows "AD UNAVAILABLE — RETRY".
    Unavailable,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdEvent {
    RewardedCached,
    RewardedShown,
    RewardEarned,
    RewardedDismissedEarly,
    RewardedUnavailable,
}

/// Global sender populated once so JNI callbacks (any thread) can push events
/// into the `AdManager`'s channel.
static EVENT_TX: OnceLock<Sender<AdEvent>> = OnceLock::new();

fn emit(event: AdEvent) {
    if let Some(tx) = EVENT_TX.get() {
        let _ = tx.send(event);
    }
}

// ── Rust -> Java Command Queue (Android) ──────────────────────────────────────
// `AdManager` (Java) polls `takeCommand()` every ~100 ms and executes the SDK
// call on the main thread. This avoids Rust->Java JNI upcalls entirely.

const CMD_NONE: u8 = 0;

#[cfg(target_os = "android")]
const CMD_CACHE: u8 = 1;
#[cfg(target_os = "android")]
const CMD_SHOW: u8 = 2;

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

// ── Ad Provider Abstraction ───────────────────────────────────────────────────

pub trait AdProvider {
    fn cache_rewarded(&self);
    fn show_rewarded(&self);
}

#[cfg(target_os = "android")]
#[derive(Clone, Copy)]
struct AndroidAdProvider;

#[cfg(target_os = "android")]
impl AdProvider for AndroidAdProvider {
    fn cache_rewarded(&self) {
        queue_cmd(CMD_CACHE);
    }

    fn show_rewarded(&self) {
        queue_cmd(CMD_SHOW);
    }
}

#[cfg(not(target_os = "android"))]
#[derive(Clone, Copy)]
struct MockAdProvider;

#[cfg(not(target_os = "android"))]
impl AdProvider for MockAdProvider {
    fn cache_rewarded(&self) {
        emit(AdEvent::RewardedCached);
    }

    fn show_rewarded(&self) {
        emit(AdEvent::RewardedShown);
        if SIMULATED_AD_SECONDS <= 0.0 {
            emit(AdEvent::RewardEarned);
        } else {
            let delay = std::time::Duration::from_secs_f32(SIMULATED_AD_SECONDS);
            std::thread::spawn(move || {
                std::thread::sleep(delay);
                emit(AdEvent::RewardEarned);
            });
        }
    }
}

#[cfg(target_os = "android")]
fn create_provider() -> Box<dyn AdProvider> {
    Box::new(AndroidAdProvider)
}

#[cfg(not(target_os = "android"))]
fn create_provider() -> Box<dyn AdProvider> {
    Box::new(MockAdProvider)
}

// ── Ad Manager (game-facing) ──────────────────────────────────────────────────

pub struct AdManager {
    rx_event: Receiver<AdEvent>,
    pub status: AdStatus,
    provider: Box<dyn AdProvider>,
}

impl AdManager {
    pub fn new() -> Self {
        let (tx, rx_event) = channel::<AdEvent>();
        let _ = EVENT_TX.set(tx);

        Self {
            rx_event,
            status: AdStatus::Idle,
            provider: create_provider(),
        }
    }

    /// Prefetch a rewarded ad (called when the run ends with revives remaining).
    pub fn cache_rewarded(&mut self) {
        self.provider.cache_rewarded();
    }

    /// Request a rewarded ad. No-op if an ad is already loading/showing.
    pub fn show_rewarded(&mut self) {
        if self.status == AdStatus::Loading || self.status == AdStatus::Showing {
            return;
        }
        self.status = AdStatus::Loading;
        self.provider.show_rewarded();
    }

    /// Reset to idle (called when a new run starts).
    pub fn reset(&mut self) {
        self.status = AdStatus::Idle;
    }

    /// Drain pending ad events; returns the last event the game must react to.
    pub fn update(&mut self) -> Option<AdEvent> {
        let mut reacted = None;
        while let Ok(event) = self.rx_event.try_recv() {
            match event {
                AdEvent::RewardedCached => { /* informational; status unchanged */ }
                AdEvent::RewardedShown => {
                    self.status = AdStatus::Showing;
                    reacted = Some(event);
                }
                AdEvent::RewardEarned => {
                    self.status = AdStatus::Idle;
                    reacted = Some(event);
                }
                AdEvent::RewardedDismissedEarly => {
                    self.status = AdStatus::Idle;
                    reacted = Some(event);
                }
                AdEvent::RewardedUnavailable => {
                    // Only meaningful when we actually attempted to show an ad;
                    // a prefetch failure while idle is ignored.
                    if self.status == AdStatus::Loading {
                        self.status = AdStatus::Unavailable;
                        reacted = Some(event);
                    }
                }
            }
        }
        reacted
    }
}

// ── JNI Entrypoints (Java -> Rust) ────────────────────────────────────────────
// Implemented as plain `extern "C"` symbols; harmless (unused) on desktop, but
// compiled everywhere so `cargo check` validates them on any target.

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_chikuapps_game_flappygun_AdNative_takeCommand(
    _env: *mut std::os::raw::c_void,
    _class: *mut std::os::raw::c_void,
) -> i32 {
    if let Ok(mut q) = cmd_queue().lock() {
        q.pop_front().map(|c| c as i32).unwrap_or(CMD_NONE as i32)
    } else {
        CMD_NONE as i32
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_chikuapps_game_flappygun_AdNative_onRewardCached(
    _env: *mut std::os::raw::c_void,
    _class: *mut std::os::raw::c_void,
) {
    emit(AdEvent::RewardedCached);
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_chikuapps_game_flappygun_AdNative_onRewardShown(
    _env: *mut std::os::raw::c_void,
    _class: *mut std::os::raw::c_void,
) {
    emit(AdEvent::RewardedShown);
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_chikuapps_game_flappygun_AdNative_onRewardEarned(
    _env: *mut std::os::raw::c_void,
    _class: *mut std::os::raw::c_void,
) {
    emit(AdEvent::RewardEarned);
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_chikuapps_game_flappygun_AdNative_onRewardDismissedEarly(
    _env: *mut std::os::raw::c_void,
    _class: *mut std::os::raw::c_void,
) {
    emit(AdEvent::RewardedDismissedEarly);
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_chikuapps_game_flappygun_AdNative_onRewardUnavailable(
    _env: *mut std::os::raw::c_void,
    _class: *mut std::os::raw::c_void,
) {
    emit(AdEvent::RewardedUnavailable);
}
