//! Shapes as views: a rectangle, a rounded one, a capsule and a circle,
//! filled or outlined, as large as the space they are given.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::layout::UNBOUNDED;
use crate::view::{Element, Node, Stacking};

/// How a shape view paints, and the size it took.
struct Painted {
    shape: Shape,
    ink: Ink,
    stroke: Option<i32>,
    measured: Size,
}

impl Painted {
    const fn new(shape: Shape) -> Self {
        Painted {
            shape,
            ink: Ink::Black,
            stroke: None,
            measured: Size::ZERO,
        }
    }

    fn measure(&mut self, available: Size) {
        // Greedy, as a shape is: it takes what it is offered, and nothing of
        // an unbounded axis.
        let take = |extent: i32| {
            if extent >= UNBOUNDED {
                0
            } else {
                extent.max(0)
            }
        };
        self.measured = Size::new(take(available.width), take(available.height));
    }

    fn render(&self, origin: Point) {
        let rect = Rect::new(
            origin.x,
            origin.y,
            self.measured.width,
            self.measured.height,
        );
        crate::describe!("image", rect, "", "of" => "shape");
        // A shape with no area has nothing to paint.
        if rect.size.is_empty() {
            return;
        }
        match self.stroke {
            Some(width) => Renderer::stroke_shape(rect, self.shape, width, self.ink),
            None => Renderer::fill_shape(rect, self.shape, self.ink),
        }
    }
}

macro_rules! shape_view {
    ($(#[$doc:meta])* $name:ident, $what:literal) => {
        $(#[$doc])*
        pub struct $name(Painted);

        impl $name {
            #[doc = concat!("Fills ", $what, " in `ink`; filled in ink until this or [`stroke`](Self::stroke) is called.")]
            pub fn fill(mut self, ink: Ink) -> Self {
                self.0.ink = ink;
                self.0.stroke = None;
                self
            }

            /// Outlines it instead, `width` pixels wide, inside its bounds.
            pub fn stroke(mut self, width: i32) -> Self {
                self.0.stroke = Some(width.max(1));
                self
            }

            /// The ink an outline is drawn in; ink unless this is called.
            pub fn stroke_ink(mut self, ink: Ink) -> Self {
                self.0.ink = ink;
                self
            }
        }

        #[cfg(not(feature = "engine"))]
        impl<M> crate::view::engine::ANode<M> for $name {}
        impl<M> Node<M> for $name {
            fn measure(&mut self, available: Size) {
                self.0.measure(available);
            }

            fn size(&self) -> Size {
                self.0.measured
            }

            fn render(&self, origin: Point) {
                self.0.render(origin);
            }

            fn stacking(&self) -> Stacking {
                Stacking::FLEXIBLE
            }
        }


        #[cfg(not(feature = "engine"))]
        impl<M> crate::view::engine::AnElement<M> for $name {}
        impl<M> Element<M> for $name {

            #[inline(always)]
            fn lower(self) -> impl crate::view::Node<M> {

                self

            }

        }
    };
}

shape_view!(
    /// A rectangle filling the space it is given.
    ///
    /// Shapes are flexible on both axes: size one with
    /// [`frame`](crate::Modifiers::frame), or put it behind a view with
    /// [`background`](crate::Modifiers::background).
    ///
    /// ```rust
    /// # use xpui::{Ink, Modifiers, Rectangle};
    /// # xpui::testing::install();
    /// Modifiers::<()>::frame(Rectangle::new().fill(Ink::Grey), 40, 8);
    /// ```
    Rectangle,
    "the rectangle"
);
shape_view!(
    /// A rectangle with rounded corners, filling the space it is given.
    RoundedRectangle,
    "the rounded rectangle"
);
shape_view!(
    /// A pill: a rectangle with fully round ends, filling the space it is given.
    Capsule,
    "the capsule"
);
shape_view!(
    /// The largest circle that fits the space it is given, centred in it.
    Circle,
    "the circle"
);

impl Rectangle {
    /// A rectangle, filled in ink.
    pub fn new() -> Self {
        Rectangle(Painted::new(Shape::Rect))
    }
}

impl RoundedRectangle {
    /// A rectangle whose corners are rounded to `radius`, filled in ink.
    pub fn new(radius: i32) -> Self {
        RoundedRectangle(Painted::new(Shape::Rounded(radius)))
    }
}

impl Capsule {
    /// A capsule, filled in ink.
    pub fn new() -> Self {
        Capsule(Painted::new(Shape::Capsule))
    }
}

impl Circle {
    /// A circle, filled in ink.
    pub fn new() -> Self {
        Circle(Painted::new(Shape::Circle))
    }
}

impl Default for Rectangle {
    fn default() -> Self {
        Rectangle::new()
    }
}

impl Default for Capsule {
    fn default() -> Self {
        Capsule::new()
    }
}

impl Default for Circle {
    fn default() -> Self {
        Circle::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    fn drawn(view: &mut impl Node<()>, available: Size) -> Vec<String> {
        testing::install();
        testing::reset();
        view.measure(available);
        view.render(Point::new(2, 3));
        testing::ops_log().iter().map(|op| op.to_line()).collect()
    }

    #[test]
    fn a_shape_fills_what_it_is_offered() {
        let mut capsule = Capsule::new();
        assert_eq!(
            drawn(&mut capsule, Size::new(40, 12)),
            ["shape       (2,3 40x12) capsule fill"]
        );
        assert!(Node::<()>::stacking(&capsule).flexible);
    }

    #[test]
    fn a_stroke_outlines_in_its_ink() {
        let mut ring = Circle::new().stroke(3).stroke_ink(Ink::Grey);
        assert_eq!(
            drawn(&mut ring, Size::new(20, 20)),
            ["shape       (2,3 20x20) circle stroke=3 grey"]
        );
        let mut plaque = RoundedRectangle::new(4).fill(Ink::White);
        assert_eq!(
            drawn(&mut plaque, Size::new(10, 10)),
            ["shape       (2,3 10x10) rounded=4 fill white"]
        );
    }

    /// An unbounded axis takes nothing, and a shape with no area paints
    /// nothing either: no fill of a zero-tall rectangle reaches the host.
    #[test]
    fn an_unbounded_axis_takes_nothing() {
        let mut bar = Rectangle::new();
        let ops = drawn(&mut bar, Size::new(30, UNBOUNDED));
        assert_eq!(Node::<()>::size(&bar), Size::new(30, 0));
        assert!(ops.is_empty(), "{ops:?}");
        let mut ring = Circle::new().stroke(2);
        assert!(drawn(&mut ring, Size::new(0, 20)).is_empty());
    }
}
