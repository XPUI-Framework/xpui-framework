//! Sizes and segments.

use super::SegmentDigits;
use crate::geometry::{Point, Size};
use crate::host::Ink;
use crate::layout::UNBOUNDED;
use crate::testing;
use crate::view::View;

fn drawn(mut digits: SegmentDigits, offered: Size) -> (Size, Vec<String>) {
    testing::install();
    testing::reset();
    View::<()>::measure(&mut digits, offered);
    View::<()>::render(&digits, Point::new(0, 0));
    let lines = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (View::<()>::size(&digits), lines)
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
fn nothing_offered_draws_nothing() {
    let (size, lines) = drawn(SegmentDigits::new(9), Size::new(0, 100));
    assert_eq!(size, Size::ZERO);
    assert!(lines.is_empty());
}
