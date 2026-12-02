//! A view laid over another, at the other's size.

use crate::geometry::{Point, Size};
use crate::layout::Alignment2D;
use crate::view::{Interactions, View};

/// A view with another laid over it, offered the first one's size and placed
/// by an [`Alignment2D`], centred unless told otherwise.
///
/// Built by [`overlay`](crate::Modifiers::overlay). The view underneath
/// decides the size; the overlay never grows it. A tap goes to the overlay
/// first.
///
/// ```rust
/// # use xpui::{Alignment2D, Circle, Modifiers, Text};
/// # xpui::testing::install();
/// let ring = Modifiers::<()>::frame(Circle::new().stroke(2), 40, 40);
/// Modifiers::<()>::overlay(ring, Text::new("7"));
/// ```
pub struct Overlay<V, O> {
    child: V,
    over: O,
    alignment: Alignment2D,
}

impl<V, O> Overlay<V, O> {
    /// `over` laid centred over `child`.
    pub fn new(child: V, over: O) -> Self {
        Overlay {
            child,
            over,
            alignment: Alignment2D::CENTER,
        }
    }

    /// Places the overlay by `alignment`.
    pub fn align(mut self, alignment: Alignment2D) -> Self {
        self.alignment = alignment;
        self
    }

    fn over_origin<M>(&self, origin: Point) -> Point
    where
        V: View<M>,
        O: View<M>,
    {
        let at = self.alignment.offset(self.child.size(), self.over.size());
        origin.offset(at.x, at.y)
    }
}

impl<V: View<M>, O: View<M>, M> View<M> for Overlay<V, O> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
        self.over.measure(self.child.size());
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin);
        self.over.render(self.over_origin(origin));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
        let at = self.over_origin(origin);
        self.over.interactions(at, out);
    }

    fn is_flexible(&self) -> bool {
        self.child.is_flexible()
    }

    fn contributes_cross_size(&self) -> bool {
        self.child.contributes_cross_size()
    }
}
