//! Focus comes back to its control when a screen pushed over it is popped,
//! however the screen on top changed what is under it: the OPDS browser's
//! catalogs, opened, added and edited from the list.
//!
//! `App` installs itself as the process-wide navigator, so these serialise on
//! a lock rather than racing each other for that global.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard};

use xpui::screen::Screen;
use xpui::{
    App, Button, ForEach, Key, LazyVStack, List, ListRow, Modifiers, NATURAL, ScrollView, Text,
    VStack, View, present, testing,
};

static SERIAL: Mutex<()> = Mutex::new(());

/// One `App` at a time, on a fresh board.
fn serial() -> MutexGuard<'static, ()> {
    let guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    testing::install();
    testing::reset();
    guard
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Msg {
    /// A row, by its index in the list.
    Row(usize),
    Notice,
    Add,
}

/// How the rows are laid out.
#[derive(Clone, Copy, Debug)]
enum Rows {
    /// A themed `List` of `ListRow`s.
    List,
    /// A `LazyVStack` in a `ScrollView`.
    Lazy,
    /// A plain `VStack` of buttons.
    Buttons,
}

/// What the screen on top saved, read again as the list shows: as the OPDS
/// browser reads its catalogs from the card.
#[derive(Default)]
struct Saved {
    rows: Cell<usize>,
    notice: Cell<bool>,
    /// The last message the list was sent.
    sent: Cell<Option<Msg>>,
}

/// A notice above the rows when there is one, the rows, and Add under them.
/// The notice is smaller than half a row, and neither it nor Add is a row's
/// size. Every message opens a screen over the list.
struct Catalogs {
    shape: Rows,
    rows: usize,
    notice: bool,
    saved: Rc<Saved>,
}

impl Catalogs {
    fn new(shape: Rows, saved: &Rc<Saved>) -> Self {
        Catalogs {
            shape,
            rows: saved.rows.get(),
            notice: saved.notice.get(),
            saved: saved.clone(),
        }
    }

    /// The rows, laid out as `shape` says: the other two shapes are `None`.
    fn rows(&self) -> impl View<Msg> + use<'_> {
        let count = self.rows;
        let list = match self.shape {
            Rows::List => Some(
                List::new()
                    .extend((0..count).map(|row| ListRow::new("Catalog").on_tap(Msg::Row(row)))),
            ),
            _ => None,
        };
        let lazy = match self.shape {
            Rows::Lazy => Some(ScrollView::new(LazyVStack::new(
                4,
                ForEach::new(0..count, |row| {
                    Text::new("Catalog")
                        .frame(NATURAL.width(200).height(40))
                        .on_tap(Msg::Row(row))
                }),
            ))),
            _ => None,
        };
        let buttons = match self.shape {
            Rows::Buttons => Some(
                VStack::new(4).extend((0..count).map(|row| Button::new("Catalog", Msg::Row(row)))),
            ),
            _ => None,
        };
        VStack::new(0).push(list).push(lazy).push(buttons)
    }
}

impl Screen for Catalogs {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let notice = Text::new("")
            .frame(NATURAL.width(8).height(8))
            .on_tap(Msg::Notice);
        VStack::new(4)
            .push_if(self.notice, notice)
            .push(self.rows())
            .push(Button::new("Add Catalog", Msg::Add))
    }

    fn update(&mut self, message: Msg) {
        self.saved.sent.set(Some(message));
        present(Editor);
    }

    fn on_uncover(&mut self) {
        self.rows = self.saved.rows.get();
        self.notice = self.saved.notice.get();
    }
}

/// What is pushed over the list: one button of its own.
struct Editor;

impl Screen for Editor {
    type Message = ();

    fn body(&self) -> impl View<()> {
        Button::new("Save", ())
    }

    fn update(&mut self, _message: ()) {}
}

/// Pushed under the list, so it sits deeper in the stack.
struct Below;

impl Screen for Below {
    type Message = ();

    fn body(&self) -> impl View<()> {
        Button::new("Below", ())
    }

