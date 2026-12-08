//! The selection style: the ring unless one is set, a fill or a frame when
//! one is, for the app or for part of a screen, and never past the room a
//! layout keeps round a control; and the app's own selection, marked in it.

use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::{IconRef, Ink, Shape};
use crate::layout::Modifiers;
use crate::testing;
use crate::view::{Element, Interactions, NO_FOCUS, Node};
use crate::widgets::Pen;
use crate::widgets::{Label, PushButton, TabBar, Text};

fn fresh() {
    testing::install();
    testing::reset();
}

/// The draw log of `view`, focused on its first stop, at `at`.
fn drawn(view: &mut impl Node<u8>, at: Point) -> Vec<String> {
    view.measure(Size::new(300, 300));
    let mut out = Interactions::new(0);
    view.interactions(at, &mut out);
    view.render(at);
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

/// A 60×50 control at (20, 20), ringed while focused.
fn ringed() -> crate::layout::FocusRing<impl Node<u8>> {
    Modifiers::<u8>::frame(Text::new("Go"), 60, 50)
        .on_tap(1)
        .focus_ring()
}

/// The ring round [`ringed`]: 7 px out, the corner grown with it.
const RING: &str = "shape       (13,13 74x64) rounded=13 stroke=3";
const AT: Point = Point { x: 20, y: 20 };

#[test]
fn the_ring_preset_draws_what_no_style_draws() {
    fresh();
    let plain = drawn(&mut ringed(), AT);
    assert_eq!(plain.last().unwrap(), RING);

    fresh();
    set_selection_style(SelectionStyle::ring());
    assert_eq!(drawn(&mut ringed(), AT), plain);
    assert_eq!(SelectionStyle::default(), SelectionStyle::ring());
}

#[test]
fn a_fill_goes_behind_the_view_and_draws_no_ring() {
    fresh();
    set_selection_style(SelectionStyle::filled(Ink::Grey));
    let lines = drawn(&mut ringed(), AT);
    assert_eq!(lines[0], "shape       (20,20 60x50) rounded=6 fill grey");
    assert!(lines[1].starts_with("text"), "the view over it: {lines:?}");
    assert!(
        !lines.iter().any(|line| line.contains("stroke")),
        "{lines:?}"
    );
}

#[test]
fn a_frame_can_sit_inside_the_view_in_a_shape_of_its_own() {
    fresh();
    let frame = SelectionStyle::ring()
        .stroke(5, Ink::Black)
        .offset(-2)
        .shape(Shape::Rect);
    set_selection_style(frame);
    let lines = drawn(&mut ringed(), AT);
    assert_eq!(
        lines.last().unwrap(),
        "shape       (22,22 56x46) rect stroke=5"
    );
}

/// Nothing touches a separator: a layout keeps 7 px round a control and 2
/// more to a rule, so a mark reaches no further than the ring does.
#[test]
fn a_mark_never_reaches_past_the_ring() {
    fresh();
    set_selection_style(SelectionStyle::ring().offset(20));
    assert_eq!(drawn(&mut ringed(), AT).last().unwrap(), RING);
}

#[test]
fn a_view_can_mark_its_selections_in_a_style_of_its_own() {
    fresh();
    set_selection_style(SelectionStyle::filled(Ink::Grey));
    let mut ring = ringed().selection_style(SelectionStyle::ring());
    let lines = drawn(&mut ring, AT);
    assert_eq!(lines.last().unwrap(), RING);
    assert!(!lines.iter().any(|line| line.contains("grey")), "{lines:?}");
    // The app's style is back once the view has painted.
    assert_eq!(storage::get(), Some(SelectionStyle::filled(Ink::Grey)));
}

#[test]
fn buttons_and_tabs_mark_their_focus_in_the_style() {
    fresh();
    set_selection_style(SelectionStyle::filled(Ink::Grey));
    let lines = drawn(&mut Element::lower(PushButton::new("Go", 1u8)), AT);
    assert!(
        lines[0].starts_with("shape       (20,20 ") && lines[0].ends_with("capsule fill grey"),
        "{lines:?}"
    );

    fresh();
    set_selection_style(SelectionStyle::filled(Ink::Grey));
    let tabs = [
        Label::new(IconRef::new(1), "A"),
        Label::new(IconRef::new(2), "B"),
    ];
    let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index as u8));
    let lines = drawn(&mut bar, Point::ORIGIN);
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.ends_with("rounded=4 fill grey"))
            .count(),
        1,
        "the focused tab alone: {lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("stroke=3")),
        "{lines:?}"
    );
}

