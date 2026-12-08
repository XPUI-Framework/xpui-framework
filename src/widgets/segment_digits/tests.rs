//! Sizes and segments.

use super::SegmentDigits;
use crate::geometry::{Point, Size};
use crate::host::Ink;
use crate::layout::UNBOUNDED;
use crate::testing::{self, Node};

fn drawn(digits: SegmentDigits<()>, offered: Size) -> (Size, Vec<String>) {
    testing::install();
    testing::reset();
    let mut digits = testing::lower::<()>(digits);
    digits.measure(offered);
    digits.render(Point::new(0, 0));
    // The canvas's clip is its own test's; these are the segments.
    let lines = testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| !line.starts_with("clip"))
        .collect();
    (digits.size(), lines)
}

#[test]
fn a_fixed_digit_is_twice_as_tall_as_wide_with_a_quarter_gap() {
    let (size, lines) = drawn(SegmentDigits::new(18).digit_width(20), Size::new(1, 1));
    assert_eq!(size, Size::new(20 + 5 + 20, 40));
    // 1 lights two segments, 8 all seven.
    assert_eq!(lines.len(), 9, "{lines:?}");
    assert_eq!(
        lines[2], "rect        (25,0 20x4) filled",
        "the 8 starts a quarter digit after the 1"
    );
}

#[test]
fn it_grows_to_the_largest_size_that_fits_either_way() {
    // Tall and narrow: the width decides. 3 digits, w * 14 / 4 <= 140.
    let (size, _) = drawn(SegmentDigits::new(123), Size::new(140, 400));
    assert_eq!(size, Size::new(3 * 40 + 2 * 10, 80));
    // Wide and short: the height decides.
    let (size, _) = drawn(SegmentDigits::new(5), Size::new(400, 50));
    assert_eq!(size, Size::new(25, 50));
    // Neither bound: a line of interface text tall.
    let (size, _) = drawn(SegmentDigits::new(5), Size::new(UNBOUNDED, UNBOUNDED));
    assert_eq!(size.height, 16, "17 / 2 = 8 wide, 16 tall");
}

#[test]
fn min_digits_keeps_the_size_as_the_value_changes() {
    // Sized for 3 digits, 7 is as tall as 100 and only one digit wide.
    let (seven, _) = drawn(SegmentDigits::new(7).min_digits(3), Size::new(140, 400));
    let (hundred, _) = drawn(SegmentDigits::new(100).min_digits(3), Size::new(140, 400));
    assert_eq!(seven, Size::new(40, 80));
    assert_eq!(hundred, Size::new(140, 80));
    // More digits than reserved: sized for its own.
    let (wide, _) = drawn(SegmentDigits::new(1234).min_digits(3), Size::new(140, 400));
    assert_eq!(wide.height, 2 * (140 * 4 / 19));
    // A fixed digit width wins: min_digits changes nothing then.
    let (fixed, _) = drawn(
        SegmentDigits::new(7).min_digits(3).digit_width(20),
        Size::new(140, 400),
    );
    assert_eq!(fixed, Size::new(20, 40));
}

#[test]
fn the_ink_and_stroke_are_the_callers() {
    let digits = SegmentDigits::new(1)
        .digit_width(20)
        .stroke(6)
        .foreground(Ink::Grey);
    let (_, lines) = drawn(digits, Size::new(1, 1));
    assert_eq!(
        lines,
        [
            "rect        (14,0 6x20) dither light",
            "rect        (14,20 6x20) dither light"
        ]
        .map(String::from)
    );
}

#[test]
fn a_small_digit_keeps_its_openings() {
    // An 8 at 6 px: strokes of 2 px, where the floor of 3 would meet in the
    // middle and fill it in. From 9 px up the strokes are as they were.
    for (width, stroke) in [(6, 2), (7, 2), (8, 2), (9, 3), (15, 3), (20, 4)] {
        let (_, lines) = drawn(SegmentDigits::new(8).digit_width(width), Size::new(1, 1));
        let top = format!("rect        (0,0 {width}x{stroke}) filled");
        assert_eq!(lines[0], top, "a {width} px digit");
        assert!(width - 2 * stroke >= stroke, "an opening at {width} px");
    }
}

#[test]
fn a_stroke_fraction_keeps_the_weight_to_the_size() {
    // A third and a seventh of the width, at least 2 pixels: 14 px, a clue
    // 4 and an entry 2; 28 px, 9 and 4; 6 px, 2 and 2.
    for (width, part, whole, stroke) in [
        (14, 1, 3, 4),
        (14, 1, 7, 2),
        (28, 1, 3, 9),
        (28, 1, 7, 4),
        (6, 1, 3, 2),
        (6, 1, 7, 2),
    ] {
        let digits = SegmentDigits::new(8)
            .digit_width(width)
            .stroke_fraction(part, whole);
        let (_, lines) = drawn(digits, Size::new(1, 1));
        let top = format!("rect        (0,0 {width}x{stroke}) filled");
        assert_eq!(lines[0], top, "{part}/{whole} of {width} px");
    }
    // Never past a third, so an 8 keeps its openings; no whole, the default.
    let (_, lines) = drawn(
        SegmentDigits::new(8).digit_width(12).stroke_fraction(1, 2),
        Size::new(1, 1),
    );
    assert_eq!(lines[0], "rect        (0,0 12x4) filled");
    let (_, lines) = drawn(
        SegmentDigits::new(8).digit_width(20).stroke_fraction(1, 0),
        Size::new(1, 1),
    );
    assert_eq!(
        lines[0], "rect        (0,0 20x4) filled",
        "the default fifth"
    );
}

#[test]
fn nothing_offered_draws_nothing() {
    let (size, lines) = drawn(SegmentDigits::new(9), Size::new(0, 100));
    assert_eq!(size, Size::ZERO);
    assert!(lines.is_empty(), "{lines:?}");
}
