//! The network sign: a small ring at the end of a bar's title room while a
//! request the backend knows of runs, a dot on for each report it gets.
//!
//! The backend says when a request starts and ends, round a call that
//! blocks, and the bar reads it as it paints. No frame runs while a call blocks, so the sign is drawn at once
//! where the last bar painted kept room for it, and handed to the panel.
//! An app that never says so links none of the sign's drawing: the bar
//! draws it through what [`set_network_activity`] links.

use crate::geometry::Rect;
use crate::host::{Renderer, Theme, ThemeMetric};

/// Says whether the network is in use, so XPUI shows a small sign in the
/// bar while it is, as UIKit's network activity indicator.
///
/// `true` from idle draws the sign at once, where the bar on the panel keeps
/// room for it, and hands it to the panel: a call that blocks follows, and
/// no frame runs until it returns. It is drawn and refreshed once, however
/// many calls follow before the next paint, and not at all under a
/// [`Popup`](crate::Popup) on the panel, which already says what runs: on
/// e-paper the sign would cost a refresh of its own. `true` while in use is a report
/// of progress: the sign moves a step on at the next paint. `false` asks for
/// a paint without it.
///
/// A backend calls it round each request it makes; an app whose requests
/// do not go through one calls it itself.
///
/// ```rust
/// # xpui::testing::install();
/// xpui::host::set_network_activity(true);
/// // the request, which blocks
/// xpui::host::set_network_activity(false);
/// ```
pub fn set_network_activity(active: bool) {
    let now = state::activity();
    match (active, now) {
        (false, 0) => {}
        (false, _) => {
            state::set_activity(0);
            super::request_update();
        }
        (true, 0) => {
            state::set_activity(1);
            crate::screen::link_network_sign(draw);
            draw_now();
        }
        (true, _) => state::set_activity(now.wrapping_add(1).max(1)),
    }
}

/// The sign's step while the network is in use; `None` while it is not.
pub(crate) fn activity() -> Option<u32> {
    state::activity().checked_sub(1).map(u32::from)
}

/// A paint begins: it draws the sign itself, where its bar keeps room.
pub(crate) fn painting() {
    state::set_slot(i32::MIN);
    state::set_shown(false);
}

/// The sign's side: a toolbar glyph's, three fifths of the bar.
pub(crate) fn side() -> i32 {
    (Theme::metric(ThemeMetric::HeaderHeight) * 3 / 5) & !1
}

/// Where the bar just painted keeps the sign, its left edge `x` across: for
/// a call that blocks before the next paint.
pub(crate) fn keep(x: i32) {
    state::set_slot(x);
}

/// The square the sign fills, its left edge at `x`, centred down the band.
fn square(x: i32) -> Rect {
    let side = side();
    let band = Theme::metric(ThemeMetric::HeaderHeight);
    let top = Theme::metric(ThemeMetric::TopPadding) + (band - side) / 2;
    Rect::new(x, top, side, side)
}

/// Draws the sign at `x`, its ring `step` on.
pub(crate) fn draw(x: i32, step: u32) {
    let square = square(x);
    crate::describe!("progress", square, "Network", "value" => "none");
    crate::widgets::Ring::draw(square, step);
}

/// Draws the sign on the panel now, on paper over what the last bar drew
/// there, unless it is on the panel already, no bar was painted, or a popup
/// is up. Out of line: its frame is gone before the call that blocks.
#[inline(never)]
fn draw_now() {
    let x = state::slot();
    if x == i32::MIN || state::shown() || crate::widgets::popup::is_up() {
        return;
    }
    Renderer::fill_rect(square(x), false);
    draw(x, 0);
    state::set_shown(true);
    Renderer::refresh();
}

/// Forgets the network's state, for a test starting afresh.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn clear() {
    state::set_activity(0);
    painting();
}

/// Atomics on a device, which has one thread and one panel. Load and store
/// only: see `NEEDS_PAINT` in `host::chrome`.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod state {
    use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, Ordering};

    /// 0 while nothing runs; else one more than the sign's step.
    static ACTIVITY: AtomicU8 = AtomicU8::new(0);
    /// Where the last bar keeps the sign; `i32::MIN` for none.
    static SLOT: AtomicI32 = AtomicI32::new(i32::MIN);
    /// The sign is on the panel, drawn before a call that blocks.
    static SHOWN: AtomicBool = AtomicBool::new(false);

    pub(super) fn activity() -> u8 {
        ACTIVITY.load(Ordering::Relaxed)
    }

    pub(super) fn set_activity(activity: u8) {
        ACTIVITY.store(activity, Ordering::Relaxed);
    }

    pub(super) fn slot() -> i32 {
        SLOT.load(Ordering::Relaxed)
    }

    pub(super) fn set_slot(slot: i32) {
        SLOT.store(slot, Ordering::Relaxed);
    }

    pub(super) fn shown() -> bool {
        SHOWN.load(Ordering::Relaxed)
    }

    pub(super) fn set_shown(shown: bool) {
        SHOWN.store(shown, Ordering::Relaxed);
    }
}

/// **Thread-local under test**, as the value mode is: a test binary runs its
/// cases on parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod state {
    use core::cell::Cell;

    thread_local! {
        static ACTIVITY: Cell<u8> = const { Cell::new(0) };
        static SLOT: Cell<i32> = const { Cell::new(i32::MIN) };
        static SHOWN: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn activity() -> u8 {
        ACTIVITY.with(Cell::get)
    }

    pub(super) fn set_activity(activity: u8) {
        ACTIVITY.with(|cell| cell.set(activity));
    }

    pub(super) fn slot() -> i32 {
        SLOT.with(Cell::get)
    }

    pub(super) fn set_slot(slot: i32) {
        SLOT.with(|cell| cell.set(slot));
    }

    pub(super) fn shown() -> bool {
        SHOWN.with(Cell::get)
    }

    pub(super) fn set_shown(shown: bool) {
        SHOWN.with(|cell| cell.set(shown));
    }
}

#[cfg(test)]
mod tests;
