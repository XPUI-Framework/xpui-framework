//! A canvas at the size it states for the room it is offered.

use crate::geometry::Rect;
use crate::geometry::{Point, Size};
use crate::view::{Node, View};
use crate::widgets::{Canvas, Pen};

/// A [`Canvas`] at a size of its own: built by [`Canvas::sized`].
pub struct SizedCanvas<F, S> {
    canvas: Canvas<F>,
    measure: S,
}

impl<F, S> SizedCanvas<F, S> {
    pub(super) fn new(canvas: Canvas<F>, measure: S) -> Self {
        SizedCanvas { canvas, measure }
    }
}

#[cfg(not(feature = "engine"))]
impl<F: Fn(&Pen, Rect), S: Fn(Size) -> Size, M> crate::view::engine::ANode<M>
    for SizedCanvas<F, S>
{
}
impl<F: Fn(&Pen, Rect), S: Fn(Size) -> Size, M> Node<M> for SizedCanvas<F, S> {
    fn measure(&mut self, available: Size) {
        self.canvas.measured = (self.measure)(available);
    }

    fn size(&self) -> Size {
        self.canvas.measured
    }

    fn render(&self, origin: Point) {
        Node::<M>::render(&self.canvas, origin);
    }
}

impl<F: Fn(&Pen, Rect), S: Fn(Size) -> Size, M> View<M> for SizedCanvas<F, S> {
    crate::view::primitive!(M);
}
