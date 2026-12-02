//! The default shape drawing, checked pixel by pixel on a canvas that only
//! has rectangles and lines.

use core::cell::RefCell;

use super::{Ink, Shape, isqrt};
use crate::geometry::{Point, Rect, Size};
use crate::host::{Canvas, FontId, FontStyle, IconRef};

const SIDE: i32 = 48;

/// A 48×48 panel of ink and paper that implements only what `Canvas`
/// requires, so every shape goes through the defaults.
struct Pixels(RefCell<[[u8; SIDE as usize]; SIDE as usize]>);

/// A pixel's value: paper, ink, or one parity of dither.
const PAPER: u8 = 0;
const INK: u8 = 1;
const GREY: u8 = 2;

impl Pixels {
    fn new() -> Self {
        Pixels(RefCell::new([[PAPER; SIDE as usize]; SIDE as usize]))
    }

    fn at(&self, x: i32, y: i32) -> u8 {
        self.0.borrow()[y as usize][x as usize]
    }

    fn paint(&self, rect: Rect, value: u8) {
        let mut pixels = self.0.borrow_mut();
        for y in rect.y().max(0)..rect.bottom().min(SIDE) {
            for x in rect.x().max(0)..rect.right().min(SIDE) {
                pixels[y as usize][x as usize] = value;
            }
        }
    }

    fn inked(&self) -> usize {
        self.0
            .borrow()
            .iter()
            .flatten()
            .filter(|&&p| p == INK)
            .count()
    }

    fn row(&self, y: i32) -> usize {
        (0..SIDE).filter(|&x| self.at(x, y) == INK).count()
    }
}

impl Canvas for Pixels {
    fn screen_size(&self) -> Size {
        Size::new(SIDE, SIDE)
    }
    fn clear(&self) {
        self.paint(Rect::new(0, 0, SIDE, SIDE), PAPER);
    }
    fn draw_text(&self, _: Point, _: &str, _: FontId, _: FontStyle) {}
    fn fill_rect(&self, rect: Rect, black: bool) {
        self.paint(rect, if black { INK } else { PAPER });
    }
    fn stroke_rect(&self, _: Rect) {}
    fn draw_line(&self, from: Point, to: Point) {
        // Enough of Bresenham for the straight and diagonal lines tested.
        let (dx, dy) = ((to.x - from.x).signum(), (to.y - from.y).signum());
        let mut at = from;
        loop {
            self.paint(Rect::new(at.x, at.y, 1, 1), INK);
            if at == to {
                break;
            }
            at = at.offset(dx, dy);
        }
    }
    fn fill_rect_dither(&self, rect: Rect, _: bool) {
        self.paint(rect, GREY);
    }
    fn scrim(&self, _: Rect) {}
    fn set_clip(&self, _: Option<Rect>) {}
    fn draw_image(&self, _: Point, _: &[u8], _: Size) {}
    fn draw_icon(&self, _: Point, _: IconRef) {}
    fn icon_size(&self, _: IconRef) -> i32 {
        0
    }
}

#[test]
fn the_square_root_rounds_down() {
    for value in 0..2000 {
        let root = isqrt(value);
        assert!(
            root * root <= value && (root + 1) * (root + 1) > value,
            "{value}"
        );
    }
}

#[test]
fn a_filled_rect_is_every_pixel_of_it() {
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(2, 3, 10, 5), Shape::Rect, Ink::Black);
    assert_eq!(canvas.inked(), 50);
}

#[test]
fn a_rounded_fill_leaves_its_corners_and_fills_its_middle() {
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(0, 0, 40, 20), Shape::Rounded(8), Ink::Black);
    assert_eq!(canvas.at(0, 0), PAPER, "the corner is cut");
    assert_eq!(canvas.at(39, 19), PAPER, "every corner is cut");
    assert_eq!(canvas.row(10), 40, "the middle runs edge to edge");
    assert!(
        canvas.row(0) < 40 && canvas.row(0) > 0,
        "the top row is shortened"
    );
    assert_eq!(canvas.row(0), canvas.row(19), "top and bottom agree");
}

