//! What each modifier adds to the view it wraps.

use super::*;
use crate::geometry::{Point, Size};
use crate::testing;
use crate::view::Interactions;
use crate::{Rectangle, Text};

fn lines(view: &mut impl View<u8>, available: Size, at: Point) -> Vec<String> {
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
    let mut badge: Overlay<Frame<Rectangle>, Text> = Modifiers::<u8>::overlay(
        Frame::new(Rectangle::new()).width(40).height(30),
        Text::new("7"),
    );
    let drawn = lines(&mut badge, Size::new(300, 300), Point::ORIGIN);
    assert_eq!(
        View::<u8>::size(&badge),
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
    let mut shaded: Overlay<Frame<Text>, Rectangle> = Modifiers::<u8>::overlay(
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
    assert_eq!(View::<u8>::size(&capped), Size::new(60, 34));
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
        let mut view = Modifiers::<u8>::frame(Text::new("x"), 50, 50)
            .on_tap(9)
            .confirmation_dialog(presented, "Restart?", ["Restart", "Keep"], |i| i as u8, 7);
        view.measure(Size::new(300, 300));
        let mut out = Interactions::new(0);
        view.interactions(Point::ORIGIN, &mut out);
        assert_eq!(out.captured_focus().is_some(), captured);
        assert_eq!(out.dismissal().is_some(), captured);
    }
}
