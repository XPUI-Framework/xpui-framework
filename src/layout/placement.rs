//! Placing a view by coordinates: the escape hatch.
//!
//! Stacks, frames and padding place every view a screen needs, and a body
//! built from them reflows when a font, a panel or a string changes. A
//! coordinate does not. This module is for what they cannot say, such as a
//! piece on a board or a marker over a picture, and it is not in the prelude:
//! a file that places by coordinates imports [`Placement`] by name, so a
//! reviewer sees it and asks why.

use crate::geometry::{Point, Size};
use crate::layout::UNBOUNDED;
use crate::view::{Element, Interactions, Node, Stacking};

/// Placing a view at coordinates of the caller's, for what no stack or frame
/// can say.
///
/// ```rust
/// use xpui::layout::placement::Placement;
/// use xpui::prelude::*;
/// use xpui::Rectangle;
///
/// # xpui::testing::install();
/// // A marker 120 pixels in and 40 down, over whatever the stack holds.
/// let board: ZStack<()> = zstack![
///     Rectangle::new().fill(Ink::Grey).frame(240, 240),
///     Rectangle::new().fill(Ink::Black).frame(12, 12).position(120, 40),
/// ];
/// ```
pub trait Placement<M>: Element<M> {
    /// Take the room offered, and put this view's top-left corner, not its
    /// centre, at `(x, y)` inside it, at its own size.
    ///
    /// In a stack it is flexible, like a `Spacer`: it takes the room its fixed
    /// neighbours leave, so they keep their place and the stack its size.
    fn position(self, x: i32, y: i32) -> Positioned<impl Node<M>> {
        Positioned {
            child: Element::lower(self),
            at: Point::new(x, y),
            measured: Size::ZERO,
        }
    }

    /// Lay this view out where it would be, then draw it and its taps `dx`
    /// across and `dy` down; its neighbours stay where they were.
    fn offset(self, dx: i32, dy: i32) -> Offset<impl Node<M>> {
        Offset {
            child: Element::lower(self),
            by: Point::new(dx, dy),
        }
    }
}

impl<M, E: Element<M>> Placement<M> for E {}

