//! The frame: SwiftUI's sizing for each bound, what beats what, where an
//! overflowing child sits, when it is flexible, and that the three ways to
//! write one are one frame.

use super::frame::sealed::FrameSpec;
use super::*;
use crate::geometry::{Point, Size};
use crate::layout::Alignment2D;
use crate::testing;
use crate::view::{Interactions, View};
use crate::{INFINITY, NATURAL, Rectangle, frame};

/// A `width` by `height` rectangle: a child that takes exactly its size,
/// whatever it is offered.
fn block(width: i32, height: i32) -> impl View<u8> {
    Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(width).height(height))
}

/// `view` measured in `offered`: its size, and what it drew at the origin.
fn laid_out(view: impl View<u8>, offered: Size) -> (Size, Vec<String>) {
    testing::install();
    testing::reset();
    let mut node = testing::lower(view);
    node.measure(offered);
    let mut out = Interactions::new(0);
    node.interactions(Point::ORIGIN, &mut out);
    node.render(Point::ORIGIN);
    let drawn = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (node.size(), drawn)
}

fn size(view: impl View<u8>, offered: Size) -> Size {
    laid_out(view, offered).0
}

fn flexible(view: impl View<u8>) -> bool {
    testing::install();
    testing::lower(view).stacking().flexible
}

const OFFER: Size = Size {
    width: 200,
    height: 100,
};

/// SwiftUI's `minWidth`: the child's size, raised to the least, and no
/// further than the offer; a child wider than the offer is held to it.
#[test]
fn a_min_width_raises_the_child_to_it_and_no_further_than_the_offer() {
    let at_least = |least: i32, child: i32| {
        size(block(child, 10).frame(NATURAL.min_width(least)), OFFER).width
    };
    assert_eq!(at_least(50, 20), 50, "raised to the least");
    assert_eq!(at_least(50, 80), 80, "a wider child is its own width");
    assert_eq!(at_least(50, 300), 200, "no wider than the offer");
    assert_eq!(
        at_least(300, 20),
        300,
        "a least past the offer is the least"
    );
}

/// SwiftUI's `maxWidth`: the offer, held to the most; a child wider than
/// the most overflows it.
#[test]
fn a_max_width_takes_the_offer_up_to_it() {
    let at_most =
        |most: i32, child: i32| size(block(child, 10).frame(NATURAL.max_width(most)), OFFER).width;
    assert_eq!(at_most(300, 20), 200, "the offer, under the most");
    assert_eq!(at_most(80, 20), 80, "the most, under the offer");
    assert_eq!(at_most(80, 120), 80, "a wider child overflows it");
    assert_eq!(at_most(INFINITY, 20), 200, "INFINITY is all the offer");
    let tall = block(10, 300).frame(NATURAL.max_width(80));
    assert_eq!(
        size(tall, OFFER),
        Size::new(80, 300),
        "the axis it does not bound is the child's, past the offer too"
    );
}

/// The same rules down.
#[test]
fn a_min_and_max_height_bound_as_the_widths_do() {
    let tall = |frame: BoundedFrame, child: i32| size(block(10, child).frame(frame), OFFER).height;
    assert_eq!(tall(NATURAL.min_height(50), 20), 50);
    assert_eq!(tall(NATURAL.min_height(50), 300), 100);
    assert_eq!(tall(NATURAL.max_height(80), 20), 80);
    assert_eq!(tall(NATURAL.max_height(INFINITY), 20), 100);
    assert_eq!(tall(NATURAL.min_height(30).max_height(60), 45), 60);
}

/// What a bounded frame offers its child: the offer, held between the least
/// and the most.
#[test]
fn a_bounded_frame_offers_the_offer_held_between_its_bounds() {
    let offered = |frame: BoundedFrame| size(Rectangle::new().frame(frame), OFFER);
    assert_eq!(offered(NATURAL.max_width(80)), Size::new(80, 100));
    assert_eq!(offered(NATURAL.min_width(300)), Size::new(300, 100));
}

/// Under a scroll view's offer there is no room to take: a most of
/// `INFINITY` is the child's own size.
#[test]
fn under_an_unbounded_offer_infinity_is_the_childs_size() {
    let scrolled = Size::new(200, INFINITY);
    let fill = NATURAL.max_width(INFINITY).max_height(INFINITY);
    assert_eq!(
        size(block(20, 30).frame(fill), scrolled),
        Size::new(200, 30)
    );
}

/// `width` and `height` beat the least and most of their axis, `INFINITY`
/// included: the frame is the fixed size and not flexible.
#[test]
fn a_fixed_size_beats_infinity() {
    let fixed = || block(20, 10).frame(NATURAL.width(60).max_width(INFINITY).min_width(100));
    assert_eq!(size(fixed(), OFFER), Size::new(60, 10));
    assert!(!flexible(fixed()));
    let written = Frame {
        height: 30,
        max_height: INFINITY,
        ..NATURAL
    };
    assert_eq!(size(block(20, 10).frame(written), OFFER), Size::new(20, 30));
}

