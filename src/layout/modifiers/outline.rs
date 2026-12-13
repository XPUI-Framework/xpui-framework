//! `.border(width)`: an outline over a view's bounds, or, on a view that
//! draws an outline of its own, that outline at `width`; and
//! `.border_edges(edges, width)`: lines on some edges, always added.
//!
//! A border offers its width while its child draws. The first outline of
//! its own reached claims it and draws at it. A view that moves or resizes
//! its child (a stack, a padding, a frame) ends the offer, so a border only
//! restyles the outline at its own bounds. With no border anywhere, the
//! offer is only ever stored as "none", its initial value: the reads fold.

use crate::geometry::{Edges, Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::view::{Interactions, Node, Stacking, View};

/// No border offered.
const NONE: i32 = -1;

/// A view outlined `width` pixels wide over its bounds, or its own outline
/// restyled to `width`; made by [`border`](crate::Modifiers::border).
pub struct Bordered<V> {
    child: V,
    width: i32,
}

impl<V> Bordered<V> {
    pub(crate) fn new(child: V, width: i32) -> Self {
        Bordered {
            child,
            width: width.max(0),
        }
    }
}

/// A view with a line `width` pixels wide inside each of `edges`; made by
/// [`border_edges`](crate::Modifiers::border_edges).
pub struct EdgeBordered<V> {
    child: V,
    edges: Edges,
    width: i32,
}

impl<V> EdgeBordered<V> {
    pub(crate) fn new(child: V, edges: Edges, width: i32) -> Self {
        EdgeBordered {
            child,
            edges,
            width: width.max(0),
        }
    }
}

/// A line `width` wide inside each of `edges` of `bounds`, in ink.
#[inline(never)]
fn rules(bounds: Rect, edges: Edges, width: i32) {
    let (x, y) = (bounds.x(), bounds.y());
    let (across, down) = (bounds.width(), bounds.height());
    let lines = [
        (Edges::TOP, Rect::new(x, y, across, width)),
        (Edges::BOTTOM, Rect::new(x, y + down - width, across, width)),
        (Edges::LEADING, Rect::new(x, y, width, down)),
        (
            Edges::TRAILING,
            Rect::new(x + across - width, y, width, down),
        ),
    ];
    for (edge, line) in lines {
        if edges.contains(edge) && width > 0 && !bounds.size.is_empty() {
            Renderer::fill_rect(line, true);
        }
    }
}

/// The width an outline of its own draws at: the border offered round it,
/// claimed so no other takes it, or `own`.
pub(crate) fn claim(own: i32) -> i32 {
    match slot::offered() {
        NONE => own,
        width => {
            slot::offer(NONE);
            slot::set_claimed(true);
            width
        }
    }
}

/// The width an outline of its own draws at: `own`, or the border offered
/// round it, which it claims; none for a border of 0.
pub(crate) fn own(own: i32) -> Option<i32> {
    match slot::offered() {
        NONE => Some(own),
        width => {
            slot::offer(NONE);
            slot::set_claimed(true);
            (width > 0).then_some(width)
        }
    }
}

/// A view that moves or resizes what it draws: no border reaches past it.
pub(crate) fn end() {
    slot::offer(NONE);
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Bordered<V> {}
impl<V: Node<M>, M> Node<M> for Bordered<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        slot::offer(self.width);
        slot::set_claimed(false);
        self.child.render(origin);
        slot::offer(NONE);
        if !slot::claimed() && self.width > 0 {
            let bounds = Rect {
                origin,
                size: self.child.size(),
            };
            Renderer::stroke_shape(bounds, Shape::Rect, self.width, Ink::Black);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for Bordered<V> {
    crate::view::primitive!(M);
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for EdgeBordered<V> {}
impl<V: Node<M>, M> Node<M> for EdgeBordered<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
        rules(
            Rect {
                origin,
                size: self.child.size(),
            },
            self.edges,
            self.width,
        );
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

impl<V: Node<M>, M> View<M> for EdgeBordered<V> {
    crate::view::primitive!(M);
}

#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod slot {
    use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};

    static OFFERED: AtomicI32 = AtomicI32::new(super::NONE);
    static CLAIMED: AtomicBool = AtomicBool::new(false);

    pub(super) fn offer(width: i32) {
        OFFERED.store(width, Ordering::Relaxed);
    }

    pub(super) fn offered() -> i32 {
        OFFERED.load(Ordering::Relaxed)
    }

    pub(super) fn set_claimed(claimed: bool) {
        CLAIMED.store(claimed, Ordering::Relaxed);
    }

    pub(super) fn claimed() -> bool {
        CLAIMED.load(Ordering::Relaxed)
    }
}

// One per test thread, so tests that draw at once do not share it.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod slot {
    use core::cell::Cell;

    thread_local! {
        static OFFERED: Cell<i32> = const { Cell::new(super::NONE) };
        static CLAIMED: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn offer(width: i32) {
        OFFERED.with(|cell| cell.set(width));
    }

    pub(super) fn offered() -> i32 {
        OFFERED.with(Cell::get)
    }

    pub(super) fn set_claimed(claimed: bool) {
        CLAIMED.with(|cell| cell.set(claimed));
    }

    pub(super) fn claimed() -> bool {
        CLAIMED.with(Cell::get)
    }
}

#[cfg(test)]
mod tests;
