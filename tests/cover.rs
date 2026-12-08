//! A screen hidden by a push is told, and told again when a pop shows it, so
//! it can let go of what it can build again: a feed several levels deep need
//! not hold every page above it in memory.
//!
//! `App` installs itself as the process-wide navigator, so these serialise on
//! a lock rather than racing each other for that global.

use std::sync::{Mutex, MutexGuard};

use xpui::screen::Screen;
use xpui::{App, Button, Element, NavigationScreen, Text, finish_screen, present, testing, vstack};

static SERIAL: Mutex<()> = Mutex::new(());

/// What each screen was told, in order, as `"name event"`.
static TOLD: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// One `App` at a time, and a clean record of what was told.
fn serial() -> MutexGuard<'static, ()> {
    let guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    testing::install();
    testing::reset();
    told().clear();
    guard
}

fn told() -> MutexGuard<'static, Vec<String>> {
    TOLD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Writes down every lifecycle call it gets, and finishes on Confirm.
struct Feed {
    name: &'static str,
    overlay: bool,
}

impl Feed {
    fn new(name: &'static str) -> Self {
        Feed {
            name,
            overlay: false,
        }
    }

    fn overlay(name: &'static str) -> Self {
        Feed {
            name,
            overlay: true,
        }
    }

    fn tell(&self, event: &str) {
        told().push(format!("{} {event}", self.name));
    }
}

impl Screen for Feed {
    type Message = ();

    fn body(&self) -> impl Element<Self::Message> {
        NavigationScreen::new(vstack![0; Text::new(self.name)])
    }

    fn update(&mut self, _message: Self::Message) {}

    fn on_key(&self, key: Button) -> Option<Self::Message> {
        if key == Button::Confirm {
            finish_screen();
        }
        None
    }

    fn is_overlay(&self) -> bool {
        self.overlay
    }

    fn on_enter(&mut self) {
        self.tell("enter");
    }

    fn on_cover(&mut self) {
        self.tell("cover");
    }

    fn on_uncover(&mut self) {
        self.tell("uncover");
    }

    fn on_exit(&mut self) {
        self.tell("exit");
    }
}

/// Finishes and presents its successor in the same frame: a replacement.
struct Replacer;

impl Screen for Replacer {
    type Message = ();

    fn body(&self) -> impl Element<Self::Message> {
        NavigationScreen::new(vstack![0; Text::new("search")])
    }

    fn update(&mut self, _message: Self::Message) {}

    fn on_key(&self, key: Button) -> Option<Self::Message> {
        if key == Button::Confirm {
            finish_screen();
            present(Feed::new("results"));
        }
        None
    }
}

/// Pops the top screen, the way a screen finishing itself does.
fn pop(app: &mut App) {
    testing::press(Button::Confirm);
    app.tick();
}

/// The one beneath is covered before the new one enters, and uncovered after
/// the one above has gone; it is not entered again.
#[test]
fn a_push_covers_the_screen_beneath_and_the_pop_uncovers_it() {
    let _guard = serial();
    let mut app = App::new(Feed::new("catalogs"));
    app.push(Feed::new("feed"));
    pop(&mut app);

    assert_eq!(
        *told(),
        [
            "catalogs enter",
            "catalogs cover",
            "feed enter",
            "feed exit",
            "catalogs uncover",
        ]
    );
}

/// An overlay hides nothing: the screen beneath still shows, so it is neither
/// covered nor uncovered.
#[test]
fn an_overlay_neither_covers_nor_uncovers() {
    let _guard = serial();
    let mut app = App::new(Feed::new("catalogs"));
    app.push(Feed::overlay("sheet"));
    pop(&mut app);

    assert_eq!(*told(), ["catalogs enter", "sheet enter", "sheet exit"]);
}

/// A screen pushed over an overlay hides both the overlay and the screen that
/// showed beneath it, and its pop shows both again, bottom first.
#[test]
fn a_push_over_an_overlay_covers_everything_that_showed() {
    let _guard = serial();
    let mut app = App::new(Feed::new("catalogs"));
    app.push(Feed::overlay("sheet"));
    told().clear();
    app.push(Feed::new("feed"));
    pop(&mut app);

    assert_eq!(
        *told(),
        [
            "sheet cover",
            "catalogs cover",
            "feed enter",
            "feed exit",
            "catalogs uncover",
            "sheet uncover",
        ]
    );
}

/// A screen replacing the top one goes where it was: what is beneath stays
/// hidden throughout, so it is neither uncovered nor covered again.
#[test]
fn a_replacement_leaves_the_screen_beneath_covered() {
    let _guard = serial();
    let mut app = App::new(Feed::new("catalogs"));
    app.push(Replacer);
    told().clear();
    testing::press(Button::Confirm);
    app.tick();

    assert_eq!(app.depth(), 2);
    assert_eq!(*told(), ["results enter"]);
}

/// Going home pops every screen above the root and uncovers only the root:
/// the screens between are dropped without being woken.
#[test]
fn going_home_uncovers_only_the_root() {
    let _guard = serial();
    let mut app = App::new(Feed::new("catalogs"));
    app.push(Feed::new("feed"));
    app.push(Feed::new("entry"));
    told().clear();
    app.home_gesture();

    assert_eq!(*told(), ["entry exit", "feed exit", "catalogs uncover"]);
}
