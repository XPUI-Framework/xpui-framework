//! A [`List`] made from a [`ForEach`]: it makes only the rows in sight
//! inside a scroll view, and focus, taps and the highlight name the same
//! row wherever it is scrolled.

use std::cell::Cell;
use std::rc::Rc;

use xpui::host::Key;
use xpui::screen::{Driver, Runtime};
use xpui::testing;
use xpui::{ForEach, List, ListRow, NavigationScreen, ScrollView, View};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Msg {
    Open(usize),
}

/// `ROWS` links; every fourth is a read-out with no message, as a feed's
/// link that cannot be followed here. `made` counts the rows made.
struct Links {
    made: Rc<Cell<usize>>,
    opened: Rc<Cell<Option<usize>>>,
}

const ROWS: usize = 500;

fn readout(row: usize) -> bool {
    row % 4 == 3
}

impl xpui::Screen for Links {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let made = self.made.clone();
        let links = List::from(ForEach::new(0..ROWS, move |row| {
            made.set(made.get() + 1);
            let link = ListRow::new("Link");
            match readout(row) {
                true => link.value("Not Here"),
                false => link.on_tap(Msg::Open(row)),
            }
        }));
        NavigationScreen::new(ScrollView::new(links))
    }

    fn update(&mut self, message: Msg) {
        let Msg::Open(row) = message;
        self.opened.set(Some(row));
    }
}

fn links() -> (Runtime<Links>, Rc<Cell<usize>>, Rc<Cell<Option<usize>>>) {
    testing::install();
    testing::reset();
    let (made, opened) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(None)));
    let runtime = Runtime::new(Links {
        made: made.clone(),
        opened: opened.clone(),
    });
    (runtime, made, opened)
}

/// The first paint counts every row's message once, for the focus order;
/// after that a paint makes the rows in sight and no others.
#[test]
fn a_list_from_a_for_each_makes_only_the_rows_in_sight() {
    let (mut runtime, made, _) = links();
    runtime.render();
    assert!(made.get() >= ROWS, "the first paint counts every row once");

    made.set(0);
    testing::reset();
    runtime.render();
    let rows = testing::drawn_lists().len();
    assert!(rows > 3 && rows < 40, "{rows} rows drawn: those in sight");
    assert!(
        made.get() < 4 * rows + 8,
        "a paint made {} rows for the {rows} in sight",
        made.get()
    );
}

/// Walked far down by keys, focus skips the read-outs, the list scrolls with
/// it, and Confirm opens the row the highlight is on.
#[test]
fn focus_walks_a_long_made_list_and_skips_its_read_outs() {
    let (mut runtime, made, opened) = links();
    runtime.render();
    // Down 60 times from the first link: links are three in every four rows.
    for _ in 0..60 {
        testing::press(Key::Down);
        runtime.run_loop();
    }
    made.set(0);
    testing::reset();
    runtime.render();
    let expected = (0..ROWS).filter(|&row| !readout(row)).nth(60).unwrap();
    testing::press(Key::Confirm);
    runtime.run_loop();
    assert_eq!(opened.get(), Some(expected), "Confirm opens the 61st link");
    let highlighted: Vec<i32> = testing::drawn_lists()
        .into_iter()
        .filter_map(|(_, selected)| (selected >= 0).then_some(selected))
        .collect();
    assert_eq!(highlighted.len(), 1, "one row highlighted");
    assert!(
        made.get() < 200,
        "the walk's paint made {} rows",
        made.get()
    );
}

/// Walking back up to the top lands on the first link again.
#[test]
fn focus_comes_back_up_a_made_list() {
    let (mut runtime, _, opened) = links();
    runtime.render();
    for key in [Key::Down; 30].into_iter().chain([Key::Up; 30]) {
        testing::press(key);
        runtime.run_loop();
    }
    testing::press(Key::Confirm);
    runtime.run_loop();
    assert_eq!(opened.get(), Some(0));
}
