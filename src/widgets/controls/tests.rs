//! What each control draws, and what a tap on it does.

use super::*;
use crate::geometry::{Point, Size};
use crate::host::IconRef;
use crate::testing::{self, HEADER_HEIGHT};
use crate::view::{Element, Interactions, Node, Trigger};

fn drawn<M: Clone>(view: &mut impl Node<M>, focus: usize) -> (Vec<String>, Interactions<M>) {
    testing::install();
    testing::reset();
    view.measure(Size::new(400, 400));
    let mut out = Interactions::new(focus);
    view.interactions(Point::new(10, 20), &mut out);
    view.render(Point::new(10, 20));
    let lines = testing::ops_log().iter().map(|op| op.to_line()).collect();
    (lines, out)
}

#[test]
fn a_button_is_bar_high_and_its_label_plus_half_a_height_each_end() {
    let mut button = Element::lower(PushButton::new("Go", 1u8));
    let (lines, out) = drawn(&mut button, 9);
    // "Go" is 12 wide; the bar is 40 high.
    assert_eq!(button.size(), Size::new(12 + HEADER_HEIGHT, HEADER_HEIGHT));
    assert_eq!(lines[0], "shape       (10,20 52x40) capsule stroke=2");
    assert!(
        lines[1].starts_with("text        (30,31) \"Go\" font="),
        "{lines:?}"
    );
    let item = &out.items()[0];
    assert_eq!(item.trigger.resolve(item.rect, 0), Some(1));
}

#[test]
fn a_prominent_button_is_solid_with_light_text_and_a_plain_one_bare() {
    let mut button = Element::lower(PushButton::new("Go", 1u8).style(ButtonStyle::Prominent));
    let (lines, _) = drawn(&mut button, 9);
    assert_eq!(lines[0], "shape       (10,20 52x40) capsule fill");
    assert!(lines[1].ends_with("bold white"), "{lines:?}");
    let mut plain = Element::lower(PushButton::new("Go", 1u8).style(ButtonStyle::Plain));
    let (lines, _) = drawn(&mut plain, 9);
    assert!(lines[0].starts_with("text"), "{lines:?}");
}

#[test]
fn a_focused_button_is_ringed() {
    let mut button = Element::lower(PushButton::new("Go", 1u8));
    let (lines, _) = drawn(&mut button, 0);
    assert_eq!(
        lines.last().unwrap(),
        "shape       (3,13 66x54) capsule stroke=3"
    );
}

#[test]
fn a_back_button_is_one_touch_target_that_acts_as_back() {
    let mut back = Element::lower(BackButton::<u8>::new("Shelf"));
    let (lines, out) = drawn(&mut back, 0);
    assert_eq!(out.items().len(), 1);
    let item = &out.items()[0];
    assert!(matches!(item.trigger, Trigger::Back));
    assert!(
        !item.mask.contains(crate::view::InputMask::FOCUS),
        "no focus stop"
    );
    assert_eq!(
        item.reach().height(),
        HEADER_HEIGHT.max(testing::MIN_TOUCH_SIZE)
    );
    assert!(
        lines.iter().filter(|l| l.starts_with("line")).count() == 3,
        "{lines:?}"
    );
    assert!(lines.last().unwrap().contains("\"Shelf\""));
    let mut sending = Element::lower(BackButton::new("Shelf").on_tap(5u8));
    let (_, out) = drawn(&mut sending, 0);
    let item = &out.items()[0];
    assert_eq!(item.trigger.resolve(item.rect, 0), Some(5));
}

#[test]
fn a_badge_shows_its_state_on_the_plaque() {
    let state = |state| {
        let mut badge = Element::lower(Badge::new("3").state(state));
        let (lines, _) = drawn::<u8>(&mut badge, 0);
        // The canvas's clip is its own test's; these are the plaque's.
        let lines: Vec<_> = lines
            .into_iter()
            .filter(|l| !l.starts_with("clip"))
            .collect();
        (Node::<u8>::size(&badge), lines)
    };
    let (size, todo) = state(BadgeState::Todo);
    assert_eq!(size, Size::new(25, 25), "a single digit sits in a square");
    // An outline as an ink plaque with paper inside it, 2 px in.
    assert_eq!(todo[0], "shape       (10,20 25x25) rounded=6 fill");
    assert_eq!(todo[1], "shape       (12,22 21x21) rounded=4 fill white");
    let (_, done) = state(BadgeState::Done);
    assert_eq!(done[0], "shape       (10,20 25x25) rounded=6 fill");
    assert!(done[1].ends_with("white"));
    // Ink, a grey band 1 px in, paper 4 px in.
    let (_, wrong) = state(BadgeState::Wrong);
    assert_eq!(wrong[0], "shape       (10,20 25x25) rounded=6 fill");
    assert_eq!(wrong[1], "shape       (11,21 23x23) rounded=5 fill grey");
    assert_eq!(wrong[2], "shape       (14,24 17x17) rounded=2 fill white");
    assert!(
        wrong[3].ends_with("bold"),
        "text in ink, on paper: {wrong:?}"
    );
    // Filled, never stroked: a backend without a stroke of its own (dessen)
    // strokes in rows, two or three calls a row, where a fill is one call.
    for lines in [&todo, &done, &wrong] {
        let shapes = lines.iter().filter(|line| line.starts_with("shape"));
        assert!(
            shapes.clone().all(|line| line.contains(" fill")),
            "{lines:?}"
        );
        assert!(shapes.count() <= 3, "at most three calls: {lines:?}");
    }
}

