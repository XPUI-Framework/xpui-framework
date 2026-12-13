//! A swipe in a scroll view turns a page, and focus follows the page.
//!
//! Rows of 60 px in a scroll view that is the whole 480×800 panel: the page
//! is the view less the fake theme's list row, 800 − 40 = 760.

use core::cell::Cell;
use std::format;
use std::rc::Rc;

use super::super::Core;
use crate::host::{Key, SwipeDir};
use crate::layout::{ForEach, LazyVStack, Modifiers, NATURAL, ScrollView, VStack};
use crate::screen::driver::Driver;
use crate::screen::{Runtime, Screen};
use crate::testing::{self, LIST_ROW_HEIGHT, SCREEN_HEIGHT};
use crate::view::{NO_FOCUS, View};
use crate::widgets::{Modal, Text};

/// Each row's height.
const ROW: i32 = 60;
/// How far one swipe moves the content on the 800 px panel.
const PAGE: i32 = SCREEN_HEIGHT - LIST_ROW_HEIGHT;

/// `rows` rows, each sending its index, in a scroll view; or in a plain
/// stack, with nothing that scrolls; a picker over them while `picking`.
struct Rows {
    rows: usize,
    scrolls: bool,
    picking: bool,
    claims: bool,
    chose: Option<usize>,
}

impl Screen for Rows {
    type Message = usize;

    fn body(&self) -> impl View<usize> {
        let rows = (0..self.rows).map(|row| {
            let text = Text::new(format!("row {row}"));
            Modifiers::<usize>::frame(text, NATURAL.height(ROW)).on_tap(row)
        });
        let rows = VStack::new(0).extend(rows);
        let picker = self
            .picking
            .then(|| Modal::picker("Pick", ["alpha", "beta"]).on_select(|option| 100 + option));
        let content = match self.scrolls {
            true => crate::view::Either::First(ScrollView::new(rows)),
            false => crate::view::Either::Second(rows),
        };
        VStack::new(0).push(content).push(picker)
    }

    fn on_swipe(&self, _direction: SwipeDir) -> Option<usize> {
        self.claims.then_some(999)
    }

    fn update(&mut self, message: usize) {
        self.chose = Some(message);
    }
}

fn shown(rows: usize, scrolls: bool) -> Runtime<Rows> {
    let mut runtime = Runtime::new(Rows {
        rows,
        scrolls,
        picking: false,
        claims: false,
        chose: None,
    });
    runtime.render();
    runtime
}

/// A board with keys, `rows` rows in a scroll view, painted once.
fn keys(rows: usize) -> Runtime<Rows> {
    testing::install();
    testing::reset();
    shown(rows, true)
}

/// One frame with a swipe, and the paint after it when it asked for one.
/// Returns how many repaints the frame asked for.
fn swipe(runtime: &mut Runtime<Rows>, direction: SwipeDir) -> u32 {
    let before = testing::updates();
    testing::set_swipe(direction);
    runtime.run_loop();
    testing::next_frame();
    let asked = testing::updates() - before;
    if asked > 0 {
        runtime.render();
    }
    asked
}

/// Where the last paint drew the first row's words.
fn first_y() -> i32 {
    testing::drawn_text()
        .into_iter()
        .rev()
        .find(|(_, _, text, _, _)| text == "row 0")
        .map(|(_, y, _, _, _)| y)
        .expect("the first row is drawn")
}

/// How far the last paint scrolled the content, from `top`, where the first
/// paint drew the first row.
fn scrolled(top: i32) -> i32 {
    top - first_y()
}

#[test]
fn a_swipe_pages_by_the_view_less_a_row() {
    let mut runtime = keys(40);
    let top = first_y();
    assert_eq!(swipe(&mut runtime, SwipeDir::Up), 1);
    assert_eq!(scrolled(top), PAGE, "up shows what is below");
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(scrolled(top), 2 * PAGE, "a page a swipe");
    swipe(&mut runtime, SwipeDir::Down);
    assert_eq!(scrolled(top), PAGE, "down shows what is above");
}

