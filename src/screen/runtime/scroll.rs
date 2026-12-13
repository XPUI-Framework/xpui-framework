//! Following focus through a scrolling view, scrolling by key when focus
//! cannot move, and a page at a time by swipe.
//!
//! Reached only through [`Scrolls`], which only
//! [`Interactions::set_viewport`] stores, so an app with nothing that scrolls
//! links none of it. The functions are handed the table, never the runtime: a
//! runtime passed through a function pointer can no longer be told which
//! screen it drives.

use crate::host::{Theme, ThemeMetric};
use crate::layout::RING_REACH;
use crate::view::Interactions;

/// How the runtime scrolls a screen whose tree published a viewport.
pub(crate) struct Scrolls<M> {
    /// The offset that brings the control at `focus` fully into view, from
    /// `scroll`, or `None` when it would stay.
    pub(crate) settle: fn(&Interactions<M>, usize, i32) -> Option<i32>,
    /// The offset a [`Step`] from `scroll`, in `delta`'s direction, or `None`
    /// when it would stay.
    pub(crate) by: fn(&Interactions<M>, i32, isize, Step) -> Option<i32>,
}

/// How far [`Scrolls::by`] moves.
#[derive(Copy, Clone)]
pub(crate) enum Step {
    /// Half the view: a key, where focus cannot move.
    Half,
    /// The view less a list row: a swipe.
    Page,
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

/// The minimum scroll that brings the focused interaction fully into view,
/// with the reach of the ring round it.
///
/// Minimum rather than centring: on a panel that repaints whole and takes a
/// second or more, the less that shifts under the eye the better. Mid-list
/// the clip is the viewport itself, so a ring brought only as far as its
/// control would be cut by the edge.
fn settle<M>(interactions: &Interactions<M>, focus: usize, scroll: i32) -> Option<i32> {
    // A control outside the view never comes into it by scrolling: a
    // footer's button, focused, leaves the list where it is.
    if !interactions.scrolls_with(focus) {
        return None;
    }
    let (viewport, content_height) = interactions.viewport()?;
    let focused = interactions.focused_rect(focus)?;
    let (top, bottom) = (focused.y() - RING_REACH, focused.bottom() + RING_REACH);

    let last = interactions.focusable_count().saturating_sub(1);
    let mut next = scroll;

    if bottom > viewport.bottom() {
        next += bottom - viewport.bottom();
    }
    if top < viewport.y() {
        next -= viewport.y() - top;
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
///
/// A swipe turns a page: the view less one list row
/// ([`ThemeMetric::ListRowHeight`]), so the row the edge cut, or the line
/// last read, shows again at the other edge. Never less than the keys' half.
fn by<M>(interactions: &Interactions<M>, scroll: i32, delta: isize, step: Step) -> Option<i32> {
    let (viewport, content_height) = interactions.viewport()?;

    // Content that fits has nowhere to go: the clamp holds it at 0.
    let furthest = (content_height - viewport.size.height).max(0);
    let half = (viewport.size.height / 2).max(1);
    let step = match step {
        Step::Half => half,
        Step::Page => (viewport.size.height - Theme::metric(ThemeMetric::ListRowHeight)).max(half),
    };
    let next = (scroll + delta as i32 * step).clamp(0, furthest);
    (next != scroll).then_some(next)
}
