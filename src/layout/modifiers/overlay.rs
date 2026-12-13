//! A view laid over another, at the other's size.

use crate::geometry::{Point, Size};
use crate::layout::Alignment2D;
use crate::view::{Interactions, Node, Stacking, View};

/// A view with another laid over it, offered the first one's size and placed
/// by an [`Alignment2D`], centred unless told otherwise.
///
/// Built by [`overlay`](crate::Modifiers::overlay). The view underneath
/// decides the size; the overlay never grows it. A tap goes to the overlay
/// first.
///
/// ```rust
/// # use xpui::prelude::*;
/// # use xpui::{Alignment2D, Circle};
/// # xpui::testing::install();
/// let ring = Modifiers::<()>::frame(Circle::new().stroke(2), NATURAL.width(40).height(40));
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

fn render<M>(child: &dyn Node<M>, over: &dyn Node<M>, behind: bool, origin: Point, offset: Point) {
    let over_at = origin.offset(offset.x, offset.y);
    if behind {
        over.render(over_at);
        return child.render(origin);
    }
    child.render(origin);
    over.render(over_at);
}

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

impl<V: Node<M>, O: Node<M>, M> View<M> for Overlay<V, O> {
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests {
    use crate::geometry::{Point, Rect, Size};
    use crate::testing::{self, DrawOp, Node};
    use crate::{Modifiers, Rectangle, Text};

    /// A background is offered the view's size, so a plaque fits what it
    /// sits under, and it is drawn first, so the view stays on top.
    #[test]
    fn a_background_view_is_drawn_first_at_the_views_size() {
        testing::install();
        testing::reset();
        let mut node = testing::lower::<()>(Text::new("Wi-Fi").background_view(Rectangle::new()));
        node.measure(Size::new(200, 100));
        let size = node.size();
        node.render(Point::new(10, 20));
        let ops = testing::ops_log();
        let plaque = ops.iter().position(|op| matches!(op, DrawOp::Shape { .. }));
        let words = ops.iter().position(|op| matches!(op, DrawOp::Text { .. }));
        assert!(plaque.unwrap() < words.unwrap(), "behind the words");
        let DrawOp::Shape { rect, .. } = &ops[plaque.unwrap()] else {
            unreachable!()
        };
        assert_eq!(
            *rect,
            Rect {
                origin: Point::new(10, 20),
                size
            }
        );
    }
}
