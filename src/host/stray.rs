//! A tap that landed on nothing, for the views that asked to hear of one.
//!
//! Each walk of a screen's tree starts with nobody asking; a view that wants
//! to hear of such a tap asks during it. The runtime notes the tap only when
//! the walk it resolved the tap against asked, and the next input that does
//! something clears it. So a screen that never asks, the one a watching
//! screen pushed included, is never repainted for one.
//!
//! Kept here, not in the runtime, so an app whose views never ask carries
//! none of it: the flags are atomics only a watching view sets, which the
//! compiler otherwise reads as "nobody asked" and drops the rest.

use super::request_update;

/// A walk starts: nobody has asked yet.
pub(crate) fn begin_walk() {
    flags::set_asked(false);
}

/// A view in this walk asks to hear of a tap on nothing.
pub(crate) fn watch() {
    flags::set_asked(true);
}

/// Whether the last input was a tap on nothing that was noted.
pub(crate) fn noted() -> bool {
    flags::noted()
}

/// A tap landed on nothing: noted, with a repaint, when the walk it was
/// resolved against asked and none is noted already.
pub(crate) fn note() {
    if flags::asked() && !flags::noted() {
        flags::set_noted(true);
        request_update();
    }
}

/// An input did something: a noted tap is over, and what it showed goes at
/// the repaint this asks for.
pub(crate) fn settle() {
    if flags::noted() {
        flags::set_noted(false);
        request_update();
    }
}

/// Whether the last walk asked, for a test.
#[cfg(test)]
pub(crate) fn watched() -> bool {
    flags::asked()
}

/// Forgets every watcher and tap, for a test starting afresh.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn clear() {
    flags::set_asked(false);
    flags::set_noted(false);
}

/// Two atomics on a device, which has one thread and one panel.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod flags {
    use core::sync::atomic::{AtomicBool, Ordering};

    static ASKED: AtomicBool = AtomicBool::new(false);
    static NOTED: AtomicBool = AtomicBool::new(false);

    pub(super) fn asked() -> bool {
        ASKED.load(Ordering::Relaxed)
    }

    pub(super) fn set_asked(asked: bool) {
        ASKED.store(asked, Ordering::Relaxed);
    }

    pub(super) fn noted() -> bool {
        NOTED.load(Ordering::Relaxed)
    }

    pub(super) fn set_noted(noted: bool) {
        NOTED.store(noted, Ordering::Relaxed);
    }
}

/// **Thread-local under test**, as the value mode is: a test binary runs its
/// cases in parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod flags {
    use core::cell::Cell;

    thread_local! {
        static ASKED: Cell<bool> = const { Cell::new(false) };
        static NOTED: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn asked() -> bool {
        ASKED.with(Cell::get)
    }

    pub(super) fn set_asked(asked: bool) {
        ASKED.with(|flag| flag.set(asked));
    }

    pub(super) fn noted() -> bool {
        NOTED.with(Cell::get)
    }

    pub(super) fn set_noted(noted: bool) {
        NOTED.with(|flag| flag.set(noted));
    }
}
