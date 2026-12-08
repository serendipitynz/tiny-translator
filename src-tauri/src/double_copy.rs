//! 2 回コピーでの翻訳 (doc-1 §6.5, TASK-41): copying twice in quick succession in any app — Cmd+C
//! pressed twice on macOS, Ctrl+C on Windows — brings the window up to translate what was copied.
//!
//! Only the clipboard's change counter is watched, never the keyboard, so no permission is asked
//! for; reading the counter does not read the clipboard, so macOS does not ask the user either. The
//! clipboard itself is read only once a double copy completes. Both systems are polled: Windows'
//! change notification would need a window of its own and its message loop, for a counter that
//! polling reads as well.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// Longest time from the first copy to the second.
pub const WITHIN: Duration = Duration::from_millis(500);

/// Changes this close to the one before belong to the same copy: some apps write the clipboard
/// more than once for one copy.
pub const BURST: Duration = Duration::from_millis(60);

/// Shorter than [`BURST`], so the polls that see one copy's writes merge into it.
const POLL: Duration = Duration::from_millis(40);

/// Tells double copies apart from other clipboard changes.
#[derive(Debug, Default)]
pub struct Detector {
    state: State,
}

#[derive(Debug, Default)]
enum State {
    #[default]
    Idle,
    /// One copy, which first changed the clipboard at `started` and last at `last`.
    Copied { started: Instant, last: Instant },
    /// A double copy completed, last changing the clipboard at `last`. The next copy is a first
    /// one, so a third copy does not translate again.
    Fired { last: Instant },
}

impl Detector {
    /// Records a clipboard change at `at`; whether it completes a double copy.
    pub fn change(&mut self, at: Instant) -> bool {
        match &mut self.state {
            State::Copied { last, .. } | State::Fired { last }
                if at.saturating_duration_since(*last) < BURST =>
            {
                *last = at;
                false
            }
            State::Copied { started, .. } if at.saturating_duration_since(*started) <= WITHIN => {
                self.state = State::Fired { last: at };
                true
            }
            _ => {
                self.state = State::Copied {
                    started: at,
                    last: at,
                };
                false
            }
        }
    }
}

/// One watcher's view of the change counter between polls.
struct Polls {
    seen: i64,
    detector: Detector,
}

impl Polls {
    /// Whether the counter standing at `count` at `at` completes a double copy. A change to `own`,
    /// the counter after the app's own last write, is not a copy; nor is one made while
    /// `app_in_front`, where the user copies within the app itself.
    fn poll(
        &mut self,
        count: i64,
        own: Option<i64>,
        app_in_front: impl FnOnce() -> bool,
        at: Instant,
    ) -> bool {
        if count == self.seen {
            return false;
        }
        self.seen = count;
        if own == Some(count) || app_in_front() {
            return false;
        }
        self.detector.change(at)
    }
}

/// Watches the clipboard while 2 回コピーでの翻訳 is on, and keeps the app's own writes from
/// counting as copies.
#[derive(Default)]
pub struct Watch {
    /// The counter right after the app's own last write. Held while the app writes, so a poll never
    /// sees a write half done.
    own: Mutex<Option<i64>>,
    /// Set to stop the running watcher.
    running: Mutex<Option<Arc<AtomicBool>>>,
}

/// What a watcher asks of the app.
pub trait Host: Send + 'static {
    /// Whether the app's own window has the focus.
    fn app_in_front(&self) -> bool;
    /// Called on the watcher's thread when a double copy completes.
    fn double_copied(&self);
}

impl Watch {
    fn own(&self) -> MutexGuard<'_, Option<i64>> {
        self.own.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Writes the clipboard with `write` as the app's own write, which no watcher counts.
    pub fn write<T>(&self, write: impl FnOnce() -> T) -> T {
        let mut own = self.own();
        let written = write();
        *own = Some(change_count());
        written
    }

    /// Starts watching with `host` when `on` and nothing watches yet, and stops when not `on`.
    pub fn set(self: &Arc<Self>, on: bool, host: impl Host) {
        let mut running = self.running.lock().unwrap_or_else(|e| e.into_inner());
        if !on {
            if let Some(stop) = running.take() {
                stop.store(true, Ordering::Relaxed);
            }
            return;
        }
        if running.is_some() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let watch = Arc::clone(self);
        let spawned = thread::Builder::new()
            .name("double-copy".into())
            .spawn(move || watch.run(&stopped, &host));
        match spawned {
            Ok(_) => *running = Some(stop),
            Err(err) => eprintln!("could not watch the clipboard: {err}"),
        }
    }