    fn update(&mut self, _message: ()) {}
}

/// One frame with `button` pressed in it, and the paint after it.
fn press(app: &mut App, button: Key) {
    testing::press(button);
    app.tick();
    app.render_if_dirty();
}

/// `Catalogs` laid out as `shape` at `level` on the stack (0 is the root),
/// with `rows` rows, painted.
fn open(shape: Rows, level: usize, rows: usize) -> (App, Rc<Saved>) {
    let saved = Rc::new(Saved::default());
    saved.rows.set(rows);
    let mut app = if level == 0 {
        App::new(Catalogs::new(shape, &saved))
    } else {
        let mut app = App::new(Below);
        for _ in 1..level {
            app.push(Below);
        }
        app.push(Catalogs::new(shape, &saved));
        app
    };
    app.render();
    assert_eq!(app.depth(), level + 1);
    (app, saved)
}

/// Confirm on the control `stops` Downs from the top, which opens the
/// editor; `save` changes what the list reads under it, and Back pops it.
/// Returns what Confirm then sends from the list: the control focus is on.
fn edit_and_return(app: &mut App, saved: &Saved, stops: usize, save: impl Fn(&Saved)) -> Msg {
    let depth = app.depth();
    for _ in 0..stops {
        press(app, Key::Down);
    }
    press(app, Key::Confirm);
    assert_eq!(app.depth(), depth + 1, "Confirm opened the editor");
    save(saved);
    press(app, Key::Back);
    assert_eq!(app.depth(), depth, "Back popped the editor");
    press(app, Key::Confirm);
    saved.sent.get().expect("Confirm sent a message")
}

const SHAPES: [Rows; 3] = [Rows::List, Rows::Lazy, Rows::Buttons];
/// The two levels nearest the root, and deeper.
const LEVELS: [usize; 4] = [0, 1, 2, 3];

/// A catalog added under the editor leaves focus on Add Catalog. By its
/// place in the order, focus went to the last row, which Add pushed down.
#[test]
fn a_row_added_under_a_pushed_screen_leaves_focus_on_add() {
    let _guard = serial();
    for shape in SHAPES {
        for level in LEVELS {
            let (mut app, saved) = open(shape, level, 2);
            let sent = edit_and_return(&mut app, &saved, 2, |saved| saved.rows.set(3));
            assert_eq!(sent, Msg::Add, "{shape:?} at level {level}");
        }
    }
}

/// The row opened is the row focus comes back to, though a notice came in
/// above the list while it was covered. By its place in the order, focus
/// went to the row above it.
#[test]
fn the_row_opened_keeps_focus_when_a_notice_comes_in_above_it() {
    let _guard = serial();
    for shape in SHAPES {
        for level in LEVELS {
            let (mut app, saved) = open(shape, level, 3);
            let sent = edit_and_return(&mut app, &saved, 1, |saved| saved.notice.set(true));
            assert_eq!(sent, Msg::Row(1), "{shape:?} at level {level}");
        }
    }
}

/// The last row removed under the editor hands focus to the row now last,
/// not to the Add Catalog that moved up into its index.
#[test]
fn the_row_opened_removed_hands_focus_to_the_row_now_last() {
    let _guard = serial();
    for shape in SHAPES {
        for level in LEVELS {
            let (mut app, saved) = open(shape, level, 3);
            let sent = edit_and_return(&mut app, &saved, 2, |saved| saved.rows.set(2));
            assert_eq!(sent, Msg::Row(1), "{shape:?} at level {level}");
        }
    }
}

/// Nothing changed under the editor: focus is where it was, as by index.
#[test]
fn an_unchanged_list_keeps_focus_on_the_row_opened() {
    let _guard = serial();
    for shape in SHAPES {
        for level in LEVELS {
            let (mut app, saved) = open(shape, level, 3);
            let sent = edit_and_return(&mut app, &saved, 1, |_| {});
            assert_eq!(sent, Msg::Row(1), "{shape:?} at level {level}");
        }
    }
}
