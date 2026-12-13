//! The arrow that leads back: a shaft and a head, in strokes wide enough to
//! read on a 1-bit panel at arm's length.

use crate::geometry::{Point, Rect, Size};
use crate::host::{Font, Ink, Renderer, Surface};
use crate::layout::{Modifiers, NATURAL};
use crate::view::{Node, View};
use crate::widgets::Pen;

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
}

/// The arrow's drawing, apart from any tree: free of the message type, so a
/// backend's icon set names `BackArrow::draw` without one.
impl BackArrow {
    /// How wide the arrow's strokes are on a square of `edge` pixels.
    ///
    /// Three from a 12-pixel edge, so the arrow next to any body text is
    /// as heavy as the screen standards ask; two below that, where three
    /// would close the head up.
    pub fn stroke_width(edge: i32) -> i32 {
        let floor = if edge >= 12 { 3 } else { 2 };
        ((edge + 4) / 9).max(floor)
    }

    /// Draws the arrow on `canvas`, in the square at the top left of `rect`,
    /// its edge the shorter of `rect`'s sides.
    pub fn draw<C: Surface + ?Sized>(canvas: &C, rect: Rect) {
        Self::draw_facing(canvas, rect, false);
    }

    /// [`draw`](Self::draw), pointing right when `right`.
    pub fn draw_facing<C: Surface + ?Sized>(canvas: &C, rect: Rect, right: bool) {
        if let Some((width, strokes)) = strokes(rect, right) {
            for (from, to) in strokes {
                canvas.draw_thick_line(from, to, width, Ink::Black);
            }
        }
    }

    /// [`draw_facing`](Self::draw_facing) on the installed host, as XPUI's
    /// own bar draws it.
    pub(crate) fn draw_on_host(rect: Rect, right: bool) {
        #[cfg(not(xpui_static_host))]
        Self::draw_facing(crate::host::current(), rect, right);
        #[cfg(xpui_static_host)]
        Self::draw_facing(&crate::host::current(), rect, right);
    }
}

/// The three strokes of an arrow in the square at the top left of `rect`,
/// and their width: the shaft first, then the head's upper and lower
/// strokes, all from the tip. `None` below an 8-pixel edge.
fn strokes(rect: Rect, right: bool) -> Option<(i32, [(Point, Point); 3])> {
    let edge = rect.height().min(rect.width());
    if edge < 8 {
        return None;
    }
    let width = BackArrow::stroke_width(edge);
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
    Some((
        width,
        [
            (tip, tail),
            (tip, tip.offset(back * head, -head)),
            (tip, tip.offset(back * head, head)),
        ],
    ))
}

/// A [`BackArrow`] as one node, for the page arrows: measured and drawn as
/// the frame round a canvas it lowers to, but one entry in the type tables
/// rather than two.
pub(crate) struct ArrowMark {
    edge: i32,
    right: bool,
}

impl BackArrow {
    /// This arrow as an [`ArrowMark`], its edge settled now as `body` would.
    pub(crate) fn mark(self) -> ArrowMark {
        ArrowMark {
            edge: self.edge.unwrap_or_else(|| Font::ui().line_height()),
            right: self.right,
        }
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for ArrowMark {}
impl<M> Node<M> for ArrowMark {
    fn measure(&mut self, _: Size) {}

    fn size(&self) -> Size {
        Size::new(self.edge, self.edge)
    }

    /// Clipped to its square, as the canvas clips it, and drawn in the same
    /// thick lines: the pen's are the host's, for strokes this wide.
    fn render(&self, origin: Point) {
        let bounds = Rect {
            origin,
            size: Node::<M>::size(self),
        };
        Renderer::clip(bounds);
        BackArrow::draw_on_host(bounds, self.right);
        Renderer::clear_clip();
    }
}

impl<M> View<M> for ArrowMark {
    crate::view::primitive!(M);
}

impl<M> View<M> for BackArrow {
    fn body(self) -> impl View<M> {
        let edge = self.edge.unwrap_or_else(|| Font::ui().line_height());
        let right = self.right;
        // A square of the edge, zero included: no edge is no arrow and no
        // room, without a second type for the case.
        Modifiers::<M>::frame(
            crate::widgets::Canvas::new(move |pen: &Pen, bounds: Rect| {
                if let Some((width, strokes)) = strokes(bounds, right) {
                    for (from, to) in strokes {
                        pen.line(from, to, width, Ink::Black);
                    }
                }
            }),
            NATURAL.width(edge).height(edge),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Size;
    use crate::testing::{self, DrawOp, Node};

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
        BackArrow::draw(&testing::TestHost, Rect::new(0, 0, 27, 27));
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
            BackArrow::draw_facing(&testing::TestHost, Rect::new(0, 0, 27, 27), right);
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
        BackArrow::draw(&testing::TestHost, Rect::new(0, 0, 200, 30));
        assert_eq!(widths(), [3, 3, 3]);
    }

    #[test]
    fn it_is_as_tall_as_a_line_of_interface_text() {
        testing::install();
        testing::reset();
        let mut arrow = testing::lower::<()>(BackArrow::new());
        arrow.measure(Size::new(300, 300));
        let line = Font::ui().line_height();
        assert_eq!(arrow.size(), Size::new(line, line));
        let mut sized = testing::lower::<()>(BackArrow::new().size(40));
        sized.measure(Size::new(300, 300));
        assert_eq!(sized.size(), Size::new(40, 40));
        let mut none = testing::lower::<()>(BackArrow::new().size(0));
        none.measure(Size::new(300, 300));
        assert_eq!(none.size(), Size::ZERO, "no edge takes no room");
    }

    /// A canvas that keeps only the strokes' widths: anything else drawn on
    /// it is nothing the arrow should have drawn.
    struct Strokes(core::cell::RefCell<Vec<i32>>);

    impl Surface for Strokes {
        fn screen_size(&self) -> Size {
            Size::new(480, 800)
        }
        fn clear(&self) {}
        fn draw_text(&self, _: Point, _: &str, _: crate::host::FontId, _: crate::host::FontStyle) {}
        fn fill_rect(&self, _: Rect, _: bool) {}
        fn stroke_rect(&self, _: Rect) {}
        fn draw_line(&self, _: Point, _: Point) {}
        fn fill_rect_dither(&self, _: Rect, _: bool) {}
        fn scrim(&self, _: Rect) {}
        fn set_clip(&self, _: Option<Rect>) {}
        fn draw_image(&self, _: Point, _: &[u8], _: Size) {}
        fn draw_icon(&self, _: Point, _: crate::host::IconRef) {}
        fn icon_size(&self, _: crate::host::IconRef) -> i32 {
            0
        }
        fn draw_thick_line(&self, _: Point, _: Point, width: i32, _: Ink) {
            self.0.borrow_mut().push(width);
        }
    }

    /// The strokes land on the canvas handed in, and none on the installed
    /// host: a backend's icon set draws the arrow on itself, installed or not.
    #[test]
    fn it_draws_on_the_canvas_it_is_handed() {
        testing::install();
        testing::reset();
        let strokes = Strokes(core::cell::RefCell::new(Vec::new()));
        BackArrow::draw(&strokes, Rect::new(0, 0, 27, 27));
        assert_eq!(*strokes.0.borrow(), [3, 3, 3]);
        assert!(
            testing::ops_log().is_empty(),
            "nothing on the installed host"
        );
    }

    #[test]
    fn too_small_an_edge_draws_nothing() {
        testing::install();
        testing::reset();
        BackArrow::draw(&testing::TestHost, Rect::new(0, 0, 6, 6));
        assert!(testing::ops_log().is_empty());
    }
}