#[test]
fn a_circle_is_round_and_centred_in_a_wide_rect() {
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(0, 0, 40, 20), Shape::Circle, Ink::Black);
    assert_eq!(
        canvas.at(0, 10),
        PAPER,
        "the circle sits on the centred square"
    );
    assert_eq!(canvas.at(10, 10), INK);
    assert_eq!(canvas.row(10), 20, "a diameter across the middle");
    let area = canvas.inked() as i32;
    // π r² for r = 10 is 314; a pixel circle lands close to it.
    assert!((290..=330).contains(&area), "area {area}");
}

#[test]
fn a_capsule_has_round_ends_and_a_straight_middle() {
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(0, 0, 40, 12), Shape::Capsule, Ink::Black);
    assert_eq!(canvas.at(0, 0), PAPER);
    assert_eq!(
        canvas.at(20, 0),
        INK,
        "the top edge is straight between the ends"
    );
    assert_eq!(
        canvas.at(0, 6),
        INK,
        "the ends reach the sides at mid-height"
    );
}

#[test]
fn a_stroke_is_hollow_and_as_wide_as_asked() {
    let canvas = Pixels::new();
    canvas.stroke_shape(Rect::new(0, 0, 40, 30), Shape::Rounded(10), 3, Ink::Black);
    assert_eq!(canvas.at(20, 15), PAPER, "the middle is not filled");
    assert_eq!(canvas.row(15), 6, "two sides, three pixels each");
    assert_eq!(
        (0..30).filter(|&y| canvas.at(20, y) == INK).count(),
        6,
        "top and bottom, three pixels each"
    );
    assert_eq!(canvas.at(0, 0), PAPER, "the outer corner is still round");
}

#[test]
fn a_stroke_wider_than_the_shape_fills_it() {
    let canvas = Pixels::new();
    canvas.stroke_shape(Rect::new(0, 0, 6, 6), Shape::Rect, 3, Ink::Black);
    assert_eq!(canvas.inked(), 36);
}

#[test]
fn grey_and_white_inks_reach_the_right_primitive() {
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(0, 0, 10, 10), Shape::Rect, Ink::Black);
    canvas.fill_shape(Rect::new(0, 0, 10, 10), Shape::Capsule, Ink::Grey);
    assert_eq!(canvas.at(5, 5), GREY);
    canvas.fill_shape(Rect::new(0, 0, 10, 10), Shape::Rect, Ink::White);
    assert_eq!(canvas.inked(), 0);
}

#[test]
fn a_thick_line_is_as_many_pixels_across_as_its_width() {
    let canvas = Pixels::new();
    canvas.draw_thick_line(Point::new(4, 20), Point::new(40, 20), 3, Ink::Black);
    assert_eq!(
        (0..SIDE).filter(|&y| canvas.at(10, y) == INK).count(),
        3,
        "a horizontal line widens vertically"
    );
    let canvas = Pixels::new();
    canvas.draw_thick_line(Point::new(20, 4), Point::new(20, 40), 4, Ink::Black);
    assert_eq!(canvas.row(10), 4, "a vertical line widens sideways");
}

#[test]
fn a_triangle_covers_its_corners_and_nothing_outside_them() {
    let canvas = Pixels::new();
    let (a, b, c) = (Point::new(4, 4), Point::new(40, 4), Point::new(4, 40));
    canvas.fill_triangle(c, a, b, Ink::Black);
    for corner in [a, b, c] {
        assert_eq!(canvas.at(corner.x, corner.y), INK, "{corner:?}");
    }
    assert_eq!(canvas.at(10, 10), INK, "the inside");
    assert_eq!(canvas.at(38, 38), PAPER, "past the long edge");
    assert_eq!(canvas.row(4), 37, "the flat top edge, both ends included");
    assert_eq!(canvas.row(40), 1, "the bottom corner is a point");
}

#[test]
fn a_flat_triangle_is_one_row() {
    let canvas = Pixels::new();
    canvas.fill_triangle(
        Point::new(2, 9),
        Point::new(20, 9),
        Point::new(11, 9),
        Ink::Black,
    );
    assert_eq!(canvas.inked(), 19);
}

#[test]
fn an_empty_rect_draws_nothing() {
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(5, 5, 0, 10), Shape::Capsule, Ink::Black);
    canvas.stroke_shape(Rect::new(5, 5, 10, -3), Shape::Circle, 2, Ink::Black);
    assert_eq!(canvas.inked(), 0);
}

