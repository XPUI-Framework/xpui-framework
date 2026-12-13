//! Drawing of one's own, in the room a view is given.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::layout::INFINITY;
use crate::view::{Node, Stacking, View};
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
/// let _: VStack<()> = vstack![0; cross.frame(NATURAL.width(40).height(40))];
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
/// Only XPUI makes one, while a canvas, a focus mark, a cell or a bar
/// button's glyph paints, so an application draws only there. A canvas
/// clips its pen to the bounds it hands over, so art cannot spill past its
/// frame; a focus mark, a cell or a glyph is not clipped, and keeps inside
/// the bounds it is handed.
pub struct Pen {
    weight: i32,
}

impl Pen {
    /// The pen XPUI hands to the drawing it calls.
    pub(crate) const fn new() -> Self {
        Pen { weight: 1 }
    }

    /// The pen a bar button's glyph draws with: as heavy as the
    /// [`line_width`](crate::Modifiers::line_width) in force, else the theme's
    /// [`Stroke`](crate::host::ThemeMetric::Stroke), and at least 2 pixels:
    /// a slanted hairline breaks up on the highlight's dots.
    pub(crate) fn glyph() -> Self {
        Pen {
            weight: crate::layout::line_width(0).max(2),
        }
    }

    /// How many pixels wide this pen draws a hairline.
    pub(crate) fn weight(&self) -> i32 {
        self.weight
    }

    /// Fills `shape` inside `rect` in `ink`.
    pub fn fill(&self, rect: Rect, shape: Shape, ink: Ink) {
        Renderer::fill_shape(rect, shape, ink);
    }

    /// Outlines `shape` inside `rect`, `width` pixels wide, in `ink`; a
    /// hairline, `width` 1, as wide as a glyph's pen draws one.
    pub fn stroke(&self, rect: Rect, shape: Shape, width: i32, ink: Ink) {
        let width = if width == 1 { self.weight } else { width };
        Renderer::stroke_shape(rect, shape, width, ink);
    }

    /// A line from `from` to `to`, `width` pixels wide, in `ink`; a black
    /// hairline, `width` 1, as wide as a glyph's pen draws one.
    pub fn line(&self, from: Point, to: Point, width: i32, ink: Ink) {
        // The host's own line, when it is the one asked for: an app whose
        // only lines are hairlines links no thick ones.
        if width == 1 && matches!(ink, Ink::Black) {
            self.hairlines(from, to);
        } else {
            Renderer::draw_thick_line(from, to, width, ink);
        }
    }

    /// The pen's weight in the host's own one-pixel lines, side by side
    /// across the line's run: one line on any pen but a heavy glyph's.
    fn hairlines(&self, from: Point, to: Point) {
        let steep = (to.y - from.y).abs() > (to.x - from.x).abs();
        for step in 0..self.weight {
            let across = step - self.weight / 2;
            let (right, down) = if steep { (across, 0) } else { (0, across) };
            Renderer::draw_line(from.offset(right, down), to.offset(right, down));
        }
    }

    /// The triangle `first`, `second`, `third`, filled in `ink`.
    pub fn fill_triangle(&self, first: Point, second: Point, third: Point, ink: Ink) {
        Renderer::fill_triangle(first, second, third, ink);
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
            if extent >= INFINITY { 0 } else { extent.max(0) }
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

impl<F: Fn(&Pen, Rect), M> View<M> for Canvas<F> {
    crate::view::primitive!(M);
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

    /// A black line a pixel wide is the host's own line, so a glyph drawn in
    /// hairlines links no thick line; a wider one, or one in grey, is the
    /// host's thick line.
    #[test]
    fn a_black_hairline_is_the_hosts_own_line() {
        testing::install();
        testing::reset();
        let canvas = Canvas::new(|pen: &Pen, _: Rect| {
            let (from, to) = (Point::new(1, 2), Point::new(9, 2));
            pen.line(from, to, 1, crate::host::Ink::Black);
            pen.line(from, to, 2, crate::host::Ink::Black);
            pen.line(from, to, 1, crate::host::Ink::Grey);
        });
        let mut node = testing::lower::<()>(canvas);
        node.measure(Size::new(20, 20));
        node.render(Point::ORIGIN);
        let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
        assert_eq!(
            lines[1..4],
            [
                "line        (1,2) -> (9,2)",
                "line        (1,2) -> (9,2) width=2",
                "line        (1,2) -> (9,2) width=1 grey",
            ],
            "{lines:?}"
        );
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
