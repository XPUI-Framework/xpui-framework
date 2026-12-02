//! A shape painted behind a view or around it.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::view::{Interactions, View};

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
}

impl<V> Decorated<V> {
    /// `child` with `shape` filled in `ink` behind it.
    pub fn background(child: V, shape: Shape, ink: Ink) -> Self {
        Decorated {
            child,
            shape,
            ink,
            stroke: None,
        }
    }

    /// `child` with `shape` outlined `width` pixels wide over its edge.
    pub fn border(child: V, shape: Shape, width: i32) -> Self {
        Decorated {
            child,
            shape,
            ink: Ink::Black,
            stroke: Some(width.max(1)),
        }
    }

    /// The ink the shape is painted in.
    pub fn ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }
}

impl<V: View<M>, M> View<M> for Decorated<V> {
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
            Some(width) => {
                self.child.render(origin);
                Renderer::stroke_shape(bounds, self.shape, width, self.ink);
            }
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        self.child.interactions(origin, out);
    }

    fn is_flexible(&self) -> bool {
        self.child.is_flexible()
    }

    fn contributes_cross_size(&self) -> bool {
        self.child.contributes_cross_size()
    }
}
