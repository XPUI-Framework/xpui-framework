//! What each modifier adds to the view it wraps.

#[path = "frame_tests.rs"]
mod frame_tests;

use super::*;
use crate::geometry::{Point, Size};
use crate::host::Ink;
use crate::layout::Alignment2D;
use crate::testing;
use crate::view::{Interactions, View};
use crate::{INFINITY, NATURAL};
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
        Modifiers::<u8>::frame(Text::new("ab"), NATURAL.width(30).height(20)),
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
        Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(40).height(30)),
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
        Modifiers::<u8>::frame(Text::new("ab"), NATURAL.width(40).height(30)),
        Rectangle::new().fill(Ink::Grey),
    );
    let drawn = lines(&mut shaded, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(drawn[1], "shape       (0,0 40x30) rect fill grey");
}

#[test]
fn a_frame_places_the_child_by_its_alignment() {
    let corner = NATURAL
        .width(50)
        .height(40)
        .alignment(Alignment2D::BOTTOM_TRAILING);
    let mut corner = Modifiers::<u8>::frame(Text::new("ab"), corner);
    let drawn = lines(&mut corner, Size::new(300, 300), Point::ORIGIN);
    assert!(drawn[0].starts_with("text        (38,23)"), "{drawn:?}");
}

#[test]
fn a_max_width_caps_what_is_offered() {
    let text = Text::new("the quick brown fox").wrap();
    let mut capped = Modifiers::<u8>::frame(text, NATURAL.max_width(60));
    lines(&mut capped, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(Node::<u8>::size(&capped), Size::new(60, 34));
}

/// A share of the offered width, rounded down as a half always was: 301
/// across offers 150. A share past the whole is the whole; a denominator
/// under 1 offers nothing.
#[test]
fn a_width_share_offers_a_share_of_the_width() {
    let width = |numerator: i32, denominator: i32| {
        let mut capped = max_width::MaxWidth::share(Rectangle::new(), numerator, denominator);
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
fn a_width_share_agrees_with_the_plain_sum() {
    for width in 0..=1_000 {
        for (numerator, denominator) in [(1, 2), (1, 3), (2, 3), (3, 4), (5, 7), (3, 2)] {
            let mut capped = max_width::MaxWidth::share(Rectangle::new(), numerator, denominator);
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
    let mut ringed = Modifiers::<u8>::frame(Text::new("Go"), NATURAL.width(60).height(50))
        .on_tap(1)
        .focus_ring();
    let drawn = lines(&mut ringed, Size::new(300, 300), Point::new(20, 20));
    assert_eq!(
        drawn[0],
        "shape       (20,20 60x50) rounded=6 fill light-grey"
    );

    // Focus on the second of two: the first is not marked.
    testing::reset();
    let mut first = Modifiers::<u8>::frame(Text::new("A"), NATURAL.width(60).height(50))
        .on_tap(1)
        .focus_ring();
    let mut second = Modifiers::<u8>::frame(Text::new("B"), NATURAL.width(60).height(50)).on_tap(2);
    first.measure(Size::new(300, 300));
    second.measure(Size::new(300, 300));
    let mut out = Interactions::new(1);
    first.interactions(Point::ORIGIN, &mut out);
    second.interactions(Point::new(0, 60), &mut out);
    first.render(Point::ORIGIN);
    assert!(
        testing::ops_log()
            .iter()
            .all(|op| !op.to_line().contains("stroke") && !op.to_line().contains("grey")),
        "not focused, no mark"
    );
}

#[test]
fn hidden_keeps_its_space_and_does_nothing() {
    let mut hidden = super::hidden(
        Modifiers::<u8>::frame(Text::new("x"), NATURAL.width(50).height(50)).on_tap(1),
    );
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
            Modifiers::<u8>::frame(Text::new("x"), NATURAL.width(50).height(50))
                .on_tap(9)
                .confirmation_dialog(
                    presented,
                    "Restart?",
                    ["Restart", "Keep"],
                    |index| index as u8,
                    7,
                ),
        );
        view.measure(Size::new(300, 300));
        let mut out = Interactions::new(0);
        view.interactions(Point::ORIGIN, &mut out);
        assert_eq!(out.captured_focus().is_some(), captured);
        assert_eq!(out.dismissal().is_some(), captured);
    }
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
            .frame(NATURAL.width(100).height(30))
            .on_tap(1u8)
            .when_focused(Text::new("focused").frame(NATURAL.width(100).height(30)))
    };
    let list: VStack<u8> = vstack![0; row("first"), row("second")];
    let mut node = View::lower(list, Seal);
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

/// A most of `INFINITY` across takes what its neighbour leaves and places
/// its child across it, at the child's height: the badge lands on the
/// trailing edge, as a title's trailing badge does. Without the frame the
/// badge would follow the title.
#[test]
fn an_infinite_max_width_takes_the_rest_of_a_row_at_its_own_height() {
    let row = |alignment: Alignment2D| {
        let title = Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(40).height(10))
            .frame(NATURAL.max_width(INFINITY).alignment(alignment));
        let badge = Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(20).height(10));
        let mut row = crate::hstack![0; title, badge];
        let drawn = lines(&mut row, Size::new(300, 40), Point::ORIGIN);
        (drawn, Node::<u8>::size(&row))
    };
    let (drawn, size) = row(Alignment2D::LEADING);
    assert_eq!(
        drawn,
        [
            "shape       (0,0 40x10) rect fill",
            "shape       (280,0 20x10) rect fill"
        ]
    );
    assert_eq!(size, Size::new(300, 10), "its own height, not the offer");
    let (drawn, _) = row(Alignment2D::TRAILING);
    assert_eq!(drawn[0], "shape       (240,0 40x10) rect fill");
}

#[test]
fn compressible_reports_no_wider_than_offered() {
    let row = |alignment: crate::layout::Alignment, offered: i32| {
        let wide = Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(40).height(10));
        let narrow = Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(20).height(10));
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
    let (_, size) = row(crate::layout::Alignment::End, crate::layout::INFINITY);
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

/// Three 20 px squares 10 apart, the middle one tappable and shown while
/// `shown`.
fn column(shown: bool) -> impl Node<u8> {
    let square = |message: u8| {
        Modifiers::<u8>::frame(Rectangle::new(), NATURAL.width(20).height(20)).on_tap(message)
    };
    View::lower(
        crate::VStack::new(10)
            .push(square(1))
            .push(square(2).border(1).visible(shown))
            .push(square(3)),
        Seal,
    )
}

#[test]
fn an_invisible_view_takes_no_space_in_a_stack_and_draws_nothing() {
    let mut shown = column(true);
    let drawn = lines(&mut shown, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(shown.size().height, 3 * 20 + 2 * 10);
    assert_eq!(drawn.len(), 4, "three squares and a border: {drawn:?}");

    let mut gone = column(false);
    let drawn = lines(&mut gone, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(gone.size().height, 2 * 20 + 10, "no space, not even a gap");
    assert_eq!(
        drawn,
        [
            "shape       (0,0 20x20) rect fill",
            "shape       (0,30 20x20) rect fill",
        ]
    );
}

#[test]
fn a_visible_view_is_the_view_unchanged() {
    let bare = || Modifiers::<u8>::frame(Text::new("ab"), NATURAL.width(40).height(30)).border(2);
    let mut plain = View::lower(bare(), Seal);
    let mut shown = View::lower(bare().visible(true), Seal);
    let at = Point::new(7, 9);
    let expected = lines(&mut plain, Size::new(300, 300), at);
    assert_eq!(lines(&mut shown, Size::new(300, 300), at), expected);
    assert_eq!(shown.size(), plain.size());
}

#[test]
fn focus_and_taps_pass_an_invisible_view_by() {
    let declared = |shown: bool| {
        let mut view = column(shown);
        testing::install();
        view.measure(Size::new(300, 300));
        let mut out = Interactions::new(0);
        view.interactions(Point::ORIGIN, &mut out);
        let messages: Vec<u8> = out
            .items()
            .iter()
            .map(|item| match item.trigger {
                crate::view::Trigger::Message(message) => message,
                _ => 0,
            })
            .collect();
        (messages, out.focusable_count())
    };
    assert_eq!(declared(true), (vec![1, 2, 3], 3));
    assert_eq!(declared(false), (vec![1, 3], 2), "the hidden stop is gone");
}

/// `on_touch` is `on_tap` on every board: a tap target and a focus stop, so
/// the keys reach it where there are keys and a tap selects it everywhere.
#[test]
// The deprecated name, called on purpose: it must still be `on_tap`.
#[allow(deprecated)]
fn on_touch_is_a_focus_stop_on_every_board() {
    for keys in [false, true] {
        testing::install();
        testing::reset();
        testing::set_has_keys(keys);
        let mut touched = Text::new("Sun").on_touch(7u8);
        lines(&mut touched, Size::new(300, 300), Point::ORIGIN);
        let mut out = Interactions::new(0);
        touched.interactions(Point::ORIGIN, &mut out);
        let item = &out.items()[0];
        assert!(item.mask.contains(InputMask::DEFAULT), "keys: {keys}");
        assert_eq!(out.focusable_count(), 1, "keys: {keys}");
    }
}
