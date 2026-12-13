//! Focus follows the control it is on when a message changes the tree, not
//! the control's place in the order: one case for each way a reader of the
//! OPDS browser lost it.

use xpui::screen::{Driver, Runtime};
use xpui::testing;
use xpui::{Button, HStack, Key, Modal, Modifiers, NATURAL, Screen, Text, VStack, View};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Msg {
    Row,
    Add,
    Remove,
    Removed(usize),
    Previous,
    Next,
}

/// A row of the list: all one size, and none the size of a button.
fn row() -> impl View<Msg> {
    Text::new("row").on_tap(Msg::Row)
}

/// One key, then the paint the device makes after it.
fn key<S: Screen>(runtime: &mut Runtime<S>, button: Key) {
    testing::press(button);
    runtime.run_loop();
    runtime.render();
}

fn start<S: Screen>(screen: S) -> Runtime<S> {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(screen);
    runtime.render();
    runtime
}

/// A list with Add below it, and Remove, which asks which row, between.
struct Shelf {
    rows: usize,
    asking: bool,
}

impl Screen for Shelf {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        VStack::new(4)
            .extend((0..self.rows).map(|_| row()))
            .push(Button::new("Remove", Msg::Remove))
            .push(Button::new("Add", Msg::Add))
            .push_if(
                self.asking,
                Modal::picker("Which", ["first", "second"]).on_select(Msg::Removed),
            )
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Add => self.rows += 1,
            Msg::Remove => self.asking = true,
            Msg::Removed(_) => {
                self.rows -= 1;
                self.asking = false;
            }
            _ => {}
        }
    }
}

/// A row added above the focused button leaves focus on the button. By its
/// place in the order, focus went to the row the button pushed down: in the
/// OPDS browser, adding a catalog put focus on Remove.
#[test]
fn a_control_added_above_the_focused_one_keeps_focus() {
    let mut runtime = start(Shelf {
        rows: 2,
        asking: false,
    });
    for _ in 0..3 {
        key(&mut runtime, Key::Down);
    }
    assert_eq!(
        runtime.focused_index(),
        3,
        "on Add, after two rows and Remove"
    );

    key(&mut runtime, Key::Confirm);
    assert_eq!(runtime.screen().rows, 3);
    assert_eq!(
        runtime.focused_index(),
        4,
        "still on Add, one row further down"
    );

    key(&mut runtime, Key::Confirm);
    assert_eq!(runtime.screen().rows, 4, "and Confirm adds another");
}

/// A dialog that removes a row above its opener hands focus back to the
/// opener, wherever the row's going moved it. By its place, focus went to the
/// control after it: in the OPDS browser, removing a catalog put focus on
/// Add Catalog.
#[test]
fn a_dialog_gives_focus_back_to_its_opener_when_the_list_shrinks() {
    let mut runtime = start(Shelf {
        rows: 2,
        asking: false,
    });
    for _ in 0..2 {
        key(&mut runtime, Key::Down);
    }
    assert_eq!(runtime.focused_index(), 2, "on Remove, after two rows");

    key(&mut runtime, Key::Confirm);
    assert!(runtime.screen().asking, "Remove asks which");
    key(&mut runtime, Key::Confirm);
    assert_eq!(runtime.screen().rows, 1, "the dialog removed a row");
    assert_eq!(runtime.focused_index(), 1, "focus is back on Remove");

    key(&mut runtime, Key::Confirm);
    assert!(runtime.screen().asking, "and Confirm asks again");
}

/// A paged list with Previous and Next in a bar under it, each shown when
/// there is a page that way. The last page has one row fewer.
struct Paged {
    page: usize,
}

impl Screen for Paged {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let mark = |title: &'static str, message: Msg| {
            Text::new(title)
                .frame(NATURAL.width(80).height(40))
                .on_tap(message)
        };
        VStack::new(4)
            .extend((0..2 - self.page).map(|_| row()))
            .push(
                HStack::new(8)
                    .push_if(self.page > 0, mark("Previous", Msg::Previous))
                    .push_if(self.page == 0, mark("Next", Msg::Next)),
            )
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Next => self.page = 1,
            Msg::Previous => self.page = 0,
            _ => {}
        }
    }
}

/// A focused control that goes hands focus to the control of its size that
/// took its place. By its place in the order focus was past the last control,
/// and nothing showed it: in the OPDS browser, Next on the next-to-last page.
#[test]
fn a_control_that_goes_hands_focus_to_the_one_in_its_place() {
    let mut runtime = start(Paged { page: 0 });
    for _ in 0..2 {
        key(&mut runtime, Key::Down);
    }
    assert_eq!(runtime.focused_index(), 2, "on Next, after two rows");

    key(&mut runtime, Key::Confirm);
    assert_eq!(runtime.screen().page, 1);
    assert_eq!(runtime.focused_index(), 1, "on Previous, where Next was");

    key(&mut runtime, Key::Confirm);
    assert_eq!(runtime.screen().page, 0, "and Confirm turns back");
}

