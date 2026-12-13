//! Paging through a whole app: with the keys, the focus stays on the button
//! pressed, so Confirm held on the way on keeps turning forward; a swipe turns
//! too, and the bar shows the page.

use std::sync::{Mutex, MutexGuard};

#[cfg(feature = "touch")]
use xpui::host::SwipeDir;
use xpui::{App, Key, NavigationScreen, PagedView, Paging, Screen, Text, View, join, testing};

/// The navigator an `App` installs is one for the whole process, so these run
/// one at a time.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    let guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    testing::install();
    testing::reset();
    guard
}

#[derive(Clone)]
enum Msg {
    Back,
    On,
}

struct Pages(Paging);

impl Screen for Pages {
    type Message = Msg;
    fn body(&self) -> impl View<Msg> {
        let rows = (0..200).map(|number| Text::new(join!("Row ", number)));
        NavigationScreen::new(PagedView::new(self.0.clone(), 4, rows).turns(Msg::Back, Msg::On))
            .title("Log")
            .paging(self.0.clone())
    }
    fn update(&mut self, message: Msg) {
        match message {
            Msg::Back => self.0.previous(),
            Msg::On => self.0.next(),
        };
    }
}

#[test]
fn confirm_held_on_next_walks_to_the_last_page_and_stays() {
    let _guard = serial();
    let paging = Paging::new();
    let mut app = App::new(Pages(paging.clone()));
    app.render();
    let count = paging.count();
    assert!(count >= 4, "enough pages to walk: {count}");
    // Next is the first stop: Confirm turns from the very first press.
    let mut seen = vec![paging.page()];
    for _ in 0..count + 1 {
        testing::press(Key::Confirm);
        app.tick();
        app.render();
        seen.push(paging.page());
    }
    let expected: Vec<usize> = (0..count).chain([count - 1, count - 1]).collect();
    assert_eq!(
        seen, expected,
        "forward one page a press, then held at the last"
    );
}

fn bar_shows(page: &str) -> bool {
    testing::ops_log()
        .iter()
        .any(|op| op.to_line().contains(&join!("\"", page, "\"")))
}

#[cfg(feature = "touch")]
#[test]
fn a_swipe_turns_the_page_and_the_bar_says_which() {
    let _guard = serial();
    let paging = Paging::new();
    let mut app = App::new(Pages(paging.clone()));
    app.render();
    let count = paging.count();
    assert!(bar_shows(&join!("1/", count)), "{:?}", testing::ops_log());

    testing::set_swipe(SwipeDir::Up);
    app.tick();
    testing::reset();
    app.render();
    assert_eq!(paging.page(), 1, "up turns on, not the focus");
    assert!(bar_shows(&join!("2/", count)));

    testing::set_swipe(SwipeDir::Down);
    app.tick();
    assert_eq!(paging.page(), 0, "down turns back");
    // The focus mark, the highlight, before and after a swipe down on the
    // first page.
    let ring = || {
        testing::ops_log()
            .iter()
            .map(|op| op.to_line())
            .filter(|line| line.ends_with("fill light-grey"))
            .collect::<Vec<_>>()
    };
    testing::reset();
    app.render();
    let before = ring();
    assert_eq!(before.len(), 1, "one control holds the focus");
    testing::set_swipe(SwipeDir::Down);
    app.tick();
    testing::reset();
    app.render();
    assert_eq!(paging.page(), 0, "and the first page stays");
    assert_eq!(ring(), before, "nor does the swipe walk the focus");
}

/// On a host that moves a selection forward with a swipe down, a swipe down
/// turns on, as it moves on through a list.
#[cfg(feature = "touch")]
#[test]
fn a_page_turns_the_way_the_host_moves_a_selection() {
    let _guard = serial();
    let paging = Paging::new();
    // The host's way first: it is the host's for the app's life, and the
    // tree a paint walks already reads it.
    testing::set_swipe_moves_selection(true);
    let mut app = App::new(Pages(paging.clone()));
    app.render();
    testing::set_swipe(SwipeDir::Down);
    app.tick();
    assert_eq!(paging.page(), 1, "down turns on here");
    testing::set_swipe(SwipeDir::Up);
    app.tick();
    testing::set_swipe_moves_selection(false);
    assert_eq!(paging.page(), 0, "and up turns back");
}

#[test]
fn a_pushed_screen_shows_its_page_too() {
    let _guard = serial();
    let paging = Paging::new();
    let mut app = App::new(Pages(Paging::new()));
    app.push(Pages(paging.clone()));
    app.render();
    assert_eq!(app.depth(), 2);
    assert!(
        testing::ops_log()
            .iter()
            .any(|op| op.to_line().ends_with("480x1) filled")),
        "pushed: the bar is ruled"
    );
    assert!(
        bar_shows(&join!("1/", paging.count())),
        "{:?}",
        testing::ops_log()
    );
}

/// A screen whose title is too long for its bar, and which may set a detail
/// after its paging.
struct Titled(Paging, Option<&'static str>);

impl Screen for Titled {
    type Message = Msg;
    fn body(&self) -> impl View<Msg> {
        let rows = (0..200).map(|number| Text::new(join!("Row ", number)));
        // Long when the bar shows the page; short beside a detail, which a
        // long title would squeeze out as it should.
        let title = match self.1 {
            None => {
                "A title far too long to fit beside anything in the bar, ever, on any panel this framework will ever be asked to draw on"
            }
            Some(_) => "Log",
        };
        let screen = NavigationScreen::new(
            PagedView::new(self.0.clone(), 4, rows).turns(Msg::Back, Msg::On),
        )
        .title(title)
        .paging(self.0.clone());
        match self.1 {
            Some(detail) => screen.detail(detail),
            None => screen,
        }
    }
    fn update(&mut self, _: Msg) {}
}

/// The bar cuts a long title short of room for the page number, and a detail
/// set after the paging takes the page's place rather than drawing over it.
#[test]
fn a_long_title_leaves_room_for_the_page_and_the_last_of_detail_and_paging_wins() {
    let _guard = serial();
    let paging = Paging::new();
    let mut app = App::new(Titled(paging.clone(), None));
    app.render();
    let page = join!("1/", paging.count());
    let end = testing::ops_log().iter().find_map(|op| match op {
        testing::DrawOp::Text { origin, text, .. } if *text == page => {
            Some(origin.x + xpui::Font::ui().text_width(&page))
        }
        _ => None,
    });
    let right = testing::SCREEN_WIDTH - testing::SIDE_PADDING;
    assert!(
        end.is_some_and(|end| end <= right),
        "the page ends inside the bar: {end:?} vs {right}"
    );

    testing::reset();
    let mut app = App::new(Titled(paging.clone(), Some("Draft")));
    app.render();
    assert!(bar_shows("Draft"));
    assert!(
        !bar_shows(&join!("1/", paging.count())),
        "the detail came last"
    );
}
