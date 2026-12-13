//! Whether the view being measured is inside a scroll view's content: a lazy
//! stack there builds only the rows in sight; anywhere else, all of them.
//!
//! The scroll view says so around measuring its content, so nothing is read
//! back but by a lazy stack, and an app with none links no load: every store
//! folds away.

/// A scroll view measures its content.
pub(crate) fn enter() {
    slot::set(true);
}

/// The scroll view is done measuring.
pub(crate) fn leave() {
    slot::set(false);
}

/// Whether a scroll view is measuring its content.
pub(crate) fn get() -> bool {
    slot::get()
}

#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod slot {
    use core::sync::atomic::{AtomicBool, Ordering};

    static INSIDE: AtomicBool = AtomicBool::new(false);

    pub(super) fn set(inside: bool) {
        INSIDE.store(inside, Ordering::Relaxed);
    }

    pub(super) fn get() -> bool {
        INSIDE.load(Ordering::Relaxed)
    }
}

// One per test thread, so tests that lay out at once do not share it.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod slot {
    use core::cell::Cell;

    thread_local! {
        static INSIDE: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn set(inside: bool) {
        INSIDE.with(|cell| cell.set(inside));
    }

    pub(super) fn get() -> bool {
        INSIDE.with(Cell::get)
    }
}
