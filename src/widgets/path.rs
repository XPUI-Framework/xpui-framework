//! A shape drawn from points on a small grid, scaled to the space it is given.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer};
use crate::layout::UNBOUNDED;
use crate::view::View;

/// A line through points on a `grid` × `grid` square, scaled to fit the space
/// it is given: a tick, a cross, a die's outline, an arrow.
///
/// Points are static, so a path costs no heap; scaling happens as it is
/// drawn. Stroked 1 pixel wide unless told otherwise. A filled path is a fan
/// of triangles from its first point, which is exact for a convex outline.
///
/// ```rust
/// # use xpui::{Modifiers, Path};
/// # xpui::testing::install();
/// const TICK: &[(i8, i8)] = &[(1, 5), (4, 8), (9, 2)];
/// Modifiers::<()>::frame(Path::new(TICK, 10).stroke(3), 24, 24);
/// ```
pub struct Path {
    points: &'static [(i8, i8)],
    grid: i32,
    closed: bool,
    width: i32,
    stroke_ink: Ink,
    fill: Option<Ink>,
    measured: Size,
}

impl Path {
    /// A path through `points`, each on a `grid` × `grid` square.
    pub fn new(points: &'static [(i8, i8)], grid: i8) -> Self {
        Path {
            points,
            grid: i32::from(grid).max(1),
            closed: false,
            width: 1,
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

    /// Strokes it `width` pixels wide.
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
        self.fill = Some(ink);
        self
    }

    /// Where a grid point lands in `rect`, inset so a wide stroke stays inside.
    fn place(&self, rect: Rect, (x, y): (i8, i8)) -> Point {
        let inset = if self.fill.is_some() {
            0
        } else {
            self.width / 2
        };
        let span = |extent: i32| (extent - 1 - 2 * inset).max(0);
        Point::new(
            rect.x() + inset + i32::from(x) * span(rect.width()) / self.grid,
            rect.y() + inset + i32::from(y) * span(rect.height()) / self.grid,
        )
    }
}

impl<M> View<M> for Path {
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
        crate::describe!("image", Rect { origin, size: self.measured }, "", "of" => "path");
        let rect = Rect::new(
            origin.x,
            origin.y,
            self.measured.width,
            self.measured.height,
        );
        if rect.width() <= 0 || rect.height() <= 0 || self.points.is_empty() {
            return;
        }
        let at = |index: usize| self.place(rect, self.points[index]);
        if let Some(ink) = self.fill {
            for index in 1..self.points.len().saturating_sub(1) {
                Renderer::fill_triangle(at(0), at(index), at(index + 1), ink);
            }
            return;
        }
        for index in 1..self.points.len() {
            Renderer::draw_thick_line(at(index - 1), at(index), self.width, self.stroke_ink);
        }
        if self.closed && self.points.len() > 2 {
            Renderer::draw_thick_line(
                at(self.points.len() - 1),
                at(0),
                self.width,
                self.stroke_ink,
            );
        }
    }

    fn is_flexible(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    const SQUARE: &[(i8, i8)] = &[(0, 0), (4, 0), (4, 4), (0, 4)];

    fn lines(path: &mut Path, size: Size) -> Vec<String> {
        testing::install();
        testing::reset();
        View::<()>::measure(path, size);
        View::<()>::render(path, Point::new(10, 10));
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
            drawn.iter().all(|l| l.ends_with("width=2 white")),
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
