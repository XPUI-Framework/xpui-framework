//! Whether the nearest stack round a view runs across (an `HStack`), so a
//! rule in it runs down.
//!
//! A stack says so before each child it measures, and says "none"
//! when it is done, so the stack round it, at its next child, says again:
//! nothing is read back. Only `Divider` reads it, so an app with none
//! stores to a flag nothing loads, and the stores fold away.

/// The stack measuring its next child runs across, or does not; and no
/// frame between it and the child has fixed a size yet.
pub(crate) fn enter(across: bool) {
    slot::set(across);
    crate::layout::fixed_axes::leave();
}

/// A stack is done: outside it, until the stack round it says again.
pub(crate) fn leave() {
    slot::set(false);
}

/// Whether the nearest stack runs across: false outside any stack.
pub(crate) fn get() -> bool {
    slot::get()
}

#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod slot {
    use core::sync::atomic::{AtomicBool, Ordering};

    static ACROSS: AtomicBool = AtomicBool::new(false);

    pub(super) fn set(across: bool) {
        ACROSS.store(across, Ordering::Relaxed);
    }

    pub(super) fn get() -> bool {
        ACROSS.load(Ordering::Relaxed)
    }
}

// One per test thread, so tests that lay out at once do not share it.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod slot {
    use core::cell::Cell;

    thread_local! {
        static ACROSS: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn set(across: bool) {
        ACROSS.with(|cell| cell.set(across));
    }

    pub(super) fn get() -> bool {
        ACROSS.with(Cell::get)
    }
}
