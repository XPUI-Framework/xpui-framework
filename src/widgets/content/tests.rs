//! What each value view draws, on the fake's metrics.

use super::*;
use crate::geometry::{Point, Size};
use crate::testing::{self, SPACING_SMALL};
use crate::view::Node;
use crate::widgets::Text;

fn drawn<M>(view: &mut impl Node<M>, offered: Size) -> (Size, Vec<String>) {
    testing::install();
    testing::reset();
    view.measure(offered);
    view.render(Point::new(10, 20));
    let lines = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (view.size(), lines)
}

fn texts(lines: &[String]) -> Vec<&String> {
    lines
        .iter()
        .filter(|line| line.starts_with("text"))
        .collect()
}

#[test]
fn a_progress_view_reserves_room_for_100_percent_and_right_aligns_its_figure() {
    let (size, lines) = drawn::<()>(
        &mut testing::lower(ProgressView::percent(7)),
        Size::new(300, 100),
    );
    // ui_small is 5 px a character and 14 high; "100%" is 20 wide.
    assert_eq!(size, Size::new(300, 14));
    assert!(
        lines[0].starts_with("progress    (10,24 272x6) 7/100"),
        "{lines:?}"
    );
    assert_eq!(
        *texts(&lines)[0],
        "text        (300,20) \"7%\" font=1004 regular"
    );
}

#[test]
fn a_progress_view_with_an_empty_label_is_the_bar_alone() {
    let mut bar = testing::lower::<()>(ProgressView::value(1, 4).label(""));
    let (size, lines) = drawn::<()>(&mut bar, Size::new(300, 100));
    // As tall as the bar (6 on the fake), not a small line, and as wide as
    // offered, with no room or gap kept for a figure.
    assert_eq!(size, Size::new(300, 6));
    assert!(
        lines[0].starts_with("progress    (10,20 300x6) 1/4"),
        "{lines:?}"
    );
    assert!(texts(&lines).is_empty(), "{lines:?}");
}

#[test]
fn a_progress_view_with_no_room_left_for_its_bar_draws_none() {
    // Half of 10 is the figure's room, and the gap takes the rest.
    let (_, lines) = drawn::<()>(
        &mut testing::lower(ProgressView::percent(7)),
        Size::new(10, 100),
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("progress")),
        "{lines:?}"
    );
}

#[test]
fn a_progress_view_figure_is_its_percentage_and_a_sign() {
    for percent in 0..=100 {
        assert_eq!(
            progress_view::percent_figure(percent),
            format!("{percent}%")
        );
    }
    assert_eq!(progress_view::percent_figure(-1), "0%");
    assert_eq!(progress_view::percent_figure(101), "100%");
}

/// Too narrow for the gap and the room for "100%", a progress view stays as
/// wide as it is offered.
#[test]
fn a_progress_view_is_never_wider_than_offered() {
    for width in 0..=40 {
        let mut view = testing::lower::<()>(ProgressView::percent(7));
        let (size, _) = drawn::<()>(&mut view, Size::new(width, 100));
        assert_eq!(size.width, width, "offered {width}");
    }
}

#[test]
fn a_progress_view_figure_never_overflows_32_bits() {
    let view = ProgressView::value(3_000_000_000, 4_000_000_000);
    assert_eq!(view.percentage(), 75);
    assert_eq!(ProgressView::value(5, 0).percentage(), 0);
    assert_eq!(ProgressView::value(9, 4).percentage(), 100);
}

/// With no value, a ring as tall and as wide as a line of body text: three
/// dots filled, the five before them outlined, and no figure.
#[test]
fn a_progress_view_with_no_value_is_a_ring() {
    let side = super::progress_view::Ring::side();
    let (size, lines) = drawn(
        &mut testing::lower::<()>(ProgressView::new()),
        Size::new(300, 100),
    );
    assert_eq!(size, Size::new(side, side));
    let filled = lines
        .iter()
        .filter(|line| line.contains("circle fill"))
        .count();
    let outlined = lines
        .iter()
        .filter(|line| line.contains("circle stroke=1"))
        .count();
    assert_eq!((filled, outlined), (3, 5), "{lines:?}");
    assert!(texts(&lines).is_empty(), "{lines:?}");
}

/// A step turns the inked dots one place on, clockwise: two of the three
/// stay inked and the top one joins them; eight steps go round once.
#[test]
fn a_step_moves_the_ring_s_inked_dots_on() {
    let inked = |step| {
        let ring = ProgressView::new().step(step);
        let (_, lines) = drawn(&mut testing::lower::<()>(ring), Size::new(300, 100));
        let mut inked: alloc::vec::Vec<_> = lines
            .into_iter()
            .filter(|line| line.contains("circle fill"))
            .collect();
        inked.sort();
        inked
    };
    let (still, moved) = (inked(0), inked(1));
    assert_eq!(moved.len(), 3, "{moved:?}");
    let kept = moved.iter().filter(|dot| still.contains(dot)).count();
    assert_eq!(kept, 2, "one dot on: {still:?} -> {moved:?}");
    assert_eq!(inked(8), still, "eight steps go round once");
    assert_eq!(inked(9), moved);
}

/// A ring's label goes after it.
#[test]
fn a_ring_with_a_label_has_it_after_the_ring() {
    let side = super::progress_view::Ring::side();
    let (size, lines) = drawn(
        &mut testing::lower::<()>(ProgressView::new().label("Opening")),
        Size::new(300, 100),
    );
    let label = texts(&lines);
    assert_eq!(label.len(), 1, "{lines:?}");
    assert!(size.width > side + 8, "{size:?}");
}

