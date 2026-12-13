use crate::geometry::{Edges, Point, Size};
use crate::host::{Ink, Shape};
use crate::layout::{Description, Modifiers, Paint};
use crate::testing::{self, Node};
use crate::view::View;
use crate::widgets::{Button, ButtonStyle, GroupBox, Text};

/// Every outline `view` draws, as (shape, width).
fn outlines(view: impl View<u8>) -> Vec<String> {
    testing::install();
    testing::reset();
    let mut node = testing::lower(view);
    node.measure(Size::new(300, 200));
    node.render(Point::ORIGIN);
    testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| line.contains("stroke="))
        .map(|line| {
            line.split_whitespace()
                .skip(3)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

#[test]
fn a_border_outlines_a_view_without_an_outline_of_its_own() {
    assert_eq!(outlines(Text::new("a").border(2)), ["rect stroke=2"]);
    assert!(outlines(Text::new("a").border(0)).is_empty());
}

/// On a view with its own outline, the border is that outline's width:
/// 0 removes it; a modifier that keeps the bounds is no obstacle.
#[test]
fn a_border_restyles_an_outline_of_its_own() {
    let boxed = || GroupBox::new("Wi-Fi", Text::new("On"));
    assert_eq!(outlines(boxed()), ["rounded=4 stroke=1"]);
    assert_eq!(outlines(boxed().border(3)), ["rounded=4 stroke=3"]);
    assert!(outlines(boxed().border(0)).is_empty());
    assert_eq!(
        outlines(boxed().describe(Description::none()).border(2)),
        ["rounded=4 stroke=2"]
    );
    let button = || Button::new("OK", 1u8).style(ButtonStyle::Bordered);
    assert_eq!(outlines(button()), ["capsule stroke=2"]);
    assert_eq!(outlines(button().border(1)), ["capsule stroke=1"]);
    assert_eq!(outlines(button().border(4)), ["capsule stroke=4"]);
    assert!(outlines(button().border(0)).is_empty());
    let painted = Text::new("a").background(Shape::Capsule, Paint::Stroke(2, Ink::Black));
    assert_eq!(outlines(painted.border(4)), ["capsule stroke=4"]);
}

/// A padding (or a stack, or a frame) between them: the border is the
/// padded view's, added round it; the box inside keeps its own.
#[test]
fn a_border_beyond_a_padding_adds_one() {
    let padded = Modifiers::<u8>::padding(GroupBox::new("Wi-Fi", Text::new("On")), 4).border(2);
    assert_eq!(outlines(padded), ["rounded=4 stroke=1", "rect stroke=2"]);
}

/// The nearest border is the one the outline takes.
#[test]
fn the_nearest_border_wins() {
    let boxed = GroupBox::new("Wi-Fi", Text::new("On")).border(3).border(0);
    assert_eq!(outlines(boxed), ["rounded=4 stroke=3"]);
}

/// `border_edges` draws a line inside each edge it names and no other,
/// and leaves an outline of the view's own as it is.
#[test]
fn an_edge_border_draws_only_the_named_lines() {
    let text = || Text::new("ab").frame(crate::NATURAL.width(10).height(6));
    assert_eq!(
        rules(text().border_edges(Edges::BOTTOM, 1)),
        ["(0,5 10x1) filled"]
    );
    assert_eq!(
        rules(text().border_edges(Edges::TOP | Edges::TRAILING, 2)),
        ["(0,0 10x2) filled", "(8,0 2x6) filled"]
    );
    assert_eq!(
        rules(text().border_edges(Edges::HORIZONTAL, 1)),
        ["(0,0 1x6) filled", "(9,0 1x6) filled"]
    );
    assert!(rules(text().border_edges(Edges::ALL, 0)).is_empty());
    let boxed = GroupBox::new("Wi-Fi", Text::new("On")).border_edges(Edges::ALL, 2);
    assert_eq!(outlines(boxed), ["rounded=4 stroke=1"]);
}

fn rules(view: impl View<u8>) -> Vec<String> {
    testing::install();
    testing::reset();
    let mut node = testing::lower(view);
    node.measure(Size::new(300, 200));
    node.render(Point::ORIGIN);
    testing::ops_log()
        .iter()
        .map(|op| op.to_line())
        .filter(|line| line.starts_with("rect "))
        .map(|line| {
            line.split_whitespace()
                .skip(1)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}
