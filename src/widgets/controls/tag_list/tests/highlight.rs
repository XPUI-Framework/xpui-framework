//! A focused tag in the highlight, the default: grey behind it, in its
//! capsule, and round it when it is on.

use alloc::vec::Vec;

use super::acting_in;
use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Shape};
use crate::testing::{self, DrawOp};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, View};
use crate::widgets::TagList;

#[test]
fn the_focused_tag_is_highlighted_and_not_ringed() {
    let (outlines, _, rings, fills) = acting_in(None, 1, false);
    assert_eq!(
        fills,
        [outlines[1]],
        "behind the third tag, the second that acts"
    );
    assert!(rings.is_empty(), "no ring");
    let (_, _, _, none) = acting_in(None, 9, false);
    assert!(none.is_empty(), "nothing focused, nothing filled");
}

/// A tag that is on is solid black: the grey goes round it, where the ring
/// would be, and its capsule lies over it.
#[test]
fn a_focused_tag_that_is_on_is_highlighted_round_it() {
    testing::install();
    testing::reset();
    let tags = TagList::new(["Science Fiction", "Classics"])
        .on_tag_tap(Some)
        .selected(0b1);
    let mut view = View::<usize>::lower(tags, Seal);
    view.measure(Size::new(400, 400));
    view.interactions(Point::ORIGIN, &mut Interactions::new(0));
    view.render(Point::ORIGIN);
    let shapes: Vec<(Rect, Ink, Option<i32>)> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Shape {
                rect,
                shape: Shape::Capsule,
                ink,
                stroke,
            } => Some((rect, ink, stroke)),
            _ => None,
        })
        .collect();
    let (grey, solid) = (shapes[0], shapes[1]);
    assert_eq!((grey.1, grey.2), (Ink::LightGrey, None), "{shapes:?}");
    assert_eq!((solid.1, solid.2), (Ink::Black, None), "{shapes:?}");
    let around = Rect::new(
        solid.0.x() - 7,
        solid.0.y() - 7,
        solid.0.width() + 14,
        solid.0.height() + 14,
    );
    assert_eq!(grey.0, around);
    assert!(!shapes.iter().any(|shape| shape.2 == Some(3)), "no ring");
}