#[test]
fn the_renderer_hands_each_primitive_to_the_host_whole() {
    use crate::host::Renderer;
    use crate::testing;

    testing::install();
    testing::reset();
    let rect = Rect::new(4, 4, 30, 12);
    Renderer::fill_shape(rect, Shape::Capsule, Ink::Black);
    Renderer::stroke_shape(rect, Shape::Rounded(3), 2, Ink::Grey);
    Renderer::draw_thick_line(Point::new(0, 0), Point::new(9, 9), 3, Ink::Grey);
    Renderer::fill_triangle(
        Point::new(0, 0),
        Point::new(4, 0),
        Point::new(0, 4),
        Ink::White,
    );
    Renderer::draw_text_ink(
        Point::new(1, 2),
        "Go",
        FontId(1),
        FontStyle::Bold,
        Ink::White,
    );

    let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    assert_eq!(
        lines,
        [
            "shape       (4,4 30x12) capsule fill",
            "shape       (4,4 30x12) rounded=3 stroke=2 grey",
            "line        (0,0) -> (9,9) width=3 grey",
            "triangle    (0,0) (4,0) (0,4) white",
            "text        (1,2) \"Go\" font=1 bold white",
        ],
        "a backend that overrides a primitive is handed the shape, not rows of it"
    );
}

#[test]
fn a_flat_bottom_edge_is_whole_in_any_corner_order() {
    // The second half of a square's fan: the flat edge is the bottom one.
    let orders = [
        [(10, 10), (18, 18), (10, 18)],
        [(10, 10), (10, 18), (18, 18)],
        [(18, 18), (10, 18), (10, 10)],
    ];
    for corners in orders {
        let canvas = Pixels::new();
        let [a, b, c] = corners.map(|(x, y)| Point::new(x, y));
        canvas.fill_triangle(a, b, c, Ink::Black);
        assert_eq!(canvas.row(18), 9, "{corners:?}");
        assert_eq!(canvas.inked(), 45, "{corners:?}: one to nine, row by row");
    }
}

#[test]
fn a_stroke_wider_than_any_shape_is_its_fill_not_an_overflow() {
    let canvas = Pixels::new();
    canvas.stroke_shape(Rect::new(4, 4, 10, 6), Shape::Rect, i32::MAX, Ink::Black);
    assert_eq!(canvas.inked(), 60, "the whole rect");
}

#[test]
fn a_thick_line_in_white_or_grey_paints_in_that_ink() {
    // Ink the whole square first: a white line shows as the paper it leaves.
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(0, 0, SIDE, SIDE), Shape::Rect, Ink::Black);
    canvas.draw_thick_line(Point::new(4, 20), Point::new(40, 20), 3, Ink::White);
    assert_eq!(
        (0..SIDE).filter(|&y| canvas.at(10, y) != INK).count(),
        3,
        "three rows of paper across"
    );
    assert_eq!(canvas.at(40, 20), canvas.at(4, 21), "both ends painted");
    assert!(canvas.at(4, 20) != INK);

    let canvas = Pixels::new();
    canvas.draw_thick_line(Point::new(0, 30), Point::new(30, 0), 2, Ink::Grey);
    let painted = (0..SIDE)
        .flat_map(|y| (0..SIDE).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.at(x, y) == GREY)
        .count();
    assert!(
        painted >= 31,
        "every pixel along the diagonal, in grey: {painted}"
    );
    assert_eq!(canvas.inked(), 0, "and no plain ink");
}

#[test]
fn a_line_in_grey_takes_one_pixel_a_column_with_both_ends() {
    let canvas = Pixels::new();
    canvas.fill_shape(Rect::new(0, 0, SIDE, SIDE), Shape::Rect, Ink::Black);
    canvas.draw_thick_line(Point::new(0, 0), Point::new(4, 2), 1, Ink::White);
    let paper: Vec<_> = (0..SIDE)
        .flat_map(|y| (0..SIDE).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.at(x, y) != INK)
        .collect();
    // Ties step diagonally, so the line is symmetric about its middle.
    assert_eq!(paper, [(0, 0), (1, 1), (2, 1), (3, 2), (4, 2)]);
}
