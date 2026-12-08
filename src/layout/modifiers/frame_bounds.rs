//! Frames that bound a view's size rather than fixing it.

use crate::geometry::{Point, Size};
use crate::layout::{Alignment, Alignment2D, UNBOUNDED};
use crate::view::{Element, Interactions, Node, Stacking};

/// A view at least `least` in size, centred in the room it gains: built by
/// [`frame_min`](crate::Modifiers::frame_min).
pub struct FrameMin<V> {
    child: V,
    least: Size,
    measured: Size,
    offset: Point,
}

impl<V> FrameMin<V> {
    pub(crate) fn new(child: V, least: Size) -> Self {
        FrameMin {
            child,
            least,
            measured: Size::ZERO,
            offset: Point::ORIGIN,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for FrameMin<V> {}
impl<V: Node<M>, M> Node<M> for FrameMin<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
        let child = self.child.size();
        self.measured = Size::new(
            child.width.max(self.least.width),
            child.height.max(self.least.height),
        );
        self.offset = Alignment2D::CENTER.offset(self.measured, child);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        super::placed::render_at(&self.child, origin, self.offset);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        super::placed::interactions_at(&mut self.child, origin, self.offset, out);
    }

    fn stacking(&self) -> Stacking {
        Stacking {
            counts_across: true,
            ..self.child.stacking()
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for FrameMin<V> {}
impl<V: Node<M>, M> Element<M> for FrameMin<V> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

/// A view filling the room it is offered.
///
/// [`frame_fill`](crate::Modifiers::frame_fill) gives it every bounded axis,
/// centred; [`fill_width`](crate::Modifiers::fill_width) only the width,
/// placed across it.
pub struct FrameFill<V: ?Sized> {
    measured: Size,
    offset: Point,
    /// Whether it takes the offered height too, not only the width.
    both: bool,
    alignment: Alignment2D,
    // Last, so the layout below can be shared by every child rather than
    // copied for each.
    child: V,
}

impl<V> FrameFill<V> {
    pub(crate) fn new(child: V) -> Self {
        FrameFill {
            child,
            measured: Size::ZERO,
            offset: Point::ORIGIN,
            both: true,
            alignment: Alignment2D::CENTER,
        }
    }

    /// `child` across all the width it is offered, at its own height, placed
    /// at `alignment` in it.
    pub(crate) fn width(child: V, alignment: Alignment) -> Self {
        FrameFill {
            child,
            measured: Size::ZERO,
            offset: Point::ORIGIN,
            both: false,
            alignment: Alignment2D::new(alignment, Alignment::Start),
        }
    }
}

impl<M> FrameFill<dyn Node<M> + '_> {
    #[inline(never)]
    fn measure_dyn(&mut self, available: Size) {
        self.child.measure(available);
        let child = self.child.size();
        let fill = |offered: i32, own: i32| match offered >= UNBOUNDED {
            true => own,
            false => offered.max(own),
        };
        let height = match self.both {
            true => fill(available.height, child.height),
            false => child.height,
        };
        self.measured = Size::new(fill(available.width, child.width), height);
        self.offset = self.alignment.offset(self.measured, child);
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for FrameFill<V> {}
impl<V: Node<M>, M> Node<M> for FrameFill<V> {
    fn measure(&mut self, available: Size) {
        FrameFill::<dyn Node<M>>::measure_dyn(self, available);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        super::placed::render_at(&self.child, origin, self.offset);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        super::placed::interactions_at(&mut self.child, origin, self.offset, out);
    }

    /// A width fill is flexible, so a stack gives it what its neighbours
    /// leave; a whole fill is as flexible as its child.
    fn stacking(&self) -> Stacking {
        Stacking {
            flexible: !self.both || self.child.stacking().flexible,
            counts_across: true,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for FrameFill<V> {}
impl<V: Node<M>, M> Element<M> for FrameFill<V> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}
