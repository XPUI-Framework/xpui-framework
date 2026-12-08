//! A shape painted behind a view or around it.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::view::{Element, Interactions, Node, Stacking};

/// How a [`background`](crate::Modifiers::background) paints its shape: not
/// at all, filled, or outlined. An [`Ink`] is a fill.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Paint {
    /// Nothing: the view as it is.
    None,
    /// The shape filled in this ink.
    Fill(Ink),
    /// The shape outlined this many pixels wide, in this ink.
    Stroke(i32, Ink),
}

impl From<Ink> for Paint {
    fn from(ink: Ink) -> Self {
        Paint::Fill(ink)
    }
}

/// A view with a shape filled behind it, or outlined over its edge.
///
/// Built by [`background`](crate::Modifiers::background) and
/// [`border`](crate::Modifiers::border). The shape takes the view's own
/// bounds, so pad the view first for room between the two.
///
/// ```rust
/// # use xpui::{Ink, Modifiers, Shape, Text};
/// # xpui::testing::install();
/// Modifiers::<()>::padding(Text::new("Done").foreground(Ink::White), 8)
///     .background(Shape::Capsule, Ink::Black);
/// Modifiers::<()>::padding(Text::new("Cover"), 4).border(Shape::Rect, 1);
/// ```
pub struct Decorated<V> {
    child: V,
    shape: Shape,
    ink: Ink,
    /// `None` fills behind; a width outlines in front.
    stroke: Option<i32>,
    behind: bool,
}

impl<V> Decorated<V> {
    /// `child` with `shape` filled in `ink` behind it.
    pub fn background(child: V, shape: Shape, ink: Ink) -> Self {
        Decorated {
            child,
            shape,
            ink,
            stroke: None,
            behind: false,
        }
    }

    /// `child` with `shape` outlined `width` pixels wide over its edge:
    /// nothing at all for a width of 0 or less.
    pub fn border(child: V, shape: Shape, width: i32) -> Self {
        Decorated {
            child,
            shape,
            ink: Ink::Black,
            stroke: Some(width.max(0)),
            behind: false,
        }
    }

    /// `child` with `shape` painted behind it as `paint` says.
    pub fn painted(child: V, shape: Shape, paint: Paint) -> Self {
        match paint {
            Paint::Fill(ink) => Decorated::background(child, shape, ink),
            Paint::Stroke(width, ink) => Decorated::border(child, shape, width).ink(ink).behind(),
            Paint::None => Decorated::border(child, shape, 0),
        }
    }

    /// The outline drawn before the view rather than after it.
    pub fn behind(mut self) -> Self {
        self.behind = true;
        self
    }

    /// The ink the shape is painted in.
    pub fn ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::ANode<M> for Decorated<V> {}
impl<V: Node<M>, M> Node<M> for Decorated<V> {
    fn measure(&mut self, available: Size) {
        self.child.measure(available);
    }

    fn size(&self) -> Size {
        self.child.size()
    }

    fn render(&self, origin: Point) {
        let bounds = Rect {
            origin,
            size: self.child.size(),
        };
        match self.stroke {
            None => {
                Renderer::fill_shape(bounds, self.shape, self.ink);
                self.child.render(origin);
            }
            Some(0) => self.child.render(origin),
            Some(width) if self.behind => {
                Renderer::stroke_shape(bounds, self.shape, width, self.ink);
                self.child.render(origin);
            }
            Some(width) => {
                self.child.render(origin);
                Renderer::stroke_shape(bounds, self.shape, width, self.ink);
            }
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn stacking(&self) -> Stacking {
        self.child.stacking()
    }
}

#[cfg(not(feature = "engine"))]
impl<V: Node<M>, M> crate::view::engine::AnElement<M> for Decorated<V> {}
impl<V: Node<M>, M> Element<M> for Decorated<V> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{self, DrawOp};
    use crate::{Modifiers, Text};

    fn shapes(view: impl Element<()>) -> Vec<Option<i32>> {
        testing::install();
        testing::reset();
        let mut node = Element::lower(view);
        node.measure(Size::new(200, 100));
        node.render(Point::ORIGIN);
        testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Shape { stroke, .. } => Some(stroke),
                _ => None,
            })
            .collect()
    }

    /// Each paint draws what it names, and a zero width draws nothing, not
    /// a one-pixel outline.
    #[test]
    fn a_background_paints_what_it_is_given() {
        assert_eq!(
            shapes(Text::new("a").background(Shape::Capsule, Ink::Black)),
            [None]
        );
        assert_eq!(
            shapes(Text::new("a").background(Shape::Capsule, Paint::Stroke(2, Ink::Black))),
            [Some(2)]
        );
        assert_eq!(
            shapes(Text::new("a").background(Shape::Capsule, Paint::None)),
            []
        );
        assert_eq!(shapes(Text::new("a").border(Shape::Rect, 0)), []);
        assert_eq!(shapes(Text::new("a").border(Shape::Rect, 1)), [Some(1)]);
    }

    /// An outline is drawn in the ink its paint names.
    #[test]
    fn a_stroke_paints_in_its_own_ink() {
        testing::install();
        testing::reset();
        let view = Text::new("a").background(Shape::Capsule, Paint::Stroke(2, Ink::Grey));
        let mut node = Element::<()>::lower(view);
        node.measure(Size::new(200, 100));
        node.render(Point::ORIGIN);
        let inks: Vec<Ink> = testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Shape { ink, .. } => Some(ink),
                _ => None,
            })
            .collect();
        assert_eq!(inks, [Ink::Grey]);
    }
}
