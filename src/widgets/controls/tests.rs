//! What each control draws, and what a tap on it does.

use super::*;
use crate::geometry::{Point, Size};
use crate::host::IconRef;
use crate::layout::{Modifiers, SelectionStyle};
use crate::testing::{self, HEADER_HEIGHT};
use crate::view::engine::Seal;
use crate::view::{Interactions, Node, Trigger, View};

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
    let mut button = View::lower(Button::new("Go", 1u8), Seal);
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
    let mut button = View::lower(Button::new("Go", 1u8).style(ButtonStyle::Prominent), Seal);
    let (lines, _) = drawn(&mut button, 9);
    assert_eq!(lines[0], "shape       (10,20 52x40) capsule fill");
    assert!(lines[1].ends_with("bold white"), "{lines:?}");
    let mut plain = View::lower(Button::new("Go", 1u8).style(ButtonStyle::Plain), Seal);
    let (lines, _) = drawn(&mut plain, 9);
    assert!(lines[0].starts_with("text"), "{lines:?}");
}

#[test]
fn a_focused_button_is_highlighted_and_ringed_under_the_ring() {
    let mut button = View::lower(Button::new("Go", 1u8), Seal);
    let (lines, _) = drawn(&mut button, 0);
    assert_eq!(
        lines[0],
        "shape       (10,20 52x40) capsule fill light-grey"
    );
    assert!(
        !lines.iter().any(|line| line.contains("stroke=3")),
        "{lines:?}"
    );

    let ring = Button::new("Go", 1u8).selection_style(SelectionStyle::ring());
    let (lines, _) = drawn(&mut View::lower(ring, Seal), 0);
    assert_eq!(
        lines.last().unwrap(),
        "shape       (3,13 66x54) capsule stroke=3"
    );
}

#[test]
fn a_back_button_is_one_touch_target_that_acts_as_back() {
    let mut back = View::lower(BackButton::<u8>::new("Shelf"), Seal);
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
        lines.iter().filter(|line| line.starts_with("line")).count() == 3,
        "{lines:?}"
    );
    assert!(lines.last().unwrap().contains("\"Shelf\""));
    // Sending a message, it is still no stop on a board with keys: Back
    // reaches it.
    testing::set_has_keys(true);
    let mut sending = View::lower(BackButton::new("Shelf").on_tap(5u8), Seal);
    let (_, out) = drawn(&mut sending, 0);
    let item = &out.items()[0];
    assert_eq!(item.trigger.resolve(item.rect, 0), Some(5));
    assert_eq!(out.focusable_count(), 0, "no focus stop");
}

