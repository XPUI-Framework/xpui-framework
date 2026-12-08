//! Drawing of one's own, in the room a view is given.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::layout::UNBOUNDED;
use crate::view::{Element, Node, Stacking};
use crate::widgets::SizedCanvas;

/// Draws with `draw(pen, bounds)` in whatever room it is offered, as a shape
/// does: art, a game's board, a chart's curve. It lays nothing out: it takes
/// what it is given, and nothing of an unbounded axis.
///
/// Art only. The [`Pen`] draws shapes, lines and pictures, and no text: a
/// label is a [`Text`](crate::Text) in the body, so it is measured, wrapped
/// and reported.
///
/// ```rust
/// use xpui::prelude::*;
/// use xpui::{Canvas, Pen, Point, Rect};
///
/// # xpui::testing::install();
/// // A cross, corner to corner, in whatever room the canvas is given.
/// let cross = Canvas::new(|pen: &Pen, bounds: Rect| {
///     let (top, bottom) = (bounds.y(), bounds.bottom());
///     pen.line(Point::new(bounds.x(), top), Point::new(bounds.right(), bottom), 2, Ink::Black);
///     pen.line(Point::new(bounds.x(), bottom), Point::new(bounds.right(), top), 2, Ink::Black);
/// });
/// let _: VStack<()> = vstack![0; cross.frame(40, 40)];
/// ```
pub struct Canvas<F> {
    draw: F,
    /// What it was measured at, which a [`SizedCanvas`] states instead.
    pub(super) measured: Size,
}

impl<F: Fn(&Pen, Rect)> Canvas<F> {
    /// A canvas drawn by `draw`, handed the pen and its bounds.
    pub fn new(draw: F) -> Self {
        Canvas {
            draw,
            measured: Size::ZERO,
        }
    }

    /// The canvas at the size `measure` states for the room it is offered,
    /// rather than all of that room: art whose size follows from what fits,
    /// as a row of digits that keeps its proportions does.
    ///
    /// It is then no more flexible than a shape of a fixed size, and draws
    /// as a canvas does, clipped to its bounds.
    pub fn sized<S: Fn(Size) -> Size>(self, measure: S) -> SizedCanvas<F, S> {
        SizedCanvas::new(self, measure)
    }
}

/// What a [`Canvas`] draws with: shapes, lines and pictures, in ink.
///
/// There is no text: a label is a [`Text`](crate::Text) beside the canvas.
///
/// ```compile_fail,E0599
/// # use xpui::{Canvas, Pen, Rect};
/// Canvas::new(|pen: &Pen, bounds: Rect| pen.draw_text(bounds.origin, "Score"));
/// ```
///
/// Only XPUI makes one, while a canvas, a focus mark or a cell paints, so
/// an application draws only there. A canvas clips its pen to the bounds it
/// hands over, so art cannot spill past its frame; a focus mark or a cell is
/// not clipped, and keeps inside the bounds it is handed.
pub struct Pen {
    _made_by_xpui: (),
}

impl Pen {
    /// The pen XPUI hands to the drawing it calls.
    pub(crate) const fn new() -> Self {
        Pen { _made_by_xpui: () }
    }

    /// Fills `shape` inside `rect` in `ink`.
    pub fn fill(&self, rect: Rect, shape: Shape, ink: Ink) {
        Renderer::fill_shape(rect, shape, ink);
    }

    /// Outlines `shape` inside `rect`, `width` pixels wide, in `ink`.
    pub fn stroke(&self, rect: Rect, shape: Shape, width: i32, ink: Ink) {
        Renderer::stroke_shape(rect, shape, width, ink);
    }

    /// A line from `from` to `to`, `width` pixels wide, in `ink`.
    pub fn line(&self, from: Point, to: Point, width: i32, ink: Ink) {
        Renderer::draw_thick_line(from, to, width, ink);
    }

    /// The triangle `a`, `b`, `c`, filled in `ink`.
    pub fn fill_triangle(&self, a: Point, b: Point, c: Point, ink: Ink) {
        Renderer::fill_triangle(a, b, c, ink);
    }

    /// A one-bit bitmap of `size`, rows of whole bytes, most significant bit
    /// first, as an [`Image`](crate::Image) takes, with its top-left corner
    /// at `origin`. A clear bit is ink and a set bit is paper, the inverse of
    /// the usual convention. Draws nothing when `data` is too short for
    /// `size`.
    pub fn image(&self, origin: Point, data: &[u8], size: Size) {
        if crate::widgets::image::holds(data, size) {
            Renderer::draw_image(origin, data, size);
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<F: Fn(&Pen, Rect), M> crate::view::engine::ANode<M> for Canvas<F> {}
impl<F: Fn(&Pen, Rect), M> Node<M> for Canvas<F> {
    fn measure(&mut self, available: Size) {
        let take = |extent: i32| {
            if extent >= UNBOUNDED {
                0
            } else {
                extent.max(0)
            }
        };
        self.measured = Size::new(take(available.width), take(available.height));
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let bounds = Rect {
            origin,
            size: self.measured,
        };
        // A component never paints outside its frame.
        Renderer::clip(bounds);
        (self.draw)(&Pen::new(), bounds);
        Renderer::clear_clip();
    }

    fn stacking(&self) -> Stacking {
        Stacking::FLEXIBLE
    }
}

#[cfg(not(feature = "engine"))]
impl<F: Fn(&Pen, Rect), M> crate::view::engine::AnElement<M> for Canvas<F> {}
impl<F: Fn(&Pen, Rect), M> Element<M> for Canvas<F> {
    #[inline(always)]
    fn lower(self) -> impl Node<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{Canvas, Pen};
    use crate::geometry::{Point, Rect, Size};
    use crate::testing::{self, DrawOp, Node};

    /// How many images were drawn since the last reset.
    fn images() -> usize {
        testing::ops_log()
            .into_iter()
            .filter(|op| matches!(op, DrawOp::Image { .. }))
            .count()
    }

    /// A bitmap is drawn when its bytes cover its size, and not otherwise:
    /// 9 pixels wide is two bytes a row, so two rows need four bytes.
    #[test]
    fn a_pen_draws_an_image_only_when_its_bytes_cover_it() {
        testing::install();
        for (bytes, drawn) in [(4, 1), (3, 0)] {
            testing::reset();
            let data = vec![0xff; bytes];
            let canvas = Canvas::new(move |pen: &Pen, bounds: Rect| {
                pen.image(bounds.origin, &data, Size::new(9, 2));
            });
            let mut node = testing::lower::<()>(canvas);
            node.measure(Size::new(20, 20));
            node.render(Point::ORIGIN);
            assert_eq!(images(), drawn, "{bytes} bytes");
        }
    }

    /// A canvas confines its pen to its own bounds while it draws, and lifts
    /// the clip after, so what follows draws unclipped.
    #[test]
    fn a_canvas_clips_its_pen_to_its_bounds() {
        testing::install();
        testing::reset();
        let canvas = Canvas::new(|pen: &Pen, bounds: Rect| {
            let past = Rect::new(bounds.x() - 10, bounds.y(), bounds.width() + 20, 4);
            pen.fill(past, crate::host::Shape::Rect, crate::host::Ink::Black);
        });
        let mut node = testing::lower::<()>(canvas);
        node.measure(Size::new(30, 20));
        node.render(Point::new(5, 7));
        assert_eq!(testing::clips(), vec![Some(Rect::new(5, 7, 30, 20)), None]);
    }
}