#[test]
fn a_custom_mark_is_told_whether_the_view_holds_focus() {
    fresh();
    let seen = Rc::new(Cell::new(None));
    let told = seen.clone();
    let mut marked = Modifiers::<u8>::frame(Text::new("4"), 60, 50)
        .on_tap(1)
        .focus_mark(move |_: &Pen, bounds: Rect, focused: bool| told.set(Some((bounds, focused))));
    drawn(&mut marked, AT);
    assert_eq!(seen.get(), Some((Rect::new(20, 20, 60, 50), true)));

    marked.measure(Size::new(300, 300));
    let mut out = Interactions::new(NO_FOCUS);
    marked.interactions(AT, &mut out);
    marked.render(AT);
    assert_eq!(seen.get(), Some((Rect::new(20, 20, 60, 50), false)));
}

/// A 60×50 row the app selects or not.
fn recents(selected: bool) -> impl Node<u8> {
    Modifiers::<u8>::selected(
        Modifiers::<u8>::frame(Text::new("Recents"), 60, 50),
        selected,
    )
}

#[test]
fn an_app_selection_is_marked_on_every_board() {
    fresh();
    testing::set_has_keys(false);
    set_selection_style(SelectionStyle::filled(Ink::Grey));
    let mut row = recents(true);
    // Nothing focused: the selection is the app's, not the key focus.
    row.measure(Size::new(300, 300));
    row.interactions(AT, &mut Interactions::new(NO_FOCUS));
    row.render(AT);
    let lines: Vec<String> = testing::ops_log().iter().map(|op| op.to_line()).collect();
    assert_eq!(lines[0], "shape       (20,20 60x50) rect fill grey");

    fresh();
    let mut row = recents(false);
    assert!(
        !drawn(&mut row, AT)
            .iter()
            .any(|line| line.starts_with("shape")),
        "not selected, not marked"
    );
}

/// A style carried by the selection itself: the band behind the row, and
/// the app's style, the ring, still marking the focused button under it.
#[test]
fn a_selection_in_its_own_style_leaves_the_app_style_alone() {
    fresh();
    let band = SelectionStyle::filled(Ink::Grey).offset_edges(Insets::symmetric(0, -6));
    let row = Modifiers::<u8>::selected_in(
        Modifiers::<u8>::frame(Text::new("Recents"), 60, 50),
        true,
        band,
    );
    let mut screen = crate::layout::VStack::new(0)
        .push(row)
        .push(PushButton::new("Go", 1u8));
    let lines = drawn(&mut screen, AT);
    assert_eq!(lines[0], "shape       (20,26 60x38) rect fill grey");
    assert!(
        lines.last().unwrap().ends_with("capsule stroke=3"),
        "the button's ring: {lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.ends_with("capsule fill grey")),
        "{lines:?}"
    );

    fresh();
    let mut row = Modifiers::<u8>::selected_in(
        Modifiers::<u8>::frame(Text::new("Recents"), 60, 50),
        false,
        band,
    );
    assert!(
        !drawn(&mut row, AT)
            .iter()
            .any(|line| line.starts_with("shape")),
        "not selected, not marked"
    );
}

#[test]
fn a_selection_with_no_style_set_is_ringed() {
    fresh();
    let mut row = recents(true);
    assert_eq!(
        drawn(&mut row, AT).last().unwrap(),
        "shape       (13,13 74x64) rect stroke=3"
    );
}

/// `none()` with a mark of the view's own replaces a component's built-in one.
#[test]
fn no_style_leaves_the_mark_to_the_view() {
    fresh();
    let seen = Rc::new(Cell::new(false));
    let told = seen.clone();
    let mut button = PushButton::new("Go", 1u8)
        .focus_mark(move |_: &Pen, _: Rect, focused: bool| told.set(focused))
        .selection_style(SelectionStyle::none());
    let lines = drawn(&mut button, AT);
    assert!(seen.get(), "the view's own mark is told");
    assert!(
        !lines.iter().any(|line| line.contains("stroke=3")),
        "no ring, the button's own outline alone: {lines:?}"
    );
}