/// Zero is a size: a frame of width zero is zero wide.
#[test]
fn a_width_of_zero_is_zero() {
    assert_eq!(
        size(block(20, 10).frame(NATURAL.width(0)), OFFER),
        Size::new(0, 10)
    );
}

/// A child bigger than its frame overflows it about the alignment: half
/// either side when centred, past the far edge when leading.
#[test]
fn a_bigger_child_overflows_about_the_alignment() {
    let at = |alignment: Alignment2D| {
        let small = NATURAL.width(20).height(20).alignment(alignment);
        let (size, drawn) = laid_out(block(40, 30).frame(small), OFFER);
        assert_eq!(size, Size::new(20, 20), "the frame keeps its size");
        drawn[0].clone()
    };
    assert_eq!(
        at(Alignment2D::CENTER),
        "shape       (-10,-5 40x30) rect fill"
    );
    assert_eq!(
        at(Alignment2D::TOP_LEADING),
        "shape       (0,0 40x30) rect fill"
    );
    assert_eq!(
        at(Alignment2D::BOTTOM_TRAILING),
        "shape       (-20,-10 40x30) rect fill"
    );
}

/// Flexible exactly when a most is `INFINITY`, in every form.
#[test]
fn a_frame_is_flexible_exactly_when_a_max_is_infinity() {
    assert!(flexible(block(1, 1).frame(NATURAL.max_width(INFINITY))));
    assert!(flexible(block(1, 1).frame(frame!(max_height: INFINITY))));
    assert!(flexible(block(1, 1).frame(Frame {
        max_width: INFINITY,
        ..NATURAL
    })));
    assert!(!flexible(block(1, 1).frame(NATURAL.max_width(300))));
    assert!(!flexible(block(1, 1).frame(NATURAL.min_width(INFINITY))));
    assert!(!flexible(block(1, 1).frame(NATURAL.width(30))));
    assert!(!flexible(block(1, 1).frame(Frame {
        min_height: 10,
        ..NATURAL
    })));
    assert!(
        !flexible(block(1, 1).flexible().frame(NATURAL.height(10))),
        "it hides its child's flexibility"
    );
}

/// A least above the most is a mistake, caught where the frame is built.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "a frame's least is above its most: 50 > 10")]
fn a_min_above_the_max_is_refused() {
    let _ = laid_out(
        block(1, 1).frame(NATURAL.min_width(50).max_width(10)),
        OFFER,
    );
}

/// The struct, the methods and the macro are one frame: the same value
/// (read through the sealed trait, as `.frame` reads it), and the same
/// pixels, fixed or bounded.
#[test]
fn the_three_forms_are_one_frame() {
    const BUILT: BoundedFrame = NATURAL
        .min_height(44)
        .max_width(120)
        .alignment(Alignment2D::BOTTOM_TRAILING);
    let written = Frame {
        min_height: 44,
        max_width: 120,
        alignment: Alignment2D::BOTTOM_TRAILING,
        ..NATURAL
    };
    let labelled = frame!(min_height: 44, max_width: 120, alignment: Alignment2D::BOTTOM_TRAILING);
    assert_eq!(BUILT.frame(), written);
    assert_eq!(labelled.frame(), written);
    let drawn = |frame| laid_out(block(30, 20).frame(frame), OFFER);
    assert_eq!(drawn(written), laid_out(block(30, 20).frame(BUILT), OFFER));
    assert_eq!(
        drawn(written),
        laid_out(block(30, 20).frame(labelled), OFFER)
    );
    let square = Frame {
        width: 44,
        height: 44,
        ..NATURAL
    };
    let fixed = laid_out(block(30, 20).frame(NATURAL.width(44).height(44)), OFFER);
    assert_eq!(laid_out(block(30, 20).frame(square), OFFER), fixed);
    assert_eq!(
        laid_out(block(30, 20).frame(frame!(width: 44, height: 44)), OFFER),
        fixed
    );
    assert_eq!(fixed.1, ["shape       (7,12 30x20) rect fill"]);
}

/// A written-out frame picks its layout when it is built: with no least
/// or most, the fixed one, which keeps a natural axis natural.
#[test]
fn a_written_frame_without_bounds_lays_out_as_a_fixed_one() {
    let written = Frame {
        height: 44,
        ..NATURAL
    };
    let (size, drawn) = laid_out(block(30, 20).frame(written), OFFER);
    assert_eq!(size, Size::new(30, 44));
    assert_eq!(drawn, ["shape       (0,12 30x20) rect fill"]);
}
