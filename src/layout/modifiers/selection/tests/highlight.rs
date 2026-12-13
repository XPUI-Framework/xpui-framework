//! The highlight, the default: grey behind every focused control, in its
//! shape, round one solid in ink, never a ring, and 2 px clear of a rule;
//! and the ring where the theme asks for it. The app's style is in
//! `tests/app.rs`: an `App` is the process's one navigator.

use super::super::{SelectionStyle, set_theme_style};
use super::{AT, RING, drawn, fresh, ringed};
use crate::geometry::{Point, Rect};
use crate::host::{IconRef, Ink};
use crate::screen::NavigationScreen;
use crate::testing::{self, CONTENT_BOTTOM};
use crate::view::View;
use crate::view::engine::Seal;
use crate::widgets::{Button, ButtonStyle, Label, TabBar};

/// The highlight behind [`ringed`]: grey over its bounds, in its shape.
const HIGHLIGHT: &str = "shape       (20,20 60x50) rounded=6 fill light-grey";

/// The rect a draw-log line names.
fn rect_of(line: &str) -> Rect {
    let open = line.find('(').unwrap() + 1;
    let text = &line[open..line.find(')').unwrap()];
    let (at, size) = text.split_once(' ').unwrap();
    let (x, y) = at.split_once(',').unwrap();
    let (width, height) = size.split_once('x').unwrap();
    let number = |text: &str| text.parse::<i32>().unwrap();
    Rect::new(number(x), number(y), number(width), number(height))
}

/// `rect` grown by `by` on every side.
fn grown(rect: Rect, by: i32) -> Rect {
    Rect::new(
        rect.x() - by,
        rect.y() - by,
        rect.width() + 2 * by,
        rect.height() + 2 * by,
    )
}

/// The default is the highlight: light grey behind, no ring.
#[test]
fn no_style_draws_the_highlight_and_no_ring() {
    fresh();
    let plain = drawn(&mut ringed(), AT);
    assert_eq!(plain[0], HIGHLIGHT);
    assert!(plain[1].starts_with("text"), "the view over it: {plain:?}");
    assert!(
        !plain.iter().any(|line| line.contains("stroke")),
        "{plain:?}"
    );

    fresh();
    set_theme_style(SelectionStyle::highlight());
    assert_eq!(drawn(&mut ringed(), AT), plain);
    assert_eq!(SelectionStyle::default(), SelectionStyle::highlight());
    assert_eq!(
        SelectionStyle::highlight(),
        SelectionStyle::filled(Ink::LightGrey)
    );
}

#[test]
fn the_ring_option_draws_the_ring_and_no_fill() {
    fresh();
    set_theme_style(SelectionStyle::ring());
    let lines = drawn(&mut ringed(), AT);
    assert_eq!(lines.last().unwrap(), RING);
    assert!(!lines.iter().any(|line| line.contains("fill")), "{lines:?}");
}

/// An outlined button: grey inside its capsule, the outline over it.
#[test]
fn a_focused_button_is_highlighted_in_its_capsule() {
    fresh();
    let lines = drawn(&mut View::lower(Button::new("Go", 1u8), Seal), AT);
    assert!(lines[0].ends_with("capsule fill light-grey"), "{lines:?}");
    let outline = lines
        .iter()
        .find(|line| line.ends_with("capsule stroke=2"))
        .unwrap();
    assert_eq!(rect_of(&lines[0]), rect_of(outline));
    assert!(
        !lines.iter().any(|line| line.contains("stroke=3")),
        "{lines:?}"
    );
}

/// A prominent button is solid black: the grey goes round it, where the
/// ring was, and the button lies over it.
#[test]
fn a_focused_solid_button_is_highlighted_round_it() {
    fresh();
    let button = Button::new("Go", 1u8).style(ButtonStyle::Prominent);
    let lines = drawn(&mut View::lower(button, Seal), AT);
    assert!(lines[0].ends_with("capsule fill light-grey"), "{lines:?}");
    let solid = lines
        .iter()
        .find(|line| line.ends_with("capsule fill"))
        .unwrap();
    assert_eq!(rect_of(&lines[0]), grown(rect_of(solid), 7));
    assert!(
        !lines.iter().any(|line| line.contains("stroke")),
        "{lines:?}"
    );
}

#[test]
fn a_focused_tab_cell_is_highlighted_2_px_below_the_bar_s_line() {
    fresh();
    let tabs = [
        Label::new(IconRef::new(1), "A"),
        Label::new(IconRef::new(2), "B"),
    ];
    let mut bar = testing::lower(TabBar::new(tabs, None).on_select(|index| index as u8));
    let lines = drawn(&mut bar, Point::ORIGIN);
    let cells: Vec<&String> = lines
        .iter()
        .filter(|line| line.ends_with("rounded=4 fill light-grey"))
        .collect();
    assert_eq!(cells.len(), 1, "the focused tab alone: {lines:?}");
    // The line is at 0; a selected cell's 3 px mark would end at 3.
    assert_eq!(rect_of(cells[0]).y(), 5, "{lines:?}");
    assert!(
        !lines.iter().any(|line| line.contains("stroke=3")),
        "{lines:?}"
    );
}

/// Nothing touches a rule: the grey round a solid button in the footer
/// stops 2 px above the hints line, as the ring did.
#[test]
fn the_highlight_round_a_solid_button_keeps_2_px_clear_of_the_hints_line() {
    fresh();
    let done = Button::new("Done", 1u8).style(ButtonStyle::Prominent);
    let mut screen = testing::lower(NavigationScreen::new(crate::Text::new("x")).footer(done));
    let lines = drawn(&mut screen, Point::ORIGIN);
    let grey = lines
        .iter()
        .find(|line| line.ends_with("capsule fill light-grey"))
        .unwrap();
    assert_eq!(rect_of(grey).bottom(), CONTENT_BOTTOM - 2, "{lines:?}");
}