#[test]
fn labeled_content_puts_the_value_on_the_trailing_edge_and_cuts_the_title() {
    let mut row = testing::lower::<()>(LabeledContent::new("A very long title here", "1,204"));
    let (size, lines) = drawn::<()>(&mut row, Size::new(100, 100));
    assert_eq!(size, Size::new(100, 17));
    let texts = texts(&lines);
    // The value is 30 wide; the title has 100 - 30 - 8 = 62 for itself and "…".
    assert!(
        texts
            .iter()
            .any(|line| line.starts_with("text        (80,20) \"1,204\"")),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|line| line.contains('…')),
        "the title was cut: {texts:?}"
    );
    // A short title leaves a gap: the value stays on the trailing edge.
    let (_, lines) = drawn::<()>(
        &mut testing::lower::<()>(LabeledContent::new("Pages", "1,204")),
        Size::new(100, 100),
    );
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("text        (80,20) \"1,204\"")),
        "{lines:?}"
    );
}

/// A short title leaves its room to a long value: the value is not held to
/// half the line, and is cut only where the title begins.
#[test]
fn labeled_content_gives_a_long_value_what_a_short_title_leaves() {
    // "Port" is 24 wide; the value is cut, so it keeps twice the 8-pixel
    // gap and has 200 - 24 - 16 = 160, past half.
    let mut row = testing::lower::<()>(LabeledContent::new(
        "Port",
        "opds.example.org/catalog/root/v2/all",
    ));
    let (_, lines) = drawn::<()>(&mut row, Size::new(200, 100));
    let texts = texts(&lines);
    assert!(
        texts
            .iter()
            .any(|line| line.starts_with("text        (10,20) \"Port\"")),
        "the title whole: {texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|line| line.starts_with("text        (50,20) \"opds")),
        "the value starts a clear gap after it: {texts:?}"
    );
}

#[test]
fn labeled_content_too_narrow_for_its_gap_gives_the_gap_up() {
    // 14 wide: "On" is offered 7 and cut to a 7-wide "…", which leaves less
    // than the 8-pixel gap. The line still takes 14, and the value keeps
    // the trailing edge rather than sitting a gap past an empty title.
    let mut row = testing::lower::<()>(LabeledContent::new("Pages read", "On"));
    let (size, lines) = drawn::<()>(&mut row, Size::new(14, 100));
    assert_eq!(size, Size::new(14, 17));
    assert_eq!(
        texts(&lines),
        ["text        (17,20) \"…\" font=1003 regular"]
    );
}

#[test]
fn a_group_box_frames_its_caption_and_content() {
    let pad = 2 * SPACING_SMALL;
    let mut group = testing::lower(
        GroupBox::<()>::new("Reading now", Text::new("Middlemarch")).accessory(Text::new("3")),
    );
    let (size, lines) = drawn(&mut group, Size::new(200, 400));
    let head = 17 + pad / 2;
    assert_eq!(size, Size::new(200, 2 * pad + head + 17));
    assert!(lines[0].starts_with("shape       (10,20 200x"), "{lines:?}");
    let texts = texts(&lines);
    assert!(texts.iter().any(|line| line.starts_with(&format!(
        "text        ({},{}) \"Reading now\"",
        10 + pad,
        20 + pad
    ))));
    assert!(texts.iter().any(|line| line.starts_with(&format!(
        "text        ({},{}) \"3\"",
        10 + 200 - pad - 6,
        20 + pad
    ))));
    assert!(texts.iter().any(|line| line.starts_with(&format!(
        "text        ({},{}) \"Middlemarch\"",
        10 + pad,
        20 + pad + head
    ))));
}

#[test]
fn a_stat_tile_drops_to_the_interface_font_when_its_figure_is_too_wide() {
    let mut fits = testing::lower::<()>(StatTile::new("Pages", "42"));
    let (tall, lines) = drawn::<()>(&mut fits, Size::new(120, 400));
    assert!(
        texts(&lines)[1].contains("font=1005 bold"),
        "the display font: {lines:?}"
    );
    let mut wide = testing::lower::<()>(StatTile::new("Pages", "123456789012"));
    let (same, lines) = drawn::<()>(&mut wide, Size::new(120, 400));
    assert!(
        texts(&lines)[1].contains("font=1003 bold"),
        "the interface font: {lines:?}"
    );
    assert_eq!(tall, same, "tiles side by side stay one height");
}

#[test]
fn a_group_box_with_no_caption_is_a_card_with_no_caption_row() {
    let pad = 2 * SPACING_SMALL;
    let mut card = testing::lower(GroupBox::<()>::new("", Text::new("Middlemarch")));
    let (size, lines) = drawn(&mut card, Size::new(200, 400));
    assert_eq!(
        size.height,
        2 * pad + 17,
        "the padding and the content, no head"
    );
    assert_eq!(texts(&lines).len(), 1, "{lines:?}");
}

/// A bar and its figure are held in place, not boxed in a stack, and a
/// percentage and its room are borrowed: a page of bars puts nothing of
/// theirs on the heap. (With `inspect`, its report holds the numbers as text.)
#[test]
#[cfg(not(feature = "inspect"))]
fn a_progress_view_puts_nothing_on_the_heap() {
    use crate::testing::allocations::allocations;
    testing::install();
    let view = ProgressView::value(1, 4);
    assert_eq!(allocations(|| drop(testing::lower::<()>(view))), 0);
}