/// A view with its top-left corner at a point of the room it is offered:
/// built by [`Placement::position`].
pub struct Positioned<V> {
    child: V,
    at: Point,
    measured: Size,
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Positioned<V> {}
impl<V: Node<M>, M> Node<M> for Positioned<V> {
    fn measure(&mut self, available: Size) {
        let room = |offered: i32, at: i32| match offered >= UNBOUNDED {
            true => offered,
            false => offered.saturating_sub(at).max(0),
        };
        self.child.measure(Size::new(
            room(available.width, self.at.x),
            room(available.height, self.at.y),
        ));
        let child = self.child.size();
        let fill = |offered: i32, reach: i32| match offered >= UNBOUNDED {
            true => reach,
            false => offered.max(reach),
        };
        self.measured = Size::new(
            fill(available.width, self.at.x.saturating_add(child.width)),
            fill(available.height, self.at.y.saturating_add(child.height)),
        );
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn stacking(&self) -> Stacking {
        Stacking::FLEXIBLE
    }

    fn render(&self, origin: Point) {
        self.child.render(origin.offset(self.at.x, self.at.y));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child
            .interactions(origin.offset(self.at.x, self.at.y), out);
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Positioned<V> {}
impl<V: Node<M>, M> Element<M> for Positioned<V> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

/// A view drawn, and tapped, away from where it was laid out: built by
/// [`Placement::offset`].
pub struct Offset<V> {
    child: V,
    by: Point,
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Offset<V> {}
impl<V: Node<M>, M> Node<M> for Offset<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        self.child.render(origin.offset(self.by.x, self.by.y));
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child
            .interactions(origin.offset(self.by.x, self.by.y), out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Offset<V> {}
impl<V: Node<M>, M> Element<M> for Offset<V> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Placement;
    use crate::geometry::{Point, Rect, Size};
    use crate::host::Ink;
    use crate::layout::modifiers::Modifiers;
    use crate::testing::{self, DrawOp, Node};
    use crate::view::Interactions;
    use crate::widgets::Rectangle;
    use crate::{hstack, zstack};

    /// A 10-pixel black square that sends `()` when tapped.
    fn square() -> impl crate::Element<()> {
        Rectangle::new().fill(Ink::Black).frame(10, 10).on_tap(())
    }

    /// The middle of a rect: a tap's rect grows to the smallest touch
    /// target round the view, so its middle is where the view is.
    fn middle(rect: Rect) -> Point {
        Point::new(rect.x() + rect.width() / 2, rect.y() + rect.height() / 2)
    }

    /// The rect of every shape filled since the last reset.
    fn fills() -> Vec<Rect> {
        testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Shape {
                    rect, stroke: None, ..
                } => Some(rect),
                _ => None,
            })
            .collect()
    }

    /// Drawn, tapped and sized where it was put: the room is all it was
    /// offered, and the square sits at the point inside it.
    #[test]
    fn a_positioned_view_is_drawn_and_tapped_at_its_point() {
        testing::install();
        testing::reset();
        let mut node = testing::lower(zstack![square().position(30, 50)]);
        node.measure(Size::new(200, 100));
        assert_eq!(node.size(), Size::new(200, 100));

        let mut out = Interactions::new(0);
        node.interactions(Point::new(5, 5), &mut out);
        node.render(Point::new(5, 5));
        assert_eq!(middle(out.items()[0].rect), Point::new(40, 60));
        assert_eq!(fills(), [Rect::new(35, 55, 10, 10)]);
    }

    /// Offered less than its point, the view is offered nothing more, and
    /// the room still reaches to it.
    #[test]
    fn a_point_past_the_room_widens_nothing_but_itself() {
        testing::install();
        let mut node = testing::lower::<()>(Rectangle::new().frame(10, 10).position(30, 0));
        node.measure(Size::new(20, 10));
        assert_eq!(node.size(), Size::new(40, 10));
    }

    /// In a stack it takes the room its fixed neighbour leaves: the
    /// neighbour keeps its place inside what was offered, and the stack
    /// reports no more than that.
    #[test]
    fn a_positioned_view_in_a_stack_leaves_its_neighbours_their_room() {
        testing::install();
        testing::reset();
        let mut node = testing::lower(crate::vstack![0; square().position(5, 5), square()]);
        node.measure(Size::new(100, 100));
        assert_eq!(node.size(), Size::new(100, 100), "no more than offered");
        node.render(Point::ORIGIN);
        assert_eq!(fills(), [Rect::new(5, 5, 10, 10), Rect::new(0, 90, 10, 10)]);
    }

    /// A point at the far end of the coordinates saturates rather than
    /// overflowing.
    #[test]
    fn a_point_at_the_end_of_the_coordinates_does_not_overflow() {
        testing::install();
        let mut node =
            testing::lower::<()>(Rectangle::new().frame(10, 10).position(i32::MAX - 5, 0));
        node.measure(Size::new(20, 10));
        assert_eq!(node.size(), Size::new(i32::MAX, 10));
    }

    /// The offset view moves, with its tap; the one beside it does not.
    #[test]
    fn an_offset_moves_its_view_and_leaves_its_neighbours() {
        testing::install();
        testing::reset();
        let mut node = testing::lower(hstack![4; square().offset(3, 7), square()]);
        node.measure(Size::new(200, 100));
        assert_eq!(node.size(), Size::new(24, 10), "laid out as if not moved");

        let mut out = Interactions::new(0);
        node.interactions(Point::ORIGIN, &mut out);
        node.render(Point::ORIGIN);
        let taps: Vec<Point> = out.items().iter().map(|item| middle(item.rect)).collect();
        assert_eq!(taps, [Point::new(8, 12), Point::new(19, 5)]);
        assert_eq!(fills(), [Rect::new(3, 7, 10, 10), Rect::new(14, 0, 10, 10)]);
    }
}