#[test]
fn a_stroke_0_wide_draws_no_outline() {
    fresh();
    set_selection_style(SelectionStyle::filled(Ink::Grey).stroke(0, Ink::Black));
    let lines = drawn(&mut ringed(), AT);
    assert!(
        !lines.iter().any(|line| line.contains("stroke")),
        "{lines:?}"
    );
    fresh();
    set_selection_style(SelectionStyle::ring().no_stroke().fill(Ink::Grey));
    let lines = drawn(&mut ringed(), AT);
    assert!(
        !lines.iter().any(|line| line.contains("stroke")),
        "{lines:?}"
    );
    assert!(lines[0].ends_with("fill grey"), "{lines:?}");
}

#[test]
fn a_mark_can_be_offset_side_by_side() {
    fresh();
    let edges = Insets {
        top: 0,
        right: 2,
        bottom: -1,
        left: 20,
    };
    set_selection_style(
        SelectionStyle::none()
            .stroke(2, Ink::Black)
            .offset_edges(edges),
    );
    let lines = drawn(&mut ringed(), AT);
    assert_eq!(
        lines.last().unwrap(),
        "shape       (13,20 69x49) rounded=13 stroke=2",
        "left capped at 7"
    );
}

#[test]
fn every_style_is_kept_as_it_was_set() {
    let styles = [
        SelectionStyle::none(),
        SelectionStyle::ring(),
        SelectionStyle::filled(Ink::White).stroke(5, Ink::Grey),
        SelectionStyle::none()
            .stroke(255, Ink::Black)
            .shape(Shape::Rounded(900))
            .offset_edges(Insets {
                top: -128,
                right: 7,
                bottom: 0,
                left: -3,
            }),
        SelectionStyle::filled(Ink::Black).shape(Shape::Capsule),
        SelectionStyle::filled(Ink::Black).shape(Shape::Circle),
        SelectionStyle::filled(Ink::Black).shape(Shape::Rect),
    ];
    for style in styles {
        set_selection_style(style);
        assert_eq!(storage::get(), Some(style));
    }
    clear_selection_style();
    assert_eq!(storage::get(), None);
}

/// The bar's line along the top is a separator too.
#[test]
fn a_tab_bar_fill_stays_2_px_below_its_line() {
    fresh();
    set_selection_style(SelectionStyle::filled(Ink::Grey));
    let tabs = [
        Label::new(IconRef::new(1), "A"),
        Label::new(IconRef::new(2), "B"),
    ];
    let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index as u8));
    let lines = drawn(&mut bar, Point::ORIGIN);
    // The line itself is a grey rect; the band is the rounded one.
    let band = lines
        .iter()
        .find(|line| line.ends_with("rounded=4 fill grey"))
        .unwrap();
    assert!(band.starts_with("shape       (0,3 "), "{lines:?}");
}

#[cfg(feature = "inspect")]
#[test]
fn a_styled_mark_reports_what_it_draws_and_the_ring_reports_as_before() {
    fresh();
    drawn(&mut ringed(), AT);
    let reports = testing::reports();
    assert!(reports.iter().any(|r| r.kind == "focus"));
    assert!(
        !reports.iter().any(|r| r.kind == "selection"),
        "{reports:?}"
    );

    fresh();
    set_selection_style(SelectionStyle::filled(Ink::Grey));
    drawn(&mut ringed(), AT);
    let reports = testing::reports();
    let band = reports.iter().find(|r| r.kind == "selection").unwrap();
    assert_eq!(band.rect, Rect::new(20, 20, 60, 50));
    assert_eq!(
        (band.prop("fill"), band.prop("stroke"), band.prop("offset")),
        (Some("grey"), Some("none"), Some("0"))
    );

    fresh();
    set_selection_style(SelectionStyle::ring().stroke(5, Ink::Black).offset(-2));
    drawn(&mut ringed(), AT);
    let reports = testing::reports();
    let frame = reports.iter().find(|r| r.kind == "selection").unwrap();
    assert_eq!(frame.rect, Rect::new(22, 22, 56, 46));
    assert_eq!(
        (
            frame.prop("fill"),
            frame.prop("stroke"),
            frame.prop("width"),
            frame.prop("offset")
        ),
        (Some("none"), Some("black"), Some("5"), Some("-2"))
    );

    // What is drawn, not what was asked: an offset past 7 is drawn at 7.
    fresh();
    set_selection_style(SelectionStyle::none().stroke(1, Ink::Black).offset(20));
    drawn(&mut ringed(), AT);
    let reports = testing::reports();
    let capped = reports.iter().find(|r| r.kind == "selection").unwrap();
    assert_eq!(capped.prop("offset"), Some("7"));
}
