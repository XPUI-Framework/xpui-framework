//! Components written as views: a body composed from the same API a screen
//! uses, reading a model it borrows and sending what its parent chose.

#![cfg(feature = "inspect")]

use xpui::screen::{Driver, Runtime};
use xpui::testing::Node;
use xpui::testing::{self, Report};
use xpui::{
    Badge, BadgeState, Button, Element, ForEach, InputMask, Interactions, Modifiers, PagedView,
    Paging, Point, PushButton, Screen, Size, Text, View, ViewExt, hstack, vstack,
};

/// The model the screen owns and every row reads.
struct Book {
    title: &'static str,
    read: u32,
}

/// One book: its title, how far it is read, and a button that opens it.
///
/// The row borrows the book it shows; what opening it sends is the parent's
/// choice: the row knows its index, the screen knows its message.
struct BookRow<'a, M> {
    book: &'a Book,
    index: usize,
    on_open: fn(usize) -> M,
}

impl<M: Clone + 'static> View for BookRow<'_, M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        let state = match self.book.read {
            100 => BadgeState::Done,
            _ => BadgeState::Todo,
        };
        hstack![8;
            Text::new(self.book.title),
            Badge::new(format!("{}%", self.book.read)).state(state),
            PushButton::new("Open", (self.on_open)(self.index)),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Msg {
    Open(usize),
}

struct Library {
    shelf: Vec<Book>,
    opened: Vec<usize>,
}

impl Library {
    /// A part of the screen's body built by a method of its own, borrowing
    /// the screen as the body does.
    fn header(&self) -> impl Element<Msg> {
        Text::new(format!("{} books", self.shelf.len())).bold()
    }
}

impl Screen for Library {
    type Message = Msg;

    fn body(&self) -> impl Element<Msg> {
        vstack![12;
            self.header(),
            ForEach::new(self.shelf.iter().enumerate(), |(index, book)| BookRow {
                book,
                index,
                on_open: Msg::Open,
            }),
        ]
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Open(index) => self.opened.push(index),
        }
    }
}

fn library() -> Library {
    Library {
        shelf: vec![
            Book {
                title: "Middlemarch",
                read: 40,
            },
            Book {
                title: "Emma",
                read: 100,
            },
        ],
        opened: Vec::new(),
    }
}

fn painted(runtime: &mut Runtime<Library>) -> Vec<Report> {
    testing::reset();
    runtime.render();
    testing::reports()
}

fn of_kind<'r>(reports: &'r [Report], kind: &str) -> Vec<&'r Report> {
    reports
        .iter()
        .filter(|report| report.kind == kind)
        .collect()
}

#[test]
fn a_view_reports_its_components_as_a_hand_written_one_did() {
    testing::install();
    let mut runtime = Runtime::new(library());
    let reports = painted(&mut runtime);

    let header = of_kind(&reports, "text")[0];
    assert_eq!(header.label, "2 books");
    let buttons = of_kind(&reports, "button");
    let summary: Vec<_> = buttons
        .iter()
        .map(|button| {
            (
                button.label.as_str(),
                button.prop("style"),
                button.prop("focused"),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("Open", Some("bordered"), Some("yes")),
            ("Open", Some("bordered"), Some("no")),
        ],
        "{reports:#?}"
    );
    let badges: Vec<_> = of_kind(&reports, "badge")
        .iter()
        .map(|badge| (badge.label.as_str(), badge.prop("state")))
        .collect();
    assert_eq!(badges, [("40%", Some("todo")), ("100%", Some("done"))]);
    assert!(
        of_kind(&reports, "focus").is_empty(),
        "a button rings itself without a second report: {reports:#?}"
    );
}

#[test]
fn the_callback_the_parent_chose_reaches_its_update_by_key() {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(library());
    runtime.render();

    testing::press(Button::Down);
    runtime.loop_();
    let reports = painted(&mut runtime);
    let focused: Vec<_> = of_kind(&reports, "button")
        .iter()
        .map(|button| button.prop("focused"))
        .collect();
    assert_eq!(
        focused,
        [Some("no"), Some("yes")],
        "focus moved to the second row"
    );

    testing::press(Button::Confirm);
    runtime.loop_();
    assert_eq!(runtime.screen().opened, [1]);
}

#[test]
fn a_tap_on_a_rows_button_sends_that_rows_message() {
    testing::install();
    testing::reset();
    let screen = library();
    let mut tree = Element::lower(screen.body());
    tree.measure(testing::screen());
    let mut out = Interactions::new(0);
    tree.interactions(Point::ORIGIN, &mut out);
    tree.render(Point::ORIGIN);
    let reports = testing::reports();

    let second = of_kind(&reports, "button")[1].rect;
    let centre = Point::new(
        second.x() + second.width() / 2,
        second.y() + second.height() / 2,
    );
    let sent = out
        .items()
        .iter()
        .rev()
        .find(|item| item.mask.contains(InputMask::TAP) && item.rect.contains(centre))
        .and_then(|item| item.trigger.resolve_at(item.rect, centre));
    assert_eq!(sent, Some(Msg::Open(1)));
}

/// A component with messages of its own, one per row: `map_with` hands each
/// row's index along, so the screen hears which row sent it.
#[test]
fn a_rows_own_message_arrives_with_its_index() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum RowMsg {
        Remove,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum ShelfMsg {
        Row(usize, RowMsg),
    }

    testing::install();
    testing::reset();
    let row = |index: usize| {
        Text::new("Remove")
            .frame(200, 40)
            .on_tap(RowMsg::Remove)
            .map_with(index, ShelfMsg::Row)
    };
    let mut tree = Element::lower(vstack![0; row(0), row(1), row(2)]);
    tree.measure(testing::screen());
    let mut out = Interactions::new(0);
    tree.interactions(Point::ORIGIN, &mut out);
    let on_second = Point::new(100, 60);
    let sent = out
        .items()
        .iter()
        .find(|item| item.mask.contains(InputMask::TAP) && item.rect.contains(on_second))
        .and_then(|item| item.trigger.resolve_at(item.rect, on_second));
    assert_eq!(sent, Some(ShelfMsg::Row(1, RowMsg::Remove)));
}

/// A paged view takes components that borrow the model, the way a stack
/// does: rows cut into pages, each row a `View` reading a book it does not
/// own. Two rows on a page with room for one make two pages, and the first
/// shows the first book.
#[test]
fn a_paged_view_takes_rows_that_borrow_their_books() {
    testing::install();
    let model = library();
    let paging = Paging::new();
    let rows = model.shelf.iter().enumerate().map(|(index, book)| BookRow {
        book,
        index,
        on_open: Msg::Open,
    });
    let mut paged = testing::lower(PagedView::new(paging.clone(), 8, rows));
    let mut row = testing::lower(BookRow {
        book: &model.shelf[0],
        index: 0,
        on_open: Msg::Open,
    });
    row.measure(Size::new(480, 800));
    paged.measure(Size::new(480, row.size().height + 4));
    assert_eq!(paging.count(), 2);

    testing::reset();
    paged.render(Point::ORIGIN);
    let drawn: Vec<String> = testing::drawn_text()
        .into_iter()
        .map(|draw| draw.2)
        .collect();
    assert!(
        drawn.iter().any(|text| text == "Middlemarch"),
        "drawn: {drawn:?}"
    );
    assert!(!drawn.iter().any(|text| text == "Emma"), "drawn: {drawn:?}");
}
