//! Where the way back is, told to the host: a pushed screen's bar draws its
//! arrow and title as one target, and a host that reads taps while the app
//! cannot, as while a call blocks, takes a tap there as Back
//! ([`InputSource::back_button`](super::InputSource::back_button)).
//!
//! Each screen that paints starts with none; the bar notes where it drew one.
//! When the frame has painted, the host is told what its top screen keeps,
//! if that is not what it was told before: a rect, or an empty one. The
//! screen under an overlay paints first and tells nothing, so a frame tells
//! the host once at most, however many screens it paints.
//! An app that never pushes a screen links none of the telling: the bar
//! reaches [`drawn`] and [`painted`] through what links the arrow. Nor does
//! one built without the `touch` feature, which reads no taps.

// Without `touch`, nothing is told: what keeps the rects is left unread.
#![cfg_attr(not(feature = "touch"), allow(dead_code))]

use crate::geometry::Rect;

/// A screen begins to paint: it has drawn no way back yet.
pub(crate) fn painting() {
    state::set_drawn(Rect::default());
}

/// The bar drew the way back, a finger reaching it across `area`.
pub(crate) fn drawn(area: Rect) {
    #[cfg(feature = "touch")]
    state::set_drawn(area);
    #[cfg(not(feature = "touch"))]
    let _ = area;
}

/// A screen has painted: tells the host where it keeps the way back, or
/// that it keeps none, unless that is what the host was told last.
pub(crate) fn painted() {
    #[cfg(feature = "touch")]
    {
        let drawn = state::drawn();
        if drawn != state::told() {
            state::set_told(drawn);
            super::Input::back_button(drawn);
        }
    }
}

/// Forgets what was drawn and told, for a test starting afresh.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn clear() {
    state::set_drawn(Rect::default());
    state::set_told(Rect::default());
}

/// Atomics on a device, which has one thread and one panel. Load and store
/// only: see `NEEDS_PAINT` in `host::chrome`. A rect is two words, its
/// corner and its size, each two 16-bit halves.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod state {
    use core::sync::atomic::{AtomicU32, Ordering};

    use crate::geometry::Rect;

    /// Where the screen painting drew the way back.
    static DRAWN: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
    /// Where the host was told it is last.
    static TOLD: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

    fn pack(high: i32, low: i32) -> u32 {
        (high as u32) << 16 | (low as u32 & 0xffff)
    }

    fn halves(word: &AtomicU32) -> (i32, i32) {
        let word = word.load(Ordering::Relaxed);
        (i32::from((word >> 16) as i16), i32::from(word as i16))
    }

    fn load(rect: &[AtomicU32; 2]) -> Rect {
        let (x, y) = halves(&rect[0]);
        let (width, height) = halves(&rect[1]);
        Rect::new(x, y, width, height)
    }

    fn store(into: &[AtomicU32; 2], rect: Rect) {
        into[0].store(pack(rect.x(), rect.y()), Ordering::Relaxed);
        into[1].store(pack(rect.width(), rect.height()), Ordering::Relaxed);
    }

    pub(super) fn drawn() -> Rect {
        load(&DRAWN)
    }

    pub(super) fn set_drawn(rect: Rect) {
        store(&DRAWN, rect);
    }

    pub(super) fn told() -> Rect {
        load(&TOLD)
    }

    pub(super) fn set_told(rect: Rect) {
        store(&TOLD, rect);
    }
}

/// **Thread-local under test**, as the value mode is: a test binary runs its
/// cases on parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod state {
    use core::cell::Cell;

    use crate::geometry::{Point, Rect, Size};

    const NONE: Rect = Rect {
        origin: Point::ORIGIN,
        size: Size::ZERO,
    };

    thread_local! {
        static DRAWN: Cell<Rect> = const { Cell::new(NONE) };
        static TOLD: Cell<Rect> = const { Cell::new(NONE) };
    }

    pub(super) fn drawn() -> Rect {
        DRAWN.with(Cell::get)
    }

    pub(super) fn set_drawn(rect: Rect) {
        DRAWN.with(|cell| cell.set(rect));
    }

    pub(super) fn told() -> Rect {
        TOLD.with(Cell::get)
    }

    pub(super) fn set_told(rect: Rect) {
        TOLD.with(|cell| cell.set(rect));
    }
}

#[cfg(test)]
mod tests;
