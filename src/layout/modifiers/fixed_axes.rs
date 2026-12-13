//! Which axes the nearest frame round a view fixes, while it measures: what
//! a `Divider` takes its thickness from.
//!
//! A frame stores its fixed axes before it measures its child and "none"
//! after, and a stack stores "none" before each child, so nothing is read
//! back: only `Divider` loads it, and an app with none links no load, so
//! every store folds away.

/// The frame fixes the height.
pub(crate) const HEIGHT: u8 = 1;
/// The frame fixes the width.
pub(crate) const WIDTH: u8 = 2;

/// A frame fixing `axes` measures its child.
pub(crate) fn enter(axes: u8) {
    slot::set(axes);
}

/// No frame round the view being measured fixes a size.
pub(crate) fn leave() {
    slot::set(0);
}

/// The axes the nearest frame fixes.
pub(crate) fn get() -> u8 {
    slot::get()
}

#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod slot {
    use core::sync::atomic::{AtomicU8, Ordering};

    static AXES: AtomicU8 = AtomicU8::new(0);

    pub(super) fn set(axes: u8) {
        AXES.store(axes, Ordering::Relaxed);
    }

    pub(super) fn get() -> u8 {
        AXES.load(Ordering::Relaxed)
    }
}

// One per test thread, so tests that lay out at once do not share it.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod slot {
    use core::cell::Cell;

    thread_local! {
        static AXES: Cell<u8> = const { Cell::new(0) };
    }

    pub(super) fn set(axes: u8) {
        AXES.with(|cell| cell.set(axes));
    }

    pub(super) fn get() -> u8 {
        AXES.with(Cell::get)
    }
}
