//! The keys scrolling a screen that has nothing to focus: half a view per
//! press, and nothing at all when the content fits. And a walk that settles
//! the scroll after focus moves, which builds the tree twice.
//!
//! The runtime reaches this through the pointers a `ScrollView` stores
//! (`Scrolls`), so these drive the real `Runtime` rather than the arithmetic.

use std::cell::{Cell, RefCell};

use xpui::NATURAL;
use xpui::screen::{Driver, Runtime};
use xpui::testing::{self, SCREEN_HEIGHT};
use xpui::{Button, Key, Modifiers, ScrollView, Text, VStack, View};

/// A page of plain lines, none of them focusable.
struct Page {
    lines: usize,
}

impl xpui::Screen for Page {
    type Message = ();

    fn body(&self) -> impl View<()> {
        let mut lines = VStack::<()>::new(0);
        for line in 0..self.lines {
            let text = Text::new(format!("line {line}"));
            lines = lines.push(Modifiers::<()>::frame(text, NATURAL.height(40)));
        }
        ScrollView::new(lines)
    }

    fn update(&mut self, _message: ()) {}
}

fn page(lines: usize) -> Runtime<Page> {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(Page { lines });
    runtime.render();
    runtime
}

/// Where the last frame drew the first line.
fn first_line_y() -> i32 {
    testing::drawn_text()
        .into_iter()
        .rev()
        .find(|(_, _, text, _, _)| text == "line 0")
        .map(|(_, y, _, _, _)| y)
        .expect("the first line is drawn")
}

/// One frame with `button` pressed, and the frame painted after it.
fn press(runtime: &mut Runtime<Page>, button: Key) {
    testing::press(button);
    runtime.run_loop();
    runtime.render();
}

#[test]
fn keys_scroll_a_page_with_nothing_to_focus_by_half_its_height() {
    let mut runtime = page(60);
    let top = first_line_y();
    let half = SCREEN_HEIGHT / 2;

    press(&mut runtime, Key::Down);
    assert_eq!(
        first_line_y(),
        top - half,
        "Down: half a view, not a whole one"
    );
    press(&mut runtime, Key::PageForward);
    assert_eq!(first_line_y(), top - 2 * half, "PageForward: the same");
    press(&mut runtime, Key::Up);
    assert_eq!(first_line_y(), top - half, "Up: back half a view");
    press(&mut runtime, Key::Left);
    assert_eq!(
        first_line_y(),
        top,
        "Left, with nothing to nudge: back again"
    );
}

#[test]
fn keys_stop_at_the_end_of_the_page() {
    // 60 lines of 40: 2,400 high, so 1,600 to scroll, four half views.
    let mut runtime = page(60);
    let top = first_line_y();
    for _ in 0..6 {
        press(&mut runtime, Key::Down);
    }
    let furthest = 60 * 40 - SCREEN_HEIGHT;
    assert_eq!(first_line_y(), top - furthest, "held at the bottom");
    let updates = testing::updates();
    press(&mut runtime, Key::Down);
    assert_eq!(
        testing::updates(),
        updates,
        "and a press past it repaints nothing"
    );
}

#[test]
fn keys_leave_a_page_that_fits_where_it_is() {
    let mut runtime = page(3);
    let top = first_line_y();
    let updates = testing::updates();
    press(&mut runtime, Key::Down);
    press(&mut runtime, Key::PageForward);
    assert_eq!(first_line_y(), top);
    assert_eq!(
        testing::updates(),
        updates,
        "nothing to scroll, nothing repainted"
    );
}

// A walk that has to settle builds the tree a second time; the first walk's
// table is gone by then, so the two are never held at once.

thread_local! {
    /// Messages alive on this thread: every one a walk made and not yet dropped.
    static LIVE: Cell<usize> = const { Cell::new(0) };
    /// How many were alive as each tree began to build.
    static AT_BUILD: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

/// A message that counts itself, so a test can see when a table holding it
/// is dropped.
struct Counted;

impl Counted {
    fn new() -> Self {
        LIVE.with(|live| live.set(live.get() + 1));
        Counted
    }
}

impl Clone for Counted {
    fn clone(&self) -> Self {
        Counted::new()
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        LIVE.with(|live| live.set(live.get() - 1));
    }
}

/// Rows of buttons taller than the screen, so moving focus down the list
/// scrolls it.
struct Rows;

impl xpui::Screen for Rows {
    type Message = Counted;

    fn body(&self) -> impl View<Counted> {
        AT_BUILD.with(|builds| builds.borrow_mut().push(LIVE.with(Cell::get)));
        let mut rows = VStack::<Counted>::new(0);
        for _ in 0..40 {
            let row = Button::new("Row", Counted::new());
            rows = rows.push(Modifiers::<Counted>::frame(row, NATURAL.height(60)));
        }
        ScrollView::new(rows)
    }

    fn update(&mut self, _message: Counted) {}
}

#[test]
fn a_walk_settling_the_scroll_drops_its_table_before_it_builds_again() {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(Rows);
    runtime.render();
    let mut settled = false;
    for _ in 0..40 {
        AT_BUILD.with(|builds| builds.borrow_mut().clear());
        testing::press(Key::Down);
        runtime.run_loop();
        runtime.render();
        let builds = AT_BUILD.with(|builds| builds.borrow().clone());
        // A frame that scrolled built the tree more than once: the walk that
        // moved the scroll, and the one after it.
        settled |= builds.len() > 2;
        assert!(
            builds.iter().all(|&live| live == 0),
            "a tree began to build while an earlier walk's table was alive: {builds:?}"
        );
    }
    assert!(
        settled,
        "no press made the runtime settle the scroll and build again"
    );
}