#[test]
fn the_host_that_moves_the_selection_pages_the_other_way() {
    testing::install();
    testing::reset();
    testing::set_swipe_moves_selection(true);
    let mut runtime = shown(40, true);
    let top = first_y();
    swipe(&mut runtime, SwipeDir::Down);
    assert_eq!(scrolled(top), PAGE, "down goes on, as it moves focus on");
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(scrolled(top), 0, "up goes back");
}

/// Going on, the topmost row wholly in sight, its ring's reach included;
/// going back, the bottommost. The rows the page kept are where the eye is.
#[test]
fn focus_lands_on_the_first_row_wholly_in_sight_the_way_the_page_went() {
    let mut runtime = keys(40);
    let top = first_y();
    swipe(&mut runtime, SwipeDir::Up);
    // At 760: row 12 is cut by the top edge, row 13 starts 20 px into view.
    assert_eq!(runtime.focused_index(), 13);
    assert_eq!(scrolled(top), PAGE, "and the page stays where it went");
    swipe(&mut runtime, SwipeDir::Up);
    // At 1,520: row 25 is cut; row 26 starts 40 px into view.
    assert_eq!(runtime.focused_index(), 26);
    swipe(&mut runtime, SwipeDir::Down);
    // Back at 760: row 25 ends on the edge, its ring past it; row 24 ends
    // 60 px above it.
    assert_eq!(runtime.focused_index(), 24);
    assert_eq!(scrolled(top), PAGE, "no row pulled the page after it");
}

#[test]
fn a_board_without_keys_shows_no_focus_after_a_swipe() {
    testing::install();
    testing::reset();
    testing::set_has_keys(false);
    let mut runtime = shown(40, true);
    let top = first_y();
    assert_eq!(runtime.focused_index(), NO_FOCUS);
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(scrolled(top), PAGE);
    assert_eq!(runtime.focused_index(), NO_FOCUS, "no focus appears");

    // A key brought the focus in, on the first row: the swipe takes it out,
    // rather than leaving it to scroll the page back to the first row.
    swipe(&mut runtime, SwipeDir::Down);
    testing::press(Key::Down);
    runtime.run_loop();
    runtime.render();
    assert_eq!(runtime.focused_index(), 0);
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(scrolled(top), PAGE, "the page holds");
    assert_eq!(runtime.focused_index(), NO_FOCUS);
}

/// At the end the last row sits on the view's bottom edge, with no empty
/// page after it; a swipe past either end moves and repaints nothing.
#[test]
fn a_swipe_stops_at_either_end() {
    let mut runtime = keys(40);
    let top = first_y();
    assert_eq!(swipe(&mut runtime, SwipeDir::Down), 0, "nothing above");
    assert_eq!((scrolled(top), runtime.focused_index()), (0, 0));

    let furthest = 40 * ROW - SCREEN_HEIGHT;
    for _ in 0..2 {
        swipe(&mut runtime, SwipeDir::Up);
    }
    assert_eq!(swipe(&mut runtime, SwipeDir::Up), 1);
    assert_eq!(
        scrolled(top),
        furthest,
        "the last page ends on the last row"
    );
    // Row 27 starts 20 px into view at 1,600.
    assert_eq!(runtime.focused_index(), 27);
    assert_eq!(swipe(&mut runtime, SwipeDir::Up), 0, "nothing below");
    assert_eq!((scrolled(top), runtime.focused_index()), (furthest, 27));
}

#[test]
fn a_list_that_fits_neither_moves_nor_repaints() {
    let mut runtime = keys(5);
    let top = first_y();
    for direction in [SwipeDir::Up, SwipeDir::Down] {
        assert_eq!(swipe(&mut runtime, direction), 0, "{direction:?}");
        assert_eq!((scrolled(top), runtime.focused_index()), (0, 0));
    }
}

