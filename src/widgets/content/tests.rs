//! What each value view draws, on the fake's metrics.

use super::*;
use crate::geometry::{Point, Size};
use crate::testing::{self, SPACING_SMALL};
use crate::view::View;
use crate::widgets::Text;

fn drawn<M>(view: &mut impl View<M>, offered: Size) -> (Size, Vec<String>) {
    testing::install();
    testing::reset();
    view.measure(offered);
    view.render(Point::new(10, 20));
    let lines = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (view.size(), lines)
}

fn texts(lines: &[String]) -> Vec<&String> {
    lines.iter().filter(|l| l.starts_with("text")).collect()
}

#[test]
fn a_progress_view_reserves_room_for_100_percent_and_right_aligns_its_figure() {
    let (size, lines) = drawn::<()>(&mut ProgressView::percent(7), Size::new(300, 100));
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
fn a_progress_view_figure_never_overflows_32_bits() {
    let view = ProgressView::new(3_000_000_000, 4_000_000_000);
    assert_eq!(view.percentage(), 75);
    assert_eq!(ProgressView::new(5, 0).percentage(), 0);
    assert_eq!(ProgressView::new(9, 4).percentage(), 100);
}

#[test]
fn labeled_content_puts_the_value_on_the_trailing_edge_and_cuts_the_title() {
    let mut row = LabeledContent::new("A very long title here", "1,204");
    let (size, lines) = drawn::<()>(&mut row, Size::new(100, 100));
    assert_eq!(size, Size::new(100, 17));
    let texts = texts(&lines);
    // The value is 30 wide; the title has 100 - 30 - 8 = 62 for itself and "…".
    assert!(
        texts
            .iter()
            .any(|l| l.starts_with("text        (80,20) \"1,204\"")),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|l| l.contains('…')),
        "the title was cut: {texts:?}"
    );
    // A short title leaves a gap: the value stays on the trailing edge.
    let (_, lines) = drawn::<()>(
        &mut LabeledContent::new("Pages", "1,204"),
        Size::new(100, 100),
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("text        (80,20) \"1,204\"")),
        "{lines:?}"
    );
}

#[test]
fn a_group_box_frames_its_caption_and_content() {
    let pad = 2 * SPACING_SMALL;
    let mut group =
        GroupBox::<()>::new("Reading now", Text::new("Middlemarch")).accessory(Text::new("3"));
    let (size, lines) = drawn(&mut group, Size::new(200, 400));
    let head = 17 + pad / 2;
    assert_eq!(size, Size::new(200, 2 * pad + head + 17));
    assert!(lines[0].starts_with("shape       (10,20 200x"), "{lines:?}");
    let texts = texts(&lines);
    assert!(texts.iter().any(|l| l.starts_with(&format!(
        "text        ({},{}) \"Reading now\"",
        10 + pad,
        20 + pad
    ))));
    assert!(texts.iter().any(|l| l.starts_with(&format!(
        "text        ({},{}) \"3\"",
        10 + 200 - pad - 6,
        20 + pad
    ))));
    assert!(texts.iter().any(|l| l.starts_with(&format!(
        "text        ({},{}) \"Middlemarch\"",
        10 + pad,
        20 + pad + head
    ))));
}

#[test]
fn a_stat_tile_drops_to_the_interface_font_when_its_figure_is_too_wide() {
    let mut fits = StatTile::new("Pages", "42");
    let (tall, lines) = drawn::<()>(&mut fits, Size::new(120, 400));
    assert!(
        texts(&lines)[1].contains("font=1005 bold"),
        "the display font: {lines:?}"
    );
    let mut wide = StatTile::new("Pages", "123456789012");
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
    let mut card = GroupBox::<()>::new("", Text::new("Middlemarch"));
    let (size, lines) = drawn(&mut card, Size::new(200, 400));
    assert_eq!(
        size.height,
        2 * pad + 17,
        "the padding and the content, no head"
    );
    assert_eq!(texts(&lines).len(), 1, "{lines:?}");
}
