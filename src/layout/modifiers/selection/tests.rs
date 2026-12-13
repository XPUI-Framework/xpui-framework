//! The selection style: the highlight unless one is set, the ring or a
//! frame when the app, the theme or part of a screen sets one, and never
//! past the room a layout keeps round a control; and the app's own
//! selection, marked in it.

use crate::NATURAL;
use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::geometry::{Insets, Point, Rect, Size};
use crate::host::{IconRef, Ink, Shape};
use crate::layout::Modifiers;
use crate::testing;
use crate::view::engine::Seal;
use crate::view::{Interactions, NO_FOCUS, Node, View};
use crate::widgets::Pen;
use crate::widgets::{Button, Label, TabBar, Text};

pub(super) fn fresh() {
    testing::install();
    testing::reset();
}

/// The draw log of `view`, focused on its first stop, at `at`.
pub(super) fn drawn(view: &mut impl Node<u8>, at: Point) -> Vec<String> {
    view.measure(Size::new(300, 300));
    let mut out = Interactions::new(0);
    view.interactions(at, &mut out);
    view.render(at);
    testing::ops_log().iter().map(|op| op.to_line()).collect()
}

/// A 60×50 control at (20, 20), marked while focused.
pub(super) fn ringed() -> crate::modified::FocusRing<impl Node<u8>> {
    Modifiers::<u8>::frame(Text::new("Go"), NATURAL.width(60).height(50))
        .on_tap(1)
        .focus_ring()
}

/// The ring round [`ringed`]: 7 px out, the corner grown with it.
pub(super) const RING: &str = "shape       (13,13 74x64) rounded=13 stroke=3";
pub(super) const AT: Point = Point { x: 20, y: 20 };

#[test]
fn a_fill_goes_behind_the_view_and_draws_no_ring() {
    fresh();
    set_theme_style(SelectionStyle::filled(Ink::Grey));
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
        .offset(Insets::all(-2))
        .shape(Shape::Rect);
    set_theme_style(frame);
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
    set_theme_style(SelectionStyle::ring().offset(Insets::all(20)));
    assert_eq!(drawn(&mut ringed(), AT).last().unwrap(), RING);
}

#[test]
fn a_view_can_mark_its_selections_in_a_style_of_its_own() {
    fresh();
    set_theme_style(SelectionStyle::filled(Ink::Grey));
    let mut ring = ringed().selection_style(SelectionStyle::ring());
    let lines = drawn(&mut ring, AT);
    assert_eq!(lines.last().unwrap(), RING);
    assert!(!lines.iter().any(|line| line.contains("grey")), "{lines:?}");
    // The theme's style is back once the view has painted.
    assert_eq!(storage::get(), Some(SelectionStyle::filled(Ink::Grey)));
}

#[test]
fn buttons_and_tabs_mark_their_focus_in_the_style() {
    fresh();
    set_theme_style(SelectionStyle::filled(Ink::Grey));
    let lines = drawn(&mut View::lower(Button::new("Go", 1u8), Seal), AT);
    assert!(
        lines[0].starts_with("shape       (20,20 ") && lines[0].ends_with("capsule fill grey"),
        "{lines:?}"
    );

    fresh();
    set_theme_style(SelectionStyle::filled(Ink::Grey));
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
    let mut marked = Modifiers::<u8>::frame(Text::new("4"), NATURAL.width(60).height(50))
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
        Modifiers::<u8>::frame(Text::new("Recents"), NATURAL.width(60).height(50)),
        selected,
    )
}