#[test]
fn a_landscape_page_is_its_own_height_less_a_row() {
    testing::install();
    testing::reset();
    testing::set_panel(800, 480);
    let mut runtime = shown(40, true);
    let top = first_y();
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(scrolled(top), 480 - LIST_ROW_HEIGHT);
    // At 440: row 7 is cut; row 8 starts 40 px into view.
    assert_eq!(runtime.focused_index(), 8);
}

/// One request, one paint, and the paint is the page: the focus that landed
/// asks the scroll for nothing, so no second paint follows.
#[test]
fn a_swipe_paints_once() {
    let mut runtime = keys(40);
    let top = first_y();
    assert_eq!(swipe(&mut runtime, SwipeDir::Up), 1, "one repaint asked");
    assert_eq!(scrolled(top), PAGE, "and it shows the page");
    let before = testing::updates();
    runtime.run_loop();
    assert_eq!(testing::updates(), before, "the frame after asks for none");
}

#[test]
fn a_screen_with_nothing_that_scrolls_moves_focus_by_one() {
    testing::install();
    testing::reset();
    let mut runtime = shown(40, false);
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(runtime.focused_index(), 1);
    swipe(&mut runtime, SwipeDir::Down);
    assert_eq!(runtime.focused_index(), 0);
}

/// The screen is asked first, and a dialog over the scroll view takes the
/// swipe for its own options, with the content behind it frozen.
#[test]
fn the_screen_and_a_dialog_come_before_the_page() {
    let mut runtime = keys(40);
    let top = first_y();
    runtime.screen.claims = true;
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(runtime.screen().chose, Some(999));
    assert_eq!(scrolled(top), 0, "a claimed swipe turns no page");

    runtime.screen.claims = false;
    runtime.screen.picking = true;
    let core: &mut Core<'_, usize> = &mut runtime;
    core.forget();
    runtime.render();
    let focus = runtime.focused_index();
    swipe(&mut runtime, SwipeDir::Up);
    assert_eq!(scrolled(top), 0, "the content behind stays");
    assert_ne!(runtime.focused_index(), focus, "the dialog's focus moves");
    assert!(runtime.focused_index() < 2, "within its two options");
}

/// The rows of a lazy list in a scroll view, `ROW` high; `made` counts the
/// rows built.
struct Lazy {
    made: Rc<Cell<usize>>,
}

impl Screen for Lazy {
    type Message = usize;

    fn body(&self) -> impl View<usize> {
        let made = self.made.clone();
        ScrollView::new(LazyVStack::new(
            0,
            ForEach::new(0..100, move |row| {
                made.set(made.get() + 1);
                let text = Text::new(format!("row {row}"));
                Modifiers::<usize>::frame(text, NATURAL.height(ROW)).on_tap(row)
            }),
        ))
    }

    fn update(&mut self, _: usize) {}
}

/// **A page of a lazy list builds the rows in sight, four times over**:
/// once to route the swipe, a paging view's claim and the page asked of
/// one table; once to land focus, walked with no focus, so the row it
/// leaves is not placed by measuring every row between; and twice to
/// paint. A few more are measured to find the first in sight.
#[test]
fn a_page_of_a_lazy_list_builds_only_the_rows_in_sight() {
    testing::install();
    testing::reset();
    let made = Rc::new(Cell::new(0));
    let mut runtime = Runtime::new(Lazy { made: made.clone() });
    runtime.render();
    let in_sight = usize::try_from(SCREEN_HEIGHT / ROW).unwrap() + 2;
    for page in 1..=3 {
        made.set(0);
        testing::set_swipe(SwipeDir::Up);
        runtime.run_loop();
        testing::set_swipe(SwipeDir::None);
        testing::next_frame();
        runtime.render();
        assert_eq!(
            runtime.focused_index(),
            13 * page,
            "focus followed page {page}"
        );
        assert!(
            made.get() < 6 * in_sight,
            "page {page} built {} rows for the {in_sight} in sight",
            made.get()
        );
    }
}