#[test]
fn a_badge_in_the_small_face_is_a_smaller_square() {
    let mut badge = Element::lower(
        Badge::new("3")
            .font(crate::host::Font::ui_small())
            .state(BadgeState::Done),
    );
    let (lines, _) = drawn::<u8>(&mut badge, 0);
    let lines: Vec<_> = lines
        .into_iter()
        .filter(|l| !l.starts_with("clip"))
        .collect();
    let side = crate::host::Font::ui_small().line_height() + 8;
    assert!(side < 25, "smaller than the body's 25");
    assert_eq!(Node::<u8>::size(&badge), Size::new(side, side));
    assert_eq!(
        lines[0],
        alloc::format!(
            "shape       (10,20 {side}x{side}) rounded={} fill",
            side / 4
        )
    );
    // The digit as a bold Text in the small face draws it, light on the plaque.
    let mut digit = crate::widgets::Text::new("3")
        .font(crate::host::Font::ui_small())
        .bold()
        .foreground(crate::host::Ink::White);
    let (alone, _) = drawn::<u8>(&mut digit, 0);
    let face = |line: &str| {
        line.split_once(" font=")
            .map(|(_, rest)| String::from(rest))
    };
    assert_eq!(face(&lines[1]), face(&alone[0]), "{lines:?}");
}

#[test]
fn a_label_sets_its_icon_beside_or_over_its_title() {
    let icon = IconRef::new(1);
    let mut beside = Element::lower(Label::new(icon, "Library"));
    let (lines, _) = drawn::<u8>(&mut beside, 0);
    let icon_edge = 17; // the fake answers the size asked for: the line height
    assert_eq!(
        Node::<u8>::size(&beside),
        Size::new(icon_edge + 5 + 42, icon_edge.max(17))
    );
    assert!(lines.iter().any(|l| l.contains("\"Library\"")));
    let mut over = Element::lower(Label::new(icon, "Library").style(LabelStyle::Vertical));
    let (_, _) = drawn::<u8>(&mut over, 0);
    assert_eq!(
        Node::<u8>::size(&over),
        Size::new(42.max(icon_edge), icon_edge + 5 + 17)
    );
}

/// An icon that measures nothing takes no gap either: a bitmap whose bytes
/// fall short leaves the title alone, at the label's edge, in either style.
#[test]
fn a_label_without_its_icon_is_its_title_alone() {
    static SHORT: [u8; 4] = [0xff; 4];
    for style in [LabelStyle::TitleAndIcon, LabelStyle::Vertical] {
        let label = Label::image(crate::widgets::Image::new(&SHORT, 24, 24), "Library");
        let mut label = Element::lower(label.style(style));
        let (lines, _) = drawn::<u8>(&mut label, 0);
        assert_eq!(Node::<u8>::size(&label), Size::new(42, 17), "{style:?}");
        assert!(
            lines[0].starts_with("text        (10,20) \"Library\""),
            "{lines:?}"
        );
    }
}

#[test]
fn controls_in_a_controls_stack_keep_a_ring_clear_of_the_next() {
    use crate::layout::{HStack, VStack};
    use crate::testing::DrawOp;
    let shapes = || -> Vec<crate::geometry::Rect> {
        testing::ops_log()
            .into_iter()
            .filter_map(|op| match op {
                DrawOp::Shape { rect, .. } => Some(rect),
                _ => None,
            })
            .collect()
    };
    // Focus on the first: its button, its ring, then the second button.
    let mut row = HStack::controls()
        .push(PushButton::new("A", 1u8))
        .push(PushButton::new("B", 2u8));
    drawn(&mut row, 0);
    let [_, ring, next] = shapes()[..] else {
        panic!("{:?}", shapes())
    };
    assert_eq!(next.x() - ring.right(), 2, "2 px between the ring and B");

    let mut column = VStack::controls()
        .push(PushButton::new("A", 1u8))
        .push(PushButton::new("B", 2u8));
    drawn(&mut column, 0);
    let [_, ring, next] = shapes()[..] else {
        panic!("{:?}", shapes())
    };
    assert_eq!(next.y() - ring.bottom(), 2, "2 px between the ring and B");
}
