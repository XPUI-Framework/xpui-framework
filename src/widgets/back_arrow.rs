//! The arrow that leads back: a shaft and a head, in strokes wide enough to
//! read on a 1-bit panel at arm's length.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Ink, Renderer};
use crate::view::View;

/// The arrow back: a shaft and two head strokes, pointing left.
///
/// Drawn from the shared primitives rather than asked of the host's icon set,
/// so every backend has it, including one that ships no icons. The strokes
/// are 3 pixels at body size and scale with the edge.
///
/// ```rust
/// # use xpui::{BackArrow, HStack, Text, hstack};
/// # xpui::testing::install();
/// let back: HStack<()> = hstack![8; BackArrow::new(), Text::new("Settings").bold()];
/// ```
pub struct BackArrow {
    edge: Option<i32>,
    right: bool,
    measured: Size,
}

impl Default for BackArrow {
    fn default() -> Self {
        BackArrow::new()
    }
}

impl BackArrow {
    /// An arrow as tall as a line of interface text.
    pub fn new() -> Self {
        BackArrow {
            edge: None,
            right: false,
            measured: Size::ZERO,
        }
    }

    /// Points right, the way on: the same strokes, mirrored.
    pub fn mirrored(mut self) -> Self {
        self.right = !self.right;
        self
    }

    /// The square's edge in pixels, in place of the interface line height.
    pub fn size(mut self, edge: i32) -> Self {
        self.edge = Some(edge.max(0));
        self
    }

    /// How wide the arrow's strokes are on a square of `edge` pixels.
    ///
    /// Three from a 12-pixel edge, so the arrow next to any body text is
    /// as heavy as the screen standards ask; two below that, where three
    /// would close the head up.
    pub fn stroke_width(edge: i32) -> i32 {
        let floor = if edge >= 12 { 3 } else { 2 };
        ((edge + 4) / 9).max(floor)
    }

    /// Draws the arrow in the square at the top left of `rect`, its edge the
    /// shorter of `rect`'s sides.
    pub fn draw(rect: Rect) {
        Self::draw_facing(rect, false);
    }

    /// [`draw`](Self::draw), pointing right when `right`.
    pub fn draw_facing(rect: Rect, right: bool) {
        let edge = rect.height().min(rect.width());
        if edge < 8 {
            return;
        }
        let width = Self::stroke_width(edge);
        let shaft = edge * 3 / 4;
        let head = shaft / 2;
        // Inset by half a stroke, so the wide tip stays inside the square.
        let inset = (edge - shaft) / 2 + width / 2;
        let (x, back) = match right {
            false => (rect.x() + inset, 1),
            true => (rect.x() + edge - 1 - inset, -1),
        };
        let tip = Point::new(x, rect.y() + edge / 2);
        let tail = tip.offset(back * (shaft - width / 2), 0);
        Renderer::draw_thick_line(tip, tail, width, Ink::Black);
        Renderer::draw_thick_line(tip, tip.offset(back * head, -head), width, Ink::Black);
        Renderer::draw_thick_line(tip, tip.offset(back * head, head), width, Ink::Black);
    }
}

impl<M> View<M> for BackArrow {
    fn measure(&mut self, _available: Size) {
        let edge = self.edge.unwrap_or_else(|| Font::ui().line_height());
        self.measured = Size::new(edge, edge);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let rect = Rect::new(
            origin.x,
            origin.y,
            self.measured.width,
            self.measured.height,
        );
        BackArrow::draw_facing(rect, self.right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{self, DrawOp};

    fn widths() -> Vec<i32> {
        testing::ops_log()
            .iter()
            .filter_map(|op| match op {
                DrawOp::ThickLine { width, .. } => Some(*width),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn three_strokes_from_one_tip() {
        testing::install();
        testing::reset();
        BackArrow::draw(Rect::new(0, 0, 27, 27));
        let lines: Vec<_> = testing::ops_log()
            .iter()
            .filter_map(|op| match op {
                DrawOp::ThickLine { from, to, .. } => Some((*from, *to)),
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), 3, "a shaft and two head strokes");
        assert!(lines.iter().all(|(from, _)| *from == lines[0].0));
        let (tip, tail) = lines[0];
        assert!(tail.x > tip.x && tail.y == tip.y, "it points left");
        assert_eq!(lines[1].1.y - tip.y, -(lines[2].1.y - tip.y), "symmetric");
    }

    #[test]
    fn mirrored_it_points_right_inside_the_same_square() {
        testing::install();
        let ends = |right: bool| {
            testing::reset();
            BackArrow::draw_facing(Rect::new(0, 0, 27, 27), right);
            testing::ops_log()
                .iter()
                .filter_map(|op| match op {
                    DrawOp::ThickLine { from, to, .. } => Some((*from, *to)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let (left, right) = (ends(false), ends(true));
        assert_eq!(right.len(), 3);
        for ((lf, lt), (rf, rt)) in left.iter().zip(&right) {
            assert_eq!((rf.x, rt.x), (26 - lf.x, 26 - lt.x), "a mirror image");
            assert_eq!((rf.y, rt.y), (lf.y, lt.y));
        }
        assert!(right[0].1.x < right[0].0.x, "it points right");
    }

    #[test]
    fn strokes_are_three_pixels_at_body_size_and_grow_with_it() {
        assert_eq!(BackArrow::stroke_width(23), 3);
        assert_eq!(BackArrow::stroke_width(30), 3);
        assert_eq!(BackArrow::stroke_width(48), 5);
        assert_eq!(BackArrow::stroke_width(12), 3, "three beside body text");
        assert_eq!(BackArrow::stroke_width(17), 3, "the fake's interface line");
        assert_eq!(BackArrow::stroke_width(11), 2, "never a hairline");
        testing::install();
        testing::reset();
        BackArrow::draw(Rect::new(0, 0, 200, 30));
        assert_eq!(widths(), [3, 3, 3]);
    }

    #[test]
    fn it_is_as_tall_as_a_line_of_interface_text() {
        testing::install();
        testing::reset();
        let mut arrow = BackArrow::new();
        View::<()>::measure(&mut arrow, Size::new(300, 300));
        let line = Font::ui().line_height();
        assert_eq!(View::<()>::size(&arrow), Size::new(line, line));
        let mut sized = BackArrow::new().size(40);
        View::<()>::measure(&mut sized, Size::new(300, 300));
        assert_eq!(View::<()>::size(&sized), Size::new(40, 40));
    }

    #[test]
    fn too_small_an_edge_draws_nothing() {
        testing::install();
        testing::reset();
        BackArrow::draw(Rect::new(0, 0, 6, 6));
        assert!(testing::ops_log().is_empty());
    }
}
