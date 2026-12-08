//! What each modifier adds to the view it wraps.

use super::*;
use crate::geometry::{Point, Size};
use crate::host::Ink;
use crate::testing;
use crate::view::{Element, Interactions};
use crate::{Rectangle, Text};

fn lines(view: &mut impl Node<u8>, available: Size, at: Point) -> Vec<String> {
    testing::install();
    testing::reset();
    view.measure(available);
    let mut out = Interactions::new(0);
    view.interactions(at, &mut out);
    view.render(at);
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

#[test]
fn padding_insets_on_every_side() {
    let mut padded = Modifiers::<u8>::padding(Text::new("ab"), 5);
    lines(&mut padded, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(padded.size(), Size::new(22, 27));
}

#[test]
fn a_background_is_drawn_first_and_a_border_last() {
    let mut filled =
        Modifiers::<u8>::padding(Text::new("ab"), 2).background(Shape::Capsule, Ink::Black);
    let drawn = lines(&mut filled, Size::new(300, 300), Point::new(10, 10));
    assert_eq!(drawn[0], "shape       (10,10 16x21) capsule fill");
    assert!(drawn[1].starts_with("text"));
    let mut framed = Modifiers::<u8>::border(
        Frame::new(Text::new("ab")).width(30).height(20),
        Shape::Rect,
        2,
    );
    let drawn = lines(&mut framed, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(
        drawn.last().unwrap(),
        "shape       (0,0 30x20) rect stroke=2"
    );
}

#[test]
fn an_overlay_is_offered_the_views_size_and_centred_on_it() {
    let mut badge = Modifiers::<u8>::overlay(
        Frame::new(Rectangle::new()).width(40).height(30),
        Text::new("7"),
    );
    let drawn = lines(&mut badge, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(
        Node::<u8>::size(&badge),
        Size::new(40, 30),
        "the overlay never grows it"
    );
    assert!(
        drawn[1].starts_with("text        (17,6) \"7\""),
        "{drawn:?}"
    );
}

#[test]
fn a_greedy_overlay_takes_the_views_size_not_the_space() {
    let mut shaded = Modifiers::<u8>::overlay(
        Frame::new(Text::new("ab")).width(40).height(30),
        Rectangle::new().fill(Ink::Grey),
    );
    let drawn = lines(&mut shaded, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(drawn[1], "shape       (0,0 40x30) rect fill grey");
}

#[test]
fn frame_aligned_places_the_child() {
    let mut corner =
        Modifiers::<u8>::frame_aligned(Text::new("ab"), 50, 40, Alignment2D::BOTTOM_TRAILING);
    let drawn = lines(&mut corner, Size::new(300, 300), Point::ORIGIN);
    assert!(drawn[0].starts_with("text        (38,23)"), "{drawn:?}");
}

#[test]
fn max_width_caps_what_is_offered() {
    let mut capped = Modifiers::<u8>::max_width(Text::new("the quick brown fox").wrap(), 60);
    lines(&mut capped, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(Node::<u8>::size(&capped), Size::new(60, 34));
}

/// A share of the offered width, rounded down as a half always was: 301
/// across offers 150. A share past the whole is the whole; a denominator
/// under 1 offers nothing.
#[test]
fn max_width_share_offers_a_share_of_the_width() {
    let width = |numerator: i32, denominator: i32| {
        let mut capped = Modifiers::<u8>::max_width_share(Rectangle::new(), numerator, denominator);
        lines(&mut capped, Size::new(301, 40), Point::ORIGIN);
        Node::<u8>::size(&capped).width
    };
    assert_eq!(width(1, 2), 150);
    assert_eq!(width(2, 3), 200);
    assert_eq!(width(3, 2), 301);
    assert_eq!(width(1, 0), 0);
}

/// The share is worked out in 32 bits, and agrees with the plain 64-bit sum
/// for every width a panel has and the shares a layout asks for.
#[test]
fn max_width_share_agrees_with_the_plain_sum() {
    for width in 0..=1_000 {
        for (numerator, denominator) in [(1, 2), (1, 3), (2, 3), (3, 4), (5, 7), (3, 2)] {
            let mut capped =
                Modifiers::<u8>::max_width_share(Rectangle::new(), numerator, denominator);
            Node::<u8>::measure(&mut capped, Size::new(width, 10));
            let plain = i64::from(width) * i64::from(numerator) / i64::from(denominator);
            let expected = i64::from(width).min(plain);
            assert_eq!(
                i64::from(Node::<u8>::size(&capped).width),
                expected,
                "{width} × {numerator}/{denominator}"
            );
        }
    }
}

#[test]
fn a_focus_ring_shows_only_while_focus_is_inside() {
    let mut ringed = Modifiers::<u8>::frame(Text::new("Go"), 60, 50)
        .on_tap(1)
        .focus_ring();
    let drawn = lines(&mut ringed, Size::new(300, 300), Point::new(20, 20));
    assert_eq!(
        drawn.last().unwrap(),
        "shape       (13,13 74x64) rounded=13 stroke=3"
    );

    // Focus on the second of two: the first is not ringed.
    testing::reset();
    let mut first = Modifiers::<u8>::frame(Text::new("A"), 60, 50)
        .on_tap(1)
        .focus_ring();
    let mut second = Modifiers::<u8>::frame(Text::new("B"), 60, 50).on_tap(2);
    first.measure(Size::new(300, 300));
    second.measure(Size::new(300, 300));
    let mut out = Interactions::new(1);
    first.interactions(Point::ORIGIN, &mut out);
    second.interactions(Point::new(0, 60), &mut out);
    first.render(Point::ORIGIN);
    assert!(
        testing::ops_log()
            .iter()
            .all(|op| !op.to_line().contains("stroke")),
        "not focused, no ring"
    );
}

#[test]
fn padding_fraction_insets_by_a_share_of_what_is_offered() {
    // Main's lightsout dot: a cell inset by three eighths on every side.
    let mut dot = Modifiers::<u8>::padding_fraction(Rectangle::new(), 3, 8);
    let drawn = lines(&mut dot, Size::new(81, 81), Point::new(20, 127));
    assert_eq!(drawn, ["shape       (50,157 21x21) rect fill"]);
    assert_eq!(Node::<u8>::size(&dot), Size::new(81, 81));
    // Each axis by its own extent, and the share follows the size.
    let drawn = lines(&mut dot, Size::new(40, 16), Point::ORIGIN);
    assert_eq!(drawn, ["shape       (15,6 10x4) rect fill"]);
}

#[test]
fn padding_fraction_stops_at_the_middle_and_leaves_an_unbounded_axis() {
    // The child lands in the middle, 1x0: a shape with no area, which the
    // report places and which paints nothing.
    let mut whole = Modifiers::<u8>::padding_fraction(Rectangle::new(), 9, 8);
    let drawn = lines(&mut whole, Size::new(41, 40), Point::ORIGIN);
    assert!(drawn.is_empty(), "{drawn:?}");
    #[cfg(feature = "inspect")]
    assert_eq!(
        testing::reports()[0].rect,
        crate::Rect::new(20, 20, 1, 0),
        "{:?}",
        testing::reports()
    );
    let mut none = Modifiers::<u8>::padding_fraction(Text::new("ab"), 1, 0);
    lines(&mut none, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(Node::<u8>::size(&none), Size::new(12, 17));
    let mut text = Modifiers::<u8>::padding_fraction(Text::new("ab"), 1, 4);
    let drawn = lines(&mut text, Size::new(100, crate::UNBOUNDED), Point::ORIGIN);
    assert!(drawn[0].starts_with("text        (25,0)"), "{drawn:?}");
    assert_eq!(Node::<u8>::size(&text), Size::new(62, 17));
}

#[test]
fn padding_fraction_at_most_stops_the_inset_growing() {
    // Sudoku's selection frame: a twelfth of the cell, at most 5 px.
    let mut inside = Modifiers::<u8>::padding_fraction(Rectangle::new(), 1, 12).at_most(5);
    let drawn = lines(&mut inside, Size::new(41, 41), Point::ORIGIN);
    assert_eq!(drawn, ["shape       (3,3 35x35) rect fill"]);
    let drawn = lines(&mut inside, Size::new(107, 107), Point::ORIGIN);
    assert_eq!(drawn, ["shape       (5,5 97x97) rect fill"]);
    assert_eq!(Node::<u8>::size(&inside), Size::new(107, 107));
}

#[test]
fn hidden_keeps_its_space_and_does_nothing() {
    let mut hidden = Modifiers::<u8>::frame(Text::new("x"), 50, 50)
        .on_tap(1)
        .hidden_if(true);
    testing::install();
    testing::reset();
    hidden.measure(Size::new(300, 300));
    let mut out = Interactions::new(0);
    hidden.interactions(Point::ORIGIN, &mut out);
    hidden.render(Point::ORIGIN);
    assert_eq!(hidden.size(), Size::new(50, 50));
    assert!(out.items().is_empty());
    assert!(testing::ops_log().is_empty());
}

#[test]
fn a_confirmation_dialog_captures_only_while_presented() {
    for (presented, captured) in [(true, true), (false, false)] {
        testing::install();
        let mut view = testing::lower(
            Modifiers::<u8>::frame(Text::new("x"), 50, 50)
                .on_tap(9)
                .confirmation_dialog(presented, "Restart?", ["Restart", "Keep"], |i| i as u8, 7),
        );
        view.measure(Size::new(300, 300));
        let mut out = Interactions::new(0);
        view.interactions(Point::ORIGIN, &mut out);
        assert_eq!(out.captured_focus().is_some(), captured);
        assert_eq!(out.dismissal().is_some(), captured);
    }
}

#[test]
fn padding_centred_centres_across_and_keeps_its_insets_as_floors() {
    // Nook's bookcase: numbers hang 60 px off the board's left, the case
    // 10 px off its right.
    let insets = Insets {
        top: 4,
        right: 10,
        bottom: 0,
        left: 60,
    };
    let board = || Modifiers::<u8>::frame(Rectangle::new(), 100, 100);
    let mut wide = Modifiers::<u8>::padding_centred(board(), insets);
    // Room to spare: the board in the middle of all 400 px, not of what the
    // insets leave.
    let drawn = lines(&mut wide, Size::new(400, 300), Point::new(5, 0));
    assert_eq!(drawn, ["shape       (155,4 100x100) rect fill"]);
    assert_eq!(Node::<u8>::size(&wide), Size::new(400, 104));
    // Too narrow for the middle: as far over as the left inset needs.
    let drawn = lines(&mut wide, Size::new(200, 300), Point::ORIGIN);
    assert_eq!(drawn, ["shape       (60,4 100x100) rect fill"]);
    // A large right inset holds it from the right as well.
    let right = Insets {
        left: 0,
        right: 150,
        ..insets
    };
    let mut held = Modifiers::<u8>::padding_centred(board(), right);
    let drawn = lines(&mut held, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(drawn, ["shape       (50,4 100x100) rect fill"]);
    // An unbounded width is plain padding.
    let mut open = Modifiers::<u8>::padding_centred(board(), insets);
    let drawn = lines(&mut open, Size::new(crate::UNBOUNDED, 300), Point::ORIGIN);
    assert_eq!(drawn, ["shape       (60,4 100x100) rect fill"]);
    assert_eq!(Node::<u8>::size(&open), Size::new(170, 104));
}

/// The look is painted in place of the view that holds the focus, in its
/// bounds; the other view is painted as itself, and nothing moves.
#[test]
fn a_view_takes_its_look_while_it_holds_the_focus() {
    use crate::VStack;
    testing::install();
    testing::reset();
    let row = |name: &'static str| {
        Text::new(name)
            .frame(100, 30)
            .on_tap(1u8)
            .when_focused(Text::new("focused").frame(100, 30))
    };
    let list: VStack<u8> = vstack![0; row("first"), row("second")];
    let mut node = Element::lower(list);
    node.measure(Size::new(200, 200));
    assert_eq!(node.size(), Size::new(100, 60));
    let mut out = Interactions::new(0);
    node.interactions(Point::ORIGIN, &mut out);
    assert_eq!(out.focusable_count(), 2, "the look declares nothing");
    node.render(Point::ORIGIN);
    let drawn: Vec<(String, i32)> = testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            crate::testing::DrawOp::Text { text, origin, .. } => Some((text, origin.y)),
            _ => None,
        })
        .collect();
    let rows: Vec<&str> = drawn.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(rows, ["focused", "second"]);
    assert!(drawn[0].1 < 30 && drawn[1].1 >= 30, "{drawn:?}");
}

/// A width fill takes what its neighbour leaves and places itself across it,
/// at its own height: the badge lands on the trailing edge, as a title's
/// trailing badge does. Without the fill the badge would follow the title.
#[test]
fn fill_width_takes_the_rest_of_a_row_at_its_own_height() {
    let row = |alignment: crate::layout::Alignment| {
        let title = Modifiers::<u8>::frame(Rectangle::new(), 40, 10).fill_width(alignment);
        let badge = Modifiers::<u8>::frame(Rectangle::new(), 20, 10);
        let mut row = crate::hstack![0; title, badge];
        let drawn = lines(&mut row, Size::new(300, 40), Point::ORIGIN);
        (drawn, Node::<u8>::size(&row))
    };
    let (drawn, size) = row(crate::layout::Alignment::Start);
    assert_eq!(
        drawn,
        [
            "shape       (0,0 40x10) rect fill",
            "shape       (280,0 20x10) rect fill"
        ]
    );
    assert_eq!(size, Size::new(300, 10), "its own height, not the offer");
    let (drawn, _) = row(crate::layout::Alignment::End);
    assert_eq!(drawn[0], "shape       (240,0 40x10) rect fill");
}

#[test]
fn compressible_reports_no_wider_than_offered() {
    let row = |alignment: crate::layout::Alignment, offered: i32| {
        let wide = Modifiers::<u8>::frame(Rectangle::new(), 40, 10);
        let narrow = Modifiers::<u8>::frame(Rectangle::new(), 20, 10);
        let mut row = crate::hstack![0; wide, narrow].compressible(alignment);
        let drawn = lines(&mut row, Size::new(offered, 4), Point::ORIGIN);
        (drawn, Node::<u8>::size(&row))
    };
    let (drawn, size) = row(crate::layout::Alignment::End, 50);
    assert_eq!(
        size,
        Size::new(50, 10),
        "the offer's width, the content's height"
    );
    assert_eq!(
        drawn,
        [
            "shape       (-10,0 40x10) rect fill",
            "shape       (30,0 20x10) rect fill"
        ],
        "the trailing edge kept; the rest hangs off the leading one"
    );
    let (drawn, _) = row(crate::layout::Alignment::Start, 50);
    assert_eq!(drawn[1], "shape       (40,0 20x10) rect fill");
    let (_, size) = row(crate::layout::Alignment::End, 80);
    assert_eq!(size, Size::new(60, 10), "never wider than the content");
    let (_, size) = row(crate::layout::Alignment::End, crate::layout::UNBOUNDED);
    assert_eq!(size, Size::new(60, 10), "an unbounded offer bounds nothing");
    let (drawn, size) = row(crate::layout::Alignment::End, -30);
    assert_eq!(
        size,
        Size::new(0, 10),
        "a negative offer is none: never a negative width"
    );
    assert_eq!(
        drawn[1], "shape       (-20,0 20x10) rect fill",
        "the trailing edge at its own"
    );
}
