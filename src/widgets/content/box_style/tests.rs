//! A box's style: its default, its changers, and what a group box and a
//! tile draw in one on the fake.

use super::BoxStyle;
use crate::geometry::{Point, Size};
use crate::host::Ink;
use crate::testing::{self, SPACING_SMALL};
use crate::view::{Node, View};
use crate::widgets::{GroupBox, StatTile, Text};

/// Rounder than the theme's, 2 wide and grey: every part changed.
const ROUND: BoxStyle = BoxStyle::themed().radius(8).stroke(2, Ink::Grey);

/// Every shape `view` draws offered 200 by 400 at (10, 20), as lines.
fn outlines(view: impl View<()>) -> Vec<String> {
    testing::install();
    testing::reset();
    let mut node = testing::lower::<()>(view);
    node.measure(Size::new(200, 400));
    node.render(Point::new(10, 20));
    testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| line.starts_with("shape"))
        .collect()
}

fn group(style: Option<BoxStyle>) -> GroupBox<'static, ()> {
    let group = GroupBox::new("Most read", Text::new("Middlemarch"));
    match style {
        Some(style) => group.box_style(style),
        None => group,
    }
}

fn tile(style: Option<BoxStyle>) -> StatTile<'static> {
    let tile = StatTile::new("Pages", "42");
    match style {
        Some(style) => tile.box_style(style),
        None => tile,
    }
}

#[test]
fn the_default_is_the_themes_box() {
    assert_eq!(BoxStyle::default(), BoxStyle::themed());
    let themed = BoxStyle::themed();
    assert_eq!(
        themed.corner(2 * SPACING_SMALL),
        SPACING_SMALL,
        "half the room"
    );
    assert_eq!(themed.corner(10), 5, "whatever the theme's room");
    assert_eq!(themed.outline(), (1, Ink::Black));
}

#[test]
fn each_changer_changes_its_part_only() {
    let themed = BoxStyle::themed();
    let round = themed.radius(8);
    assert_eq!(round.corner(4), 8, "the room no longer counts");
    assert_eq!(round.outline(), themed.outline(), "the stroke kept");
    let thick = themed.stroke(2, Ink::Grey);
    assert_eq!(thick.outline(), (2, Ink::Grey));
    assert_eq!(thick.corner(8), themed.corner(8), "the corners kept");
    assert_eq!(themed.stroke(1, Ink::Black), themed, "the stroke's default");
    assert_ne!(round, themed);
    assert_eq!(round.stroke(2, Ink::Grey), thick.radius(8), "in any order");
}

#[test]
fn a_radius_is_never_negative_and_a_stroke_never_thinner_than_a_pixel_nor_wrapped() {
    let themed = BoxStyle::themed();
    assert_eq!(themed.radius(0).corner(8), 0, "square");
    assert_eq!(themed.radius(-3).corner(8), 0, "below 0 is square");
    assert_eq!(themed.stroke(0, Ink::Black).outline(), (1, Ink::Black));
    assert_eq!(themed.stroke(-2, Ink::Grey).outline(), (1, Ink::Grey));
    // Kept in small fields: the largest are cut, never wrapped round.
    assert_eq!(themed.radius(i32::MAX).corner(8), i32::from(u16::MAX) - 1);
    assert_eq!(themed.stroke(i32::MAX, Ink::Black).outline().0, 256);
}

#[test]
fn a_group_box_is_outlined_in_its_style() {
    let pad = 2 * SPACING_SMALL;
    let themed = outlines(group(None));
    assert_eq!(
        themed,
        [format!(
            "shape       (10,20 200x51) rounded={} stroke=1",
            pad / 2
        )]
    );
    assert_eq!(outlines(group(Some(BoxStyle::themed()))), themed);
    assert_eq!(
        outlines(group(Some(ROUND))),
        ["shape       (10,20 200x51) rounded=8 stroke=2 grey"],
        "the same box, only its outline changed"
    );
}

#[test]
fn a_stat_tile_is_outlined_in_its_style() {
    let pad = 2 * SPACING_SMALL;
    let themed = outlines(tile(None));
    assert_eq!(
        themed,
        [format!(
            "shape       (10,20 200x58) rounded={} stroke=1",
            pad / 2
        )]
    );
    assert_eq!(outlines(tile(Some(BoxStyle::themed()))), themed);
    assert_eq!(
        outlines(tile(Some(ROUND))),
        ["shape       (10,20 200x58) rounded=8 stroke=2 grey"],
        "the same tile, only its outline changed"
    );
}