/// Rows that a tick adds, on a device with no keys.
struct Growing {
    rows: usize,
}

impl Screen for Growing {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        VStack::new(4).extend((0..self.rows).map(|_| row()))
    }

    fn update(&mut self, message: Msg) {
        if message == Msg::Row {
            self.rows -= 1;
        }
    }

    fn tick(&self) -> Option<Msg> {
        (self.rows > 1).then_some(Msg::Row)
    }
}

/// Following a control needs a control focused: on a device with no keys a
/// message that changes the tree brings no focus in, the order now shorter
/// than where no focus is included.
#[test]
fn a_message_brings_no_focus_in_on_a_device_without_keys() {
    testing::install();
    testing::reset();
    testing::set_has_keys(false);
    let mut runtime = Runtime::new(Growing { rows: 3 });
    runtime.render();
    runtime.run_loop();
    runtime.render();
    assert_eq!(runtime.screen().rows, 2, "the tick removed a row");
    assert_eq!(
        runtime.focused_index(),
        usize::MAX,
        "and nothing is focused"
    );
}

/// A book: one short page until it is downloaded, then a long one, so the
/// page arrows appear above the actions; Download turns into Read, which is
/// narrower. `pick` marks the second action to open on, or both.
struct Book {
    downloaded: bool,
    paging: xpui::Paging,
    pick: Pick,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Neither,
    Second,
    Both,
}

impl Screen for Book {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let lines = if self.downloaded { 200 } else { 1 };
        let pages = xpui::PagedView::new(
            self.paging.clone(),
            4,
            (0..lines).map(|_| Text::new("line")),
        )
        .turns(Msg::Previous, Msg::Next);
        let title = if self.downloaded { "Read" } else { "Download" };
        let more = Button::new("More Info", Msg::Row);
        let next = Button::new(title, Msg::Add);
        let actions = match self.pick {
            Pick::Neither => HStack::controls().push(more).push(next),
            Pick::Second => HStack::controls().push(more).push(next.default_focus()),
            Pick::Both => HStack::controls()
                .push(more.default_focus())
                .push(next.default_focus()),
        };
        xpui::NavigationScreen::new(pages)
            .title("Book")
            .paging(self.paging.clone())
            .footer(actions)
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Add => self.downloaded = true,
            Msg::Next => {
                self.paging.next();
            }
            Msg::Previous => {
                self.paging.previous();
            }
            _ => {}
        }
    }
}

fn book(downloaded: bool, pick: Pick) -> Book {
    Book {
        downloaded,
        paging: xpui::Paging::new(),
        pick,
    }
}

/// The button a download turned from Download into Read keeps focus, though
/// the arrows that came with the second page pushed it down the order. By its
/// place in the order, focus went to the way back on the first page, which
/// cannot turn: in the OPDS browser, after a download.
#[test]
fn a_control_that_changes_size_keeps_focus_and_never_on_an_idle_arrow() {
    let mut runtime = start(book(false, Pick::Neither));
    key(&mut runtime, Key::Down);
    assert_eq!(runtime.focused_index(), 1, "on Download, after More Info");

    key(&mut runtime, Key::Confirm);
    assert!(runtime.screen().downloaded);
    // The way on, the way back (idle on the first page), More Info, Read.
    assert_eq!(runtime.focused_index(), 3, "on Read, where Download was");
}

/// Walking passes over the arrow that cannot turn.
#[test]
fn a_walk_passes_over_the_arrow_that_cannot_turn() {
    let mut runtime = start(book(true, Pick::Neither));
    assert_eq!(runtime.focused_index(), 0, "on the way on");
    key(&mut runtime, Key::Down);
    assert_eq!(
        runtime.focused_index(),
        2,
        "on More Info, past the way back"
    );
    key(&mut runtime, Key::Up);
    assert_eq!(runtime.focused_index(), 0, "and back on the way on");
}

/// A screen opens on the control marked `default_focus`, not its first.
#[test]
fn a_screen_opens_on_its_default_focus() {
    let runtime = start(book(false, Pick::Second));
    assert_eq!(runtime.focused_index(), 1, "on Download, not More Info");
    let runtime = start(book(true, Pick::Second));
    assert_eq!(runtime.focused_index(), 3, "on Read, past the arrows");
}

/// Of two controls marked `default_focus`, the first in the tree wins.
#[test]
fn of_two_default_focuses_the_first_wins() {
    let runtime = start(book(true, Pick::Both));
    // Not the way on, the first stop; not Read, the second marked.
    assert_eq!(runtime.focused_index(), 2, "on More Info, the first marked");
}
