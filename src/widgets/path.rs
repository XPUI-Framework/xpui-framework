//! A shape drawn from points on a small grid, scaled to the space it is given.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer};
use crate::layout::INFINITY;
use crate::view::{Node, Stacking, View};

/// A line through points on a `grid` × `grid` square, scaled to fit the space
/// it is given: a tick, a cross, a die's outline, an arrow.
///
/// Points are static, so a path costs no heap; scaling happens as it is
/// drawn, to the whole space unless [`square`](Path::square) keeps the grid
/// square. Stroked as wide as the [`line_width`](crate::Modifiers::line_width) in
/// force, a pixel unless one is, or as wide as [`stroke`](Path::stroke) says:
/// a width it names is its own, whatever is in force. A filled path is a fan
/// of triangles from its first point, which is exact for a convex outline.
///
/// ```rust
/// # use xpui::prelude::*;
/// # use xpui::Path;
/// # xpui::testing::install();
/// const TICK: &[(i8, i8)] = &[(1, 5), (4, 8), (9, 2)];
/// Modifiers::<()>::frame(Path::new(TICK, 10).stroke(3), NATURAL.width(24).height(24));
/// ```
pub struct Path {
    points: &'static [(i8, i8)],
    grid: i32,
    closed: bool,
    square: bool,
    /// Its own width; 0 for none, so the one in force draws it.
    width: i32,
    stroke_ink: Ink,
    /// The fill's ink and the code that draws it: stored only by
    /// [`fill`](Path::fill), so a stroked path links no triangle fan.
    fill: Option<(Ink, Fan)>,
    measured: Size,
}

/// Fills a path's outline, laid out in a rectangle, in an ink.
type Fan = fn(&Path, Rect, Ink);

/// A fan of triangles from the first point: exact for a convex outline.
fn fan(path: &Path, rect: Rect, ink: Ink) {
    let at = |index: usize| path.place(rect, 0, path.points[index]);
    for index in 1..path.points.len().saturating_sub(1) {
        Renderer::fill_triangle(at(0), at(index), at(index + 1), ink);
    }
}

impl Path {
    /// A path through `points`, each on a `grid` × `grid` square.
    pub fn new(points: &'static [(i8, i8)], grid: i8) -> Self {
        Path {
            points,
            grid: i32::from(grid).max(1),
            closed: false,
            square: false,
            width: 0,
            stroke_ink: Ink::Black,
            fill: None,
            measured: Size::ZERO,
        }
    }

    /// Joins the last point back to the first.
    pub fn closed(mut self) -> Self {
        self.closed = true;
        self
    }

    /// Keeps the grid square: scaled by the shorter side of the space it is
    /// given and centred in it, as a [`Circle`](crate::Circle) is, rather
    /// than stretched to fill it. A die's outline over its name stays a die.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    /// Strokes it `width` pixels wide, at least one, whatever
    /// [`line_width`](crate::Modifiers::line_width) is in force round it.
    ///
    /// A wide stroke stays inside the space the path is given, as every
    /// XPUI stroke does: SwiftUI's `strokeBorder`, not its `stroke`.
    pub fn stroke(mut self, width: i32) -> Self {
        self.width = width.max(1);
        self.fill = None;
        self
    }

    /// Strokes it in `ink`: black unless told otherwise.
    pub fn stroke_ink(mut self, ink: Ink) -> Self {
        self.stroke_ink = ink;
        self
    }

    /// Fills the outline in `ink` instead of stroking it, as the shapes'
    /// [`fill`](crate::Rectangle::fill) does.
    pub fn fill(mut self, ink: Ink) -> Self {
        self.fill = Some((ink, fan));
        self
    }