#[test]
fn an_app_selection_is_marked_on_every_board() {
    fresh();
    testing::set_has_keys(false);
    set_theme_style(SelectionStyle::filled(Ink::Grey));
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
    set_theme_style(SelectionStyle::ring());
    let band = SelectionStyle::filled(Ink::Grey).offset(Insets::symmetric(0, -6));
    let row = Modifiers::<u8>::selected_in(
        Modifiers::<u8>::frame(Text::new("Recents"), NATURAL.width(60).height(50)),
        true,
        band,
    );
    let mut screen = crate::layout::VStack::new(0)
        .push(row)
        .push(Button::new("Go", 1u8));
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
        Modifiers::<u8>::frame(Text::new("Recents"), NATURAL.width(60).height(50)),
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
fn a_selection_with_no_style_set_is_highlighted() {
    fresh();
    let mut row = recents(true);
    let lines = drawn(&mut row, AT);
    assert_eq!(lines[0], "shape       (20,20 60x50) rect fill light-grey");
    assert!(
        !lines.iter().any(|line| line.contains("stroke")),
        "{lines:?}"
    );

    fresh();
    set_theme_style(SelectionStyle::ring());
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
    let mut button = Button::new("Go", 1u8)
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
    set_theme_style(SelectionStyle::filled(Ink::Grey).stroke(0, Ink::Black));
    let lines = drawn(&mut ringed(), AT);
    assert!(
        !lines.iter().any(|line| line.contains("stroke")),
        "{lines:?}"
    );
    fresh();
    set_theme_style(SelectionStyle::ring().no_stroke().fill(Ink::Grey));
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
    set_theme_style(SelectionStyle::none().stroke(2, Ink::Black).offset(edges));
    let lines = drawn(&mut ringed(), AT);
    assert_eq!(
        lines.last().unwrap(),
        "shape       (13,20 69x49) rounded=13 stroke=2",
        "left capped at 7"
    );
}

/// The bar's line along the top is a separator too.
#[test]
fn a_tab_bar_fill_stays_2_px_below_its_line() {
    fresh();
    set_theme_style(SelectionStyle::filled(Ink::Grey));
    let tabs = [
        Label::new(IconRef::new(1), "A"),
        Label::new(IconRef::new(2), "B"),
    ];
    let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index as u8));
    let lines = drawn(&mut bar, Point::ORIGIN);
    // The line itself is a grey rect; the band is the rounded one, 2 px
    // under where a selected cell's 3 px mark would lie over the line.
    let band = lines
        .iter()
        .find(|line| line.ends_with("rounded=4 fill grey"))
        .unwrap();
    assert!(band.starts_with("shape       (0,5 "), "{lines:?}");
}

#[cfg(feature = "inspect")]
#[test]
fn a_styled_mark_reports_what_it_draws_and_the_highlight_reports_as_the_ring_did() {
    fresh();
    drawn(&mut ringed(), AT);
    let reports = testing::descriptions();
    assert!(reports.iter().any(|report| report.kind == "focus"));
    assert!(
        !reports.iter().any(|report| report.kind == "selection"),
        "{reports:?}"
    );

    fresh();
    set_theme_style(SelectionStyle::filled(Ink::Grey));
    drawn(&mut ringed(), AT);
    let reports = testing::descriptions();
    let band = reports
        .iter()
        .find(|report| report.kind == "selection")
        .unwrap();
    assert_eq!(band.rect, Rect::new(20, 20, 60, 50));
    assert_eq!(
        (band.prop("fill"), band.prop("stroke"), band.prop("offset")),
        (Some("grey"), Some("none"), Some("0"))
    );

    fresh();
    set_theme_style(
        SelectionStyle::ring()
            .stroke(5, Ink::Black)
            .offset(Insets::all(-2)),
    );
    drawn(&mut ringed(), AT);
    let reports = testing::descriptions();
    let frame = reports
        .iter()
        .find(|report| report.kind == "selection")
        .unwrap();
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
    set_theme_style(
        SelectionStyle::none()
            .stroke(1, Ink::Black)
            .offset(Insets::all(20)),
    );
    drawn(&mut ringed(), AT);
    let reports = testing::descriptions();
    let capped = reports
        .iter()
        .find(|report| report.kind == "selection")
        .unwrap();
    assert_eq!(capped.prop("offset"), Some("7"));
}

mod highlight;
mod kept;
mod screen;
