//! Padding and margin: an amount on every edge, per edge, or on a set of
//! edges.

use crate::geometry::{Edges, Insets, Point, Rect, Size};
use crate::layout::{Modifiers, NATURAL};
use crate::testing;
use crate::view::{Interactions, Node, View};
use crate::widgets::Rectangle;

/// Where a 10 x 6 rectangle lands in `view`, and `view`'s size.
fn placed(view: impl View<u8>) -> (Rect, Size) {
    testing::install();
    testing::reset();
    let mut node = testing::lower(view);
    node.measure(Size::new(300, 300));
    node.render(Point::ORIGIN);
    let ops = testing::ops_log();
    let Some(testing::DrawOp::Shape { rect, .. }) = ops.first() else {
        panic!("the rectangle: {ops:?}");
    };
    (*rect, node.size())
}

fn block() -> impl View<u8> {
    Rectangle::new().frame(NATURAL.width(10).height(6))
}

#[test]
fn padding_takes_one_amount_or_one_per_edge() {
    assert_eq!(
        placed(block().padding(3)),
        (Rect::new(3, 3, 10, 6), Size::new(16, 12))
    );
    let uneven = Insets {
        top: 1,
        right: 2,
        bottom: 3,
        left: 4,
    };
    assert_eq!(
        placed(block().padding(uneven)),
        (Rect::new(4, 1, 10, 6), Size::new(16, 10))
    );
}

/// `padding_edges` and `margin_edges` put the amount on the named edges
/// only: leading is the left, trailing the right.
#[test]
fn padding_edges_and_margin_edges_pad_only_the_named_edges() {
    let edges = |view, at: (i32, i32), size: (i32, i32)| {
        assert_eq!(
            placed(view),
            (Rect::new(at.0, at.1, 10, 6), Size::new(size.0, size.1))
        );
    };
    edges(block().padding_edges(Edges::TOP, 4), (0, 4), (10, 10));
    edges(block().padding_edges(Edges::LEADING, 4), (4, 0), (14, 6));
    edges(
        block().padding_edges(Edges::BOTTOM | Edges::TRAILING, 4),
        (0, 0),
        (14, 10),
    );
    edges(block().padding_edges(Edges::HORIZONTAL, 5), (5, 0), (20, 6));
    edges(block().margin_edges(Edges::VERTICAL, 8), (0, 8), (10, 22));
    edges(block().margin_edges(Edges::ALL, 2), (2, 2), (14, 10));
    edges(block().margin(1), (1, 1), (12, 8));
}

/// A margin is room outside a control: a tap there reaches nothing, and the
/// control's own area is where it was.
#[test]
fn a_margin_is_not_tappable() {
    let tappable =
        || Modifiers::<u8>::on_tap(Rectangle::new().frame(NATURAL.width(60).height(50)), 1);
    let areas = |view: &mut dyn Node<u8>| {
        view.measure(Size::new(300, 300));
        let mut out = Interactions::new(0);
        view.interactions(Point::ORIGIN, &mut out);
        out.items().iter().map(|item| item.rect).collect::<Vec<_>>()
    };
    testing::install();
    let bare = areas(&mut testing::lower(tappable()));
    let margined = areas(&mut testing::lower(tappable().margin(20)));
    assert_eq!(bare, [Rect::new(0, 0, 60, 50)]);
    assert_eq!(margined, [Rect::new(20, 20, 60, 50)]);
}
