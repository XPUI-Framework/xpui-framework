//! What `Text` measures and draws.

use super::{Text, TextAlignment};
use crate::geometry::{Point, Size};
use crate::host::Font;
use crate::testing;
use crate::view::View;

#[test]
fn text_in_a_missing_face_never_reaches_the_host() {
    testing::install();
    testing::reset();
    let mut text = Text::new("invisible").font(Font::UNAVAILABLE);
    View::<()>::measure(&mut text, Size::new(200, 100));
    View::<()>::render(&text, Point::ORIGIN);

    assert_eq!(View::<()>::size(&text), Size::ZERO);
    assert_eq!(
        testing::unavailable_text_draws(),
        0,
        "the fake drops a draw in font 0, so only this count shows it was asked"
    );
}

#[test]
fn a_title_is_its_own_face_and_larger_than_the_interface() {
    testing::install();
    testing::reset();
    let mut ui = Text::new("42");
    let mut title = Text::new("42").font(Font::title());
    View::<()>::measure(&mut ui, Size::new(200, 100));
    View::<()>::measure(&mut title, Size::new(200, 100));
    assert_ne!(
        Font::title().id(),
        Font::ui().id(),
        "the host gave it its own face"
    );
    assert!(View::<()>::size(&title).height > View::<()>::size(&ui).height);
}

fn texts(text: &mut Text, available: Size) -> Vec<(Point, String)> {
    testing::install();
    testing::reset();
    View::<()>::measure(text, available);
    View::<()>::render(text, Point::new(10, 20));
    testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            crate::testing::DrawOp::Text { origin, text, .. } => Some((origin, text)),
            _ => None,
        })
        .collect()
}

#[test]
fn one_line_is_cut_with_an_ellipsis_to_the_width_offered() {
    // 6 px a character: 60 px holds 10, so 9 and the ellipsis.
    let mut text = Text::new("Middlemarch, a study");
    let drawn = texts(&mut text, Size::new(60, 100));
    assert_eq!(View::<()>::size(&text), Size::new(60, 17));
    assert_eq!(
        drawn,
        [
            (Point::new(10, 20), "Middlemar".into()),
            (Point::new(64, 20), "…".into())
        ]
    );
}

#[test]
fn text_that_fits_is_its_natural_width_and_drawn_whole() {
    let mut text = Text::new("Hello");
    let drawn = texts(&mut text, Size::new(300, 100));
    assert_eq!(View::<()>::size(&text), Size::new(30, 17));
    assert_eq!(drawn, [(Point::new(10, 20), "Hello".into())]);
}

#[test]
fn a_line_limit_wraps_on_words_and_cuts_the_last_line() {
    let mut text = Text::new("the quick brown fox jumps over").line_limit(2);
    let drawn = texts(&mut text, Size::new(60, 100));
    assert_eq!(View::<()>::size(&text), Size::new(60, 34), "two lines");
    assert_eq!(
        drawn,
        [
            (Point::new(10, 20), "the quick".into()),
            (Point::new(10, 37), "brown fox".into()),
            (Point::new(64, 37), "…".into()),
        ]
    );
}

#[test]
fn wrap_takes_as_many_lines_as_it_needs() {
    let mut text = Text::new("the quick brown fox jumps over").wrap();
    let drawn = texts(&mut text, Size::new(60, 100));
    assert_eq!(View::<()>::size(&text).height, 3 * 17);
    let lines: Vec<_> = drawn.iter().map(|(_, s)| s.as_str()).collect();
    assert_eq!(lines, ["the quick", "brown fox", "jumps over"]);
}

#[test]
fn wrapped_lines_are_placed_by_the_alignment() {
    let mut text = Text::new("ab cdef")
        .wrap()
        .multiline_alignment(TextAlignment::Center);
    let drawn = texts(&mut text, Size::new(30, 100));
    // "ab" is 12 wide in 30: 9 in; "cdef" is 24: 3 in.
    assert_eq!(
        drawn,
        [
            (Point::new(19, 20), "ab".into()),
            (Point::new(13, 37), "cdef".into())
        ]
    );
    let mut text = Text::new("ab cdef")
        .wrap()
        .multiline_alignment(TextAlignment::Trailing);
    let drawn = texts(&mut text, Size::new(30, 100));
    assert_eq!(drawn[0].0, Point::new(28, 20));
}

#[test]
fn a_hard_newline_cuts_a_single_line_text() {
    let mut text = Text::new("first\nsecond");
    let drawn = texts(&mut text, Size::new(300, 100));
    let lines: Vec<_> = drawn.iter().map(|(_, s)| s.as_str()).collect();
    assert_eq!(lines, ["first", "…"], "more follows, so it says so");
}

#[test]
fn foreground_ink_reaches_the_host() {
    let mut text = Text::new("Go").foreground(crate::host::Ink::White);
    testing::install();
    testing::reset();
    View::<()>::measure(&mut text, Size::new(300, 100));
    View::<()>::render(&text, Point::ORIGIN);
    let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    assert!(lines[0].ends_with("white"), "{lines:?}");
}

/// Wrapping walks the string each time; it never collects lines. The draw
/// itself is out of scope: the recording double allocates to record.
#[test]
fn wrapping_allocates_nothing() {
    use crate::testing::allocations::allocations;
    testing::install();
    let mut text = Text::new("the quick brown fox jumps over the lazy dog").line_limit(3);
    let counted = allocations(|| {
        View::<()>::measure(&mut text, Size::new(60, 100));
        let mut lines = 0;
        super::lines::for_each_line(&text, 60, |_, _| lines += 1);
        assert_eq!(lines, 3);
    });
    assert_eq!(counted, 0);
}

#[test]
fn a_cut_wrapped_text_offered_no_width_is_its_lines_wide() {
    testing::install();
    let mut text = Text::new("Line one\nLine two\nLine three").line_limit(2);
    View::<()>::measure(&mut text, Size::new(crate::layout::UNBOUNDED, 100));
    // "Line two" and its ellipsis: 8 characters and one, 6 px each.
    assert_eq!(View::<()>::size(&text), Size::new(9 * 6, 2 * 17));
}