    /// Where a grid point lands in `rect`, inset so a wide stroke stays
    /// inside it.
    fn place(&self, rect: Rect, inset: i32, (x, y): (i8, i8)) -> Point {
        let span = |extent: i32| (extent - 1 - 2 * inset).max(0);
        Point::new(
            rect.x() + inset + i32::from(x) * span(rect.width()) / self.grid,
            rect.y() + inset + i32::from(y) * span(rect.height()) / self.grid,
        )
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Path {}
impl<M> Node<M> for Path {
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
        let Size { width, height } = self.measured;
        let rect = if self.square {
            let side = width.min(height);
            Rect::new(
                origin.x + (width - side) / 2,
                origin.y + (height - side) / 2,
                side,
                side,
            )
        } else {
            Rect::new(origin.x, origin.y, width, height)
        };
        // Reported where it is drawn: a square path, at its square.
        crate::describe!("image", rect, "", "of" => "path");
        if rect.width() <= 0 || rect.height() <= 0 || self.points.is_empty() {
            return;
        }
        if let Some((ink, fan)) = self.fill {
            return fan(self, rect, ink);
        }
        // 0, none set anywhere, is drawn a pixel wide by every host.
        let width = crate::layout::line_width(self.width);
        let at = |index: usize| self.place(rect, width / 2, self.points[index]);
        for index in 1..self.points.len() {
            Renderer::draw_thick_line(at(index - 1), at(index), width, self.stroke_ink);
        }
        if self.closed && self.points.len() > 2 {
            Renderer::draw_thick_line(at(self.points.len() - 1), at(0), width, self.stroke_ink);
        }
    }

    fn stacking(&self) -> Stacking {
        Stacking::FLEXIBLE
    }
}

impl<M> View<M> for Path {
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    const SQUARE: &[(i8, i8)] = &[(0, 0), (4, 0), (4, 4), (0, 4)];

    fn lines(path: &mut Path, size: Size) -> Vec<String> {
        testing::install();
        testing::reset();
        Node::<()>::measure(path, size);
        Node::<()>::render(path, Point::new(10, 10));
        testing::ops_log().iter().map(|op| op.to_line()).collect()
    }

    #[test]
    fn points_scale_to_the_frame() {
        let drawn = lines(&mut Path::new(SQUARE, 4).stroke(1), Size::new(9, 5));
        assert_eq!(
            drawn,
            [
                "line        (10,10) -> (18,10) width=1",
                "line        (18,10) -> (18,14) width=1",
                "line        (18,14) -> (10,14) width=1",
            ]
        );
    }

    #[test]
    fn a_stroke_is_drawn_in_its_ink() {
        let drawn = lines(
            &mut Path::new(SQUARE, 4).stroke(2).stroke_ink(Ink::White),
            Size::new(9, 5),
        );
        assert_eq!(drawn.len(), 3);
        assert!(
            drawn.iter().all(|line| line.ends_with("width=2 white")),
            "{drawn:?}"
        );
    }

    #[test]
    fn closing_joins_the_ends_and_a_wide_stroke_stays_inside() {
        let drawn = lines(
            &mut Path::new(SQUARE, 4).closed().stroke(3),
            Size::new(9, 9),
        );
        assert_eq!(drawn.len(), 4);
        assert_eq!(drawn[0], "line        (11,11) -> (17,11) width=3");
        assert_eq!(drawn[3], "line        (11,17) -> (11,11) width=3");
    }

    #[test]
    fn a_square_path_keeps_its_grid_square_and_centred() {
        let drawn = lines(&mut Path::new(SQUARE, 4).square(), Size::new(9, 5));
        assert_eq!(
            drawn,
            [
                "line        (12,10) -> (16,10) width=1",
                "line        (16,10) -> (16,14) width=1",
                "line        (16,14) -> (12,14) width=1",
            ],
            "5 x 5, centred in 9 x 5"
        );
        let tall = lines(&mut Path::new(SQUARE, 4).square(), Size::new(5, 9));
        assert_eq!(tall[0], "line        (10,12) -> (14,12) width=1");
    }

    #[test]
    fn a_fill_is_a_fan_of_triangles() {
        let drawn = lines(&mut Path::new(SQUARE, 4).fill(Ink::Black), Size::new(9, 9));
        assert_eq!(
            drawn,
            [
                "triangle    (10,10) (18,10) (18,18)",
                "triangle    (10,10) (18,18) (10,18)",
            ]
        );
    }
}