#[test]
fn a_badge_shows_its_state_on_the_plaque() {
    let state = |state| {
        let mut badge = View::lower(Badge::new("3").state(state), Seal);
        let (lines, _) = drawn::<u8>(&mut badge, 0);
        // The canvas's clip is its own test's; these are the plaque's.
        let lines: Vec<_> = lines
            .into_iter()
            .filter(|line| !line.starts_with("clip"))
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

/// A glyph's ink reaches the end of its advance, so the text keeps the
/// edge's width plus 2 px of paper clear across: "Not Here" in a wrong badge
/// stood against its grey band, its "e" touching it. Each state, the text
/// lies 2 px inside the innermost paper (inside the ink, for a done badge).
#[test]
fn a_badges_text_keeps_clear_of_its_edge() {
    use crate::testing::DrawOp;
    for state in [BadgeState::Todo, BadgeState::Done, BadgeState::Wrong] {
        let mut badge = View::lower(Badge::new("Not Here").state(state), Seal);
        drawn::<u8>(&mut badge, 0);
        let ops = testing::ops_log();
        let inside = ops
            .iter()
            .filter_map(|op| match op {
                DrawOp::Shape {
                    rect, stroke: None, ..
                } => Some(*rect),
                _ => None,
            })
            .next_back()
            .expect("a plaque");
        let (left, text) = ops
            .iter()
            .find_map(|op| match op {
                DrawOp::Text { origin, text, .. } => Some((origin.x, text.clone())),
                _ => None,
            })
            .expect("the text");
        let right = left + crate::host::Font::ui().bold().text_width(&text);
        assert!(
            left - inside.x() >= 2 && inside.right() - right >= 2,
            "{state:?}: text {left}..{right} in {inside:?}"
        );
    }
}

#[test]
fn a_badge_in_the_small_face_is_a_smaller_square() {
    let mut badge = View::lower(
        Badge::new("3")
            .font(crate::host::Font::ui_small())
            .state(BadgeState::Done),
        Seal,
    );
    let (lines, _) = drawn::<u8>(&mut badge, 0);
    let lines: Vec<_> = lines
        .into_iter()
        .filter(|line| !line.starts_with("clip"))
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
    let mut beside = View::lower(Label::new(icon, "Library"), Seal);
    let (lines, _) = drawn::<u8>(&mut beside, 0);
    let icon_edge = 17; // the fake answers the size asked for: the line height
    assert_eq!(
        Node::<u8>::size(&beside),
        Size::new(icon_edge + 5 + 42, icon_edge.max(17))
    );
    assert!(lines.iter().any(|line| line.contains("\"Library\"")));
    let mut over = View::lower(
        Label::new(icon, "Library").style(LabelStyle::Vertical),
        Seal,
    );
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
        let mut label = View::lower(label.style(style), Seal);
        let (lines, _) = drawn::<u8>(&mut label, 0);
        assert_eq!(Node::<u8>::size(&label), Size::new(42, 17), "{style:?}");
        assert!(
            lines[0].starts_with("text        (10,20) \"Library\""),
            "{lines:?}"
        );
    }
}

/// Any view is a label's icon, at the size it measures: a square of its
/// own, as a chrome's icon is, an `Image` or a `Text`, each a third of a
/// line (5) before the title and centred on its line. The host's `Icon`, at
/// the line height, draws what `Label::new` draws.
#[test]
fn a_label_takes_any_view_for_its_icon() {
    use crate::widgets::{Canvas, Icon, Image, Pen, Text};
    static SHELF: [u8; 3 * 24] = [0xff; 3 * 24];
    let square = Canvas::new(|_: &Pen, _| {}).sized(|_| Size::new(12, 12));
    let cases: [(Label<'_, u8>, Size, &str, &str); 3] = [
        (
            Label::with_icon("Library", square),
            Size::new(12 + 5 + 42, 17),
            "clip        (10,22 12x12)",
            "text        (27,20) \"Library\"",
        ),
        (
            Label::with_icon("Shelf", Image::new(&SHELF, 24, 24)),
            Size::new(24 + 5 + 30, 24),
            "image       (10,20) 24x24",
            "text        (39,23) \"Shelf\"",
        ),
        (
            Label::with_icon("Library", Text::new("ab")),
            Size::new(12 + 5 + 42, 17),
            "text        (10,20) \"ab\"",
            "text        (27,20) \"Library\"",
        ),
    ];
    for (label, size, icon, title) in cases {
        let mut label = View::lower(label, Seal);
        let (lines, _) = drawn::<u8>(&mut label, 0);
        assert_eq!(Node::<u8>::size(&label), size, "{lines:?}");
        assert!(lines[0].starts_with(icon), "{lines:?}");
        assert!(
            lines.iter().any(|line| line.starts_with(title)),
            "{lines:?}"
        );
    }

    let host = IconRef::new(1);
    let (new, _) = drawn::<u8>(&mut View::lower(Label::new(host, "Library"), Seal), 0);
    let icon = Icon::new(host).size(17);
    let (with_icon, _) = drawn::<u8>(&mut View::lower(Label::with_icon("Library", icon), Seal), 0);
    assert_eq!(with_icon, new);
}

/// A view icon stacks over its title as the host's does, in either style
/// a container picks, and alone when the label shows its icon only.
#[test]
fn a_label_with_a_view_icon_takes_every_style() {
    let square = || {
        crate::widgets::Canvas::new(|_: &crate::widgets::Pen, _| {}).sized(|_| Size::new(12, 12))
    };
    for (style, size) in [
        (LabelStyle::Vertical, Size::new(42, 12 + 5 + 17)),
        (LabelStyle::IconOnly, Size::new(12, 12)),
        (LabelStyle::TitleOnly, Size::new(42, 17)),
    ] {
        let label = Label::<u8>::with_icon("Library", square()).style(style);
        let mut label = View::lower(label, Seal);
        let (lines, _) = drawn::<u8>(&mut label, 0);
        assert_eq!(Node::<u8>::size(&label), size, "{style:?}: {lines:?}");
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
    // Under the ring, focus on the first: its button, its ring, then the
    // second button.
    let ring_option = SelectionStyle::ring();
    let row = HStack::controls()
        .push(Button::new("A", 1u8))
        .push(Button::new("B", 2u8));
    drawn(&mut View::lower(row.selection_style(ring_option), Seal), 0);
    let [_, ring, next] = shapes()[..] else {
        panic!("{:?}", shapes())
    };
    assert_eq!(next.x() - ring.right(), 2, "2 px between the ring and B");

    let column = VStack::controls()
        .push(Button::new("A", 1u8))
        .push(Button::new("B", 2u8));
    drawn(
        &mut View::lower(column.selection_style(ring_option), Seal),
        0,
    );
    let [_, ring, next] = shapes()[..] else {
        panic!("{:?}", shapes())
    };
    assert_eq!(next.y() - ring.bottom(), 2, "2 px between the ring and B");
}
