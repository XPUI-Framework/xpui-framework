//! Following focus through a scrolling view, and scrolling by key when focus
//! cannot move.
//!
//! Reached only through [`Scrolls`], which only
//! [`Interactions::set_viewport`] stores, so an app with nothing that scrolls
//! links none of it. The functions are handed the table, never the runtime: a
//! runtime passed through a function pointer can no longer be told which
//! screen it drives.

use crate::view::Interactions;

/// How the runtime scrolls a screen whose tree published a viewport.
pub(crate) struct Scrolls<M> {
    /// The offset that brings the control at `focus` fully into view, from
    /// `scroll`, or `None` when it would stay.
    pub(crate) settle: fn(&Interactions<M>, usize, i32) -> Option<i32>,
    /// The offset half a viewport from `scroll`, in `delta`'s direction, or
    /// `None` when it would stay.
    pub(crate) by: fn(&Interactions<M>, i32, isize) -> Option<i32>,
}

impl<M> Scrolls<M> {
    /// The runtime's scrolling.
    pub(crate) fn new() -> Self {
        Scrolls { settle, by }
    }
}

impl<M> Clone for Scrolls<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for Scrolls<M> {}

/// The minimum scroll that brings the focused interaction fully into view.
///
/// Minimum rather than centring: on a panel that repaints whole and takes a
/// second or more, the less that shifts under the eye the better.
fn settle<M>(interactions: &Interactions<M>, focus: usize, scroll: i32) -> Option<i32> {
    let (viewport, content_height) = interactions.viewport()?;
    let focused = interactions.focused_rect(focus)?;

    let last = interactions.focusable_count().saturating_sub(1);
    let mut next = scroll;

    if focused.bottom() > viewport.bottom() {
        next += focused.bottom() - viewport.bottom();
    }
    if focused.origin.y < viewport.origin.y {
        next -= viewport.origin.y - focused.origin.y;
    }

    // Scrolling the bare minimum leaves whatever sits above the first
    // control — a section title, typically — stranded off the top edge, with
    // nothing focusable up there to scroll back to. The ends are special:
    // reaching the first control means the top of the content, and the last
    // means the bottom.
    if focus == 0 {
        next = 0;
    } else if focus == last {
        next = content_height - viewport.size.height;
    }

    let next = next.clamp(0, (content_height - viewport.size.height).max(0));
    (next != scroll).then_some(next)
}

/// Scrolls when moving the focus could not.
///
/// Scrolling is normally a side effect of keeping the focused control
/// visible, which works until a screen has nothing focusable on it — a page
/// of text, say. On a device with a touchscreen you would swipe; on one with
/// only buttons there is no other way to reach the rest, so the buttons have
/// to do it.
///
/// Half a viewport per press: a whole one loses the line you were reading,
/// and a single line takes forever on a panel that refreshes in a second.
fn by<M>(interactions: &Interactions<M>, scroll: i32, delta: isize) -> Option<i32> {
    let (viewport, content_height) = interactions.viewport()?;

    // Content that fits has nowhere to go: the clamp holds it at 0.
    let furthest = (content_height - viewport.size.height).max(0);
    let step = (viewport.size.height / 2).max(1);
    let next = (scroll + delta as i32 * step).clamp(0, furthest);
    (next != scroll).then_some(next)
}
