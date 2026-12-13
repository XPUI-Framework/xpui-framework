//! A row is known by its index: the key that reaches it, the tap that lands
//! on it, the focus kept across a change and across a screen pushed and
//! popped all name the row's index, wherever the list is scrolled, though
//! only the rows in sight are declared.

use std::string::String;
use std::vec::Vec;

use super::{Core, HEADER, Shelf, TALLER, declared, open, paint, press, press_to, table};
use crate::geometry::Point;
use crate::host::Key;
use crate::screen::Runtime;
use crate::screen::driver::Driver;
use crate::screen::routing::{focused_message, tapped};
use crate::testing;

/// A labelled shelf of a thousand rows with focus on `row`, reached by keys
/// from the header.
fn on_row(row: usize) -> Runtime<Shelf> {
    let mut runtime = open(Shelf::new(1000, true));
    press_to(&mut runtime, Key::Down, row + 1);
    runtime
}

/// The message of the control focus is on, as Confirm would send it.
fn focused_row(runtime: &Runtime<Shelf>) -> Option<usize> {
    focused_message(&table(runtime), runtime.focused_index())
}

/// The labels the last paint drew, with where each was drawn.
fn drawn() -> Vec<(String, Point)> {
    testing::drawn_text()
        .into_iter()
        .filter(|(_, _, text, _, _)| text.starts_with("book "))
        .map(|(x, y, text, _, _)| (text, Point::new(x, y)))
        .collect()
}

/// Where the last paint drew row `row`'s label.
fn drawn_at(row: usize) -> Option<Point> {
    let label = std::format!("book {row:04}");
    drawn()
        .into_iter()
        .find(|(text, _)| *text == label)
        .map(|(_, at)| at)
}

/// Keys walk the rows by index, the header first: the 600th stop is row 599
/// wherever the list had to scroll to show it, and Confirm opens that row.
#[test]
fn a_key_reaches_a_row_by_its_index() {
    let mut runtime = on_row(599);
    assert_eq!(runtime.focused_index(), 600);
    assert_eq!(focused_row(&runtime), Some(599));
    assert!(drawn_at(599).is_some(), "the row is in sight");
    assert_eq!(drawn_at(0), None, "and the first is not");
    press(&mut runtime, Key::Confirm);
    assert_eq!(runtime.screen().opened, Some(599));
}

/// Up from the header wraps to the last row, out of sight until the key:
/// declared because it holds focus, so the list scrolls to it.
#[test]
fn a_key_reaches_a_row_out_of_sight() {
    let mut runtime = open(Shelf::new(1000, true));
    assert_eq!(focused_row(&runtime), Some(HEADER));
    press(&mut runtime, Key::Up);
    assert_eq!(
        (runtime.focused_index(), focused_row(&runtime)),
        (1000, Some(999))
    );
    assert!(drawn_at(999).is_some(), "scrolled to the end");
}

/// A tap on a row half way down sends the row's index and selects the stop
/// that is the row's.
#[test]
fn a_tap_names_the_row_under_it() {
    let runtime = on_row(599);
    let table = table(&runtime);
    for row in [590, 599] {
        let at = drawn_at(row).expect("in sight");
        let (message, selected) =
            tapped(&table, Point::new(at.x + 1, at.y + 1)).expect("a row is there");
        assert_eq!(message, row, "the row's own message");
        assert_eq!(
            selected.map(|(index, _)| index),
            Some(row + 1),
            "the row's own stop"
        );
    }
}

/// **The rows declared are the rows in sight**, and the focused one: a
/// thousand stops counted, a screen's worth declared, and nothing drawn
/// that is not declared.
#[test]
fn only_the_rows_in_sight_are_declared_and_drawn() {
    let runtime = on_row(599);
    let table = table(&runtime);
    assert_eq!(
        table.focusable_count(),
        1001,
        "the header and every row are stops"
    );
    let rows = declared(&table);
    assert!(
        rows.len() <= 800 / super::ROW as usize + 2,
        "{} rows declared",
        rows.len()
    );
    assert!(
        rows.windows(2).all(|pair| pair[1] == pair[0] + 1),
        "one run: {rows:?}"
    );
    assert!(rows.contains(&599));
    let first = rows[0];
    for (label, _) in drawn() {
        let row: usize = label["book ".len()..].parse().unwrap();
        assert!(
            (first..first + rows.len()).contains(&row),
            "{label} drawn, not declared"
        );
    }
}

/// **Focus follows its row through a change of state** (the focus anchor):
/// the message the row sent comes back to a list measured again, and focus
/// is on the row, where it was.
#[test]
fn focus_stays_on_its_row_through_an_update() {
    let mut runtime = on_row(599);
    let before = drawn_at(599);
    press(&mut runtime, Key::Confirm);
    assert_eq!(runtime.screen().opened, Some(599));
    assert_eq!(
        (runtime.focused_index(), focused_row(&runtime)),
        (600, Some(599))
    );
    assert_eq!(drawn_at(599), before, "and in the same place");
}

/// A screen pushed over the list and popped: the list is measured again,
/// and focus is on the row it was on, in the same place.
#[test]
fn focus_stays_on_its_row_through_a_push_and_a_pop() {
    let mut runtime = on_row(599);
    let before = drawn_at(599);
    runtime.on_cover();
    runtime.on_uncover();
    paint(&mut runtime);
    assert_eq!(
        (runtime.focused_index(), focused_row(&runtime)),
        (600, Some(599))
    );
    assert_eq!(drawn_at(599), before);
}

/// New rows are measured anew (the next page of a feed): after a change of
/// state the list is as tall as its rows are now, not as they were.
#[test]
fn a_change_of_state_measures_the_rows_again() {
    let mut runtime = open(Shelf::new(1000, true));
    let height = |runtime: &Runtime<Shelf>| table(runtime).viewport().map(|(_, content)| content);
    let short = height(&runtime).expect("a scroll view");
    let core: &mut Core<'_, usize> = &mut runtime;
    core.dispatch(TALLER);
    paint(&mut runtime);
    let tall = height(&runtime).expect("a scroll view");
    assert_eq!(tall - short, 1000 * (super::TALL_ROW - super::ROW));
}
