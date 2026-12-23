//! The default lines and triangles, checked pixel by pixel on the same
//! canvas as the shapes.

use super::{GREY, INK, PAPER, Pixels, Rows, SIDE};
use crate::geometry::{Point, Rect};
use crate::host::{Ink, Shape, Surface};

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
fn a_slanted_line_is_no_thinner_than_a_straight_one() {
    // Both ways up and both ways along: across the middle, a 45 degree line
    // `width` thick crosses at least 1.4 widths of a row.
    let ends = [
        (10, 10, 34, 34),
        (34, 34, 10, 10),
        (34, 10, 10, 34),
        (10, 34, 34, 10),
    ];
    for width in 2..=6 {
        for (x1, y1, x2, y2) in ends {
            let canvas = Pixels::new();
            canvas.draw_thick_line(Point::new(x1, y1), Point::new(x2, y2), width, Ink::Black);
            let row = canvas.row(22) as i32;
            assert!(
                row * 10 >= width * 14 && row < width * 2,
                "{width} px, ({x1}, {y1}) to ({x2}, {y2}): {row} across"
            );
        }
    }
}

#[test]
fn a_thick_line_is_the_same_whichever_end_it_starts_at() {
    let picture = |from: Point, to: Point| {
        let canvas = Pixels::new();
        canvas.draw_thick_line(from, to, 3, Ink::Black);
        (0..SIDE)
            .flat_map(|y| (0..SIDE).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.at(x, y) == INK)
            .collect::<Vec<_>>()
    };
    for (x, y) in [(40, 20), (20, 40), (36, 36), (20, 20)] {
        let (from, to) = (Point::new(20, 20), Point::new(x, y));
        assert_eq!(picture(from, to), picture(to, from), "to ({x}, {y})");
    }
}

#[test]
fn two_thick_lines_that_share_an_end_close_their_corner() {
    let canvas = Pixels::new();
    let corner = Point::new(30, 30);
    canvas.draw_thick_line(Point::new(10, 30), corner, 5, Ink::Black);
    canvas.draw_thick_line(corner, Point::new(30, 10), 5, Ink::Black);
    assert_eq!(canvas.at(32, 32), INK, "the outside of the corner");
    assert_eq!(canvas.at(33, 32), PAPER, "and not past it");
}

#[test]
fn a_triangle_covers_its_corners_and_nothing_outside_them() {
    let canvas = Pixels::new();
    let (first, second, third) = (Point::new(4, 4), Point::new(40, 4), Point::new(4, 40));
    canvas.fill_triangle(third, first, second, Ink::Black);
    for corner in [first, second, third] {
        assert_eq!(canvas.at(corner.x, corner.y), INK, "{corner:?}");
    }
    assert_eq!(canvas.at(10, 10), INK, "the inside");
    assert_eq!(canvas.at(38, 38), PAPER, "past the long edge");
    assert_eq!(canvas.row(4), 37, "the flat top edge, both ends included");
    assert_eq!(canvas.row(40), 1, "the bottom corner is a point");
}

#[test]
fn a_triangle_far_off_the_screen_costs_only_the_rows_on_it() {
    let rows = Rows(core::cell::Cell::new(0));
    rows.fill_triangle(
        Point::new(0, -40_000),
        Point::new(20, 40_000),
        Point::new(0, 40_000),
        Ink::Black,
    );
    assert_eq!(rows.0.get(), SIDE as u32, "one span a screen row");

    // And what shows is the same as before the cut.
    let canvas = Pixels::new();
    canvas.fill_triangle(
        Point::new(4, -100),
        Point::new(40, 100),
        Point::new(4, 100),
        Ink::Black,
    );
    let expected = |y: i32| (4 + 36 * (y + 100) / 200) - 4 + 1;
    for y in [0, 20, SIDE - 1] {
        assert_eq!(canvas.row(y), expected(y) as usize, "row {y}");
    }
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
fn a_flat_bottom_edge_is_whole_in_any_corner_order() {
    // The second half of a square's fan: the flat edge is the bottom one.
    let orders = [
        [(10, 10), (18, 18), (10, 18)],
        [(10, 10), (10, 18), (18, 18)],
        [(18, 18), (10, 18), (10, 10)],
    ];
    for corners in orders {
        let canvas = Pixels::new();
        let [first, second, third] = corners.map(|(x, y)| Point::new(x, y));
        canvas.fill_triangle(first, second, third, Ink::Black);
        assert_eq!(canvas.row(18), 9, "{corners:?}");
        assert_eq!(canvas.inked(), 45, "{corners:?}: one to nine, row by row");
    }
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
