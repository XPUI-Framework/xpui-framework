//! How a ZStack sizes, places and orders its children.

use super::*;
use crate::NATURAL;
use crate::layout::Modifiers;
use crate::testing;
use crate::view::InputMask;
use crate::{Rectangle, Text};

#[test]
fn it_is_as_large_as_its_largest_child_and_centres_the_rest() {
    testing::install();
    testing::reset();
    let mut stack: ZStack<()> = zstack![
        Modifiers::<()>::frame(Rectangle::new(), NATURAL.width(40).height(20)),
        Text::new("ab"),
    ];
    stack.measure(Size::new(300, 300));
    assert_eq!(stack.size(), Size::new(40, 20));
    stack.render(Point::new(100, 100));
    let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    // "ab" is 12x17 in a 40x20 box: 14 across, 1 down.
    assert_eq!(lines[0], "shape       (100,100 40x20) rect fill");
    assert!(
        lines[1].starts_with("text        (114,101) \"ab\""),
        "{lines:?}"
    );
}

#[test]
fn an_alignment_moves_every_child() {
    testing::install();
    testing::reset();
    let mut stack: ZStack<()> = zstack![
        Modifiers::<()>::frame(Rectangle::new(), NATURAL.width(40).height(20)),
        Text::new("ab"),
    ]
    .align(Alignment2D::BOTTOM_TRAILING);
    stack.measure(Size::new(300, 300));
    stack.render(Point::ORIGIN);
    let lines: Vec<_> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    assert!(lines[1].starts_with("text        (28,3)"), "{lines:?}");
}

#[test]
fn the_front_child_is_declared_last() {
    testing::install();
    let mut stack: ZStack<u8> = zstack![
        Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(200).height(100)).on_tap(1),
        Modifiers::<u8>::frame(Text::new("x"), NATURAL.width(50).height(50)).on_tap(2),
    ];
    stack.measure(Size::new(300, 300));
    let mut out = Interactions::new(0);
    stack.interactions(Point::ORIGIN, &mut out);
    let order: Vec<_> = out
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::TAP))
        .map(|item| item.rect)
        .collect();
    assert_eq!(order.len(), 2);
    assert_eq!(order[1].width(), 50, "the front one comes last");
}

#[test]
fn alignment_offsets_are_never_negative() {
    assert_eq!(
        Alignment2D::CENTER.offset(Size::new(10, 10), Size::new(30, 30)),
        Point::ORIGIN
    );
    assert_eq!(
        Alignment2D::TOP.offset(Size::new(30, 10), Size::new(10, 10)),
        Point::new(10, 0)
    );
}
