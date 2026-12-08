//! A view laid over another, at the other's size.

use crate::geometry::{Point, Size};
use crate::layout::Alignment2D;
use crate::view::{Element, Interactions, Node, Stacking};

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
    behind: bool,
    /// Where the view over sits, from the child's corner.
    offset: Point,
}

impl<V, O> Overlay<V, O> {
    /// `over` laid centred over `child`.
    pub(crate) fn new(child: V, over: O) -> Self {
        Overlay {
            child,
            over,
            alignment: Alignment2D::CENTER,
            behind: false,
            offset: Point::ORIGIN,
        }
    }

    /// Drawn behind the view rather than over it.
    pub fn behind(mut self) -> Self {
        self.behind = true;
        self
    }

    /// Places the overlay by `alignment`.
    pub fn align(mut self, alignment: Alignment2D) -> Self {
        self.alignment = alignment;
        self
    }
}

/// Where the overlay sits over `child`.
/// Measures the child against the offer and the view over against the
/// child, and returns where the view over sits.
#[inline(never)]
fn measure<M>(
    child: &mut dyn Node<M>,
    over: &mut dyn Node<M>,
    at: Alignment2D,
    available: Size,
) -> Point {
    child.measure(available);
    over.measure(child.size());
    at.offset(child.size(), over.size())
}

#[inline(never)]
fn render<M>(child: &dyn Node<M>, over: &dyn Node<M>, behind: bool, origin: Point, offset: Point) {
    let over_at = origin.offset(offset.x, offset.y);
    if behind {
        over.render(over_at);
        return child.render(origin);
    }
    child.render(origin);
    over.render(over_at);
}

#[inline(never)]
fn interactions<M>(
    child: &mut dyn Node<M>,
    over: &mut dyn Node<M>,
    origin: Point,
    offset: Point,
    out: &mut Interactions<M>,
) {
    child.interactions(origin, out);
    over.interactions(origin.offset(offset.x, offset.y), out);
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, O: Node<M>, M> crate::view::engine::ANode<M> for Overlay<V, O> {}
impl<V: Node<M>, O: Node<M>, M> Node<M> for Overlay<V, O> {
    fn measure(&mut self, available: Size) {
        self.offset = measure(&mut self.child, &mut self.over, self.alignment, available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        render(&self.child, &self.over, self.behind, origin, self.offset);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        interactions(&mut self.child, &mut self.over, origin, self.offset, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, O: Node<M>, M> crate::view::engine::AnElement<M> for Overlay<V, O> {}
impl<V: Node<M>, O: Node<M>, M> Element<M> for Overlay<V, O> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}