    fn run(&self, stop: &AtomicBool, host: &impl Host) {
        let mut polls = Polls {
            seen: change_count(),
            detector: Detector::default(),
        };
        loop {
            thread::sleep(POLL);
            if stop.load(Ordering::Relaxed) {
                return;
            }
            // Let go before the host is asked: asking for the focus waits on the main thread,
            // where a `copy_text` may be waiting on this lock.
            let (count, own) = {
                let own = self.own();
                (change_count(), *own)
            };
            if polls.poll(count, own, || host.app_in_front(), Instant::now()) {
                host.double_copied();
            }
        }
    }
}

/// The clipboard's change counter. Reading it reads nothing of what the clipboard holds.
#[cfg(target_os = "macos")]
fn change_count() -> i64 {
    use objc2_app_kit::NSPasteboard;
    objc2::rc::autoreleasepool(|_| NSPasteboard::generalPasteboard().changeCount() as i64)
}

#[cfg(target_os = "windows")]
fn change_count() -> i64 {
    // Declared here rather than through the `windows` crate: one function of user32, which the app
    // links already, is not worth a crate.
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetClipboardSequenceNumber() -> u32;
    }
    // SAFETY: takes nothing and only reads the window station's counter.
    i64::from(unsafe { GetClipboardSequenceNumber() })
}

/// No clipboard is watched elsewhere: the counter never changes.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn change_count() -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn two_copies_in_quick_succession_are_a_double_copy() {
        let start = Instant::now();
        let mut detector = Detector::default();
        assert!(!detector.change(start));
        assert!(detector.change(start + ms(250)));
    }

    #[test]
    fn the_second_copy_counts_up_to_the_limit_and_not_past_it() {
        let start = Instant::now();
        let mut detector = Detector::default();
        assert!(!detector.change(start));
        assert!(detector.change(start + WITHIN));

        let mut detector = Detector::default();
        assert!(!detector.change(start));
        assert!(!detector.change(start + WITHIN + ms(1)));
    }

    #[test]
    fn a_late_second_copy_is_a_first_copy_itself() {
        let start = Instant::now();
        let mut detector = Detector::default();
        assert!(!detector.change(start));
        assert!(!detector.change(start + ms(900)));
        assert!(detector.change(start + ms(1100)));
    }

    #[test]
    fn one_copy_is_not_a_double_copy() {
        let mut detector = Detector::default();
        assert!(!detector.change(Instant::now()));
    }

    #[test]
    fn the_writes_of_one_copy_count_once() {
        let start = Instant::now();
        let mut detector = Detector::default();
        assert!(!detector.change(start));
        assert!(!detector.change(start + ms(10)));
        assert!(!detector.change(start + ms(50)));
        assert!(!detector.change(start + ms(100)));
        assert!(detector.change(start + ms(400)));
        // The second copy's own extra write starts no copy.
        assert!(!detector.change(start + ms(420)));
        assert!(!detector.change(start + ms(470)));
    }

    #[test]
    fn writes_kept_up_past_the_limit_are_still_one_copy() {
        let start = Instant::now();
        let mut detector = Detector::default();
        for step in 0..12 {
            assert!(!detector.change(start + ms(step * 50)));
        }
    }

    #[test]
    fn a_third_copy_starts_anew() {
        let start = Instant::now();
        let mut detector = Detector::default();
        assert!(!detector.change(start));
        assert!(detector.change(start + ms(200)));
        assert!(!detector.change(start + ms(400)));
        assert!(detector.change(start + ms(600)));
    }

    fn polls() -> Polls {
        Polls {
            seen: 7,
            detector: Detector::default(),
        }
    }

    #[test]
    fn an_unchanged_counter_is_no_copy() {
        let start = Instant::now();
        let mut polls = polls();
        assert!(!polls.poll(8, None, || false, start));
        assert!(!polls.poll(8, None, || false, start + ms(200)));
        assert!(polls.poll(9, None, || false, start + ms(240)));
    }

    #[test]
    fn the_apps_own_write_is_no_copy() {
        let start = Instant::now();
        let mut polls = polls();
        assert!(!polls.poll(8, Some(8), || false, start));
        assert!(!polls.poll(9, Some(8), || false, start + ms(200)));
        assert!(!polls.poll(10, Some(10), || false, start + ms(300)));
        assert!(polls.poll(11, Some(10), || false, start + ms(400)));
    }

    #[test]
    fn copies_made_in_the_app_are_no_copies() {
        let start = Instant::now();
        let mut polls = polls();
        assert!(!polls.poll(8, None, || true, start));
        assert!(!polls.poll(9, None, || true, start + ms(200)));
        assert!(!polls.poll(10, None, || false, start + ms(300)));
    }

    #[test]
    fn the_front_window_is_asked_only_on_a_change() {
        let mut polls = polls();
        assert!(!polls.poll(7, None, || panic!("asked"), Instant::now()));
    }
}
