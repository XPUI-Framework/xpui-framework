//! How wide a line is drawn in part of a screen: the nearest
//! [`line_width`](crate::Modifiers::line_width) round it, else the theme's
//! [`Stroke`](crate::host::ThemeMetric::Stroke).
//!
//! The width in force lives in an atomic only [`Stroked`] writes, set while
//! it draws its child and put back after, as the selection style is. An app
//! that never sets one never writes it, so its reads fold to the theme's.

use crate::geometry::{Point, Size};
use crate::host::{Theme, ThemeMetric};
use crate::view::{Interactions, Node, Stacking, View};

/// A view whose lines are drawn `width` pixels wide where they set no width
/// of their own; made by [`line_width`](crate::Modifiers::line_width).
pub struct Stroked<V> {
    child: V,
    width: i32,
}

impl<V> Stroked<V> {
    pub(crate) fn new(child: V, width: i32) -> Self {
        Stroked {
            child,
            width: width.max(0),
        }
    }
}

/// The width a line draws at: `own` where it set one, else the nearest
/// `stroke` round it, else the theme's. 0 is a hairline: every host draws a
/// line of width 0 or 1 one pixel wide.
#[inline(always)]
pub(crate) fn line_width(own: i32) -> i32 {
    match (own, slot::get()) {
        (0, 0) => Theme::metric(ThemeMetric::Stroke),
        (0, in_force) => in_force,
        (own, _) => own,
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Stroked<V> {}
impl<V: Node<M>, M> Node<M> for Stroked<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        let outer = slot::get();
        slot::set(self.width);
        self.child.render(origin);
        slot::set(outer);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for Stroked<V> {
    crate::view::primitive!(M);
}

#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod slot {
    use core::sync::atomic::{AtomicI32, Ordering};

    static WIDTH: AtomicI32 = AtomicI32::new(0);

    pub(super) fn set(width: i32) {
        WIDTH.store(width, Ordering::Relaxed);
    }

    pub(super) fn get() -> i32 {
        WIDTH.load(Ordering::Relaxed)
    }
}

// One per test thread, so tests that draw at once do not share it.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod slot {
    use core::cell::Cell;

    thread_local! {
        static WIDTH: Cell<i32> = const { Cell::new(0) };
    }

    pub(super) fn set(width: i32) {
        WIDTH.with(|cell| cell.set(width));
    }

    pub(super) fn get() -> i32 {
        WIDTH.with(Cell::get)
    }
}

#[cfg(test)]
mod tests;
