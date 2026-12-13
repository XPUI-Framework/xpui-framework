//! A popup, through the runtime: drawn as part of a screen while its state
//! says so, or at once from `update` and gone with the next paint.
//!
//! `App` installs itself as the process-wide navigator, so these serialise on
//! a lock rather than racing each other for that global.

use std::sync::{Mutex, MutexGuard};

use xpui::screen::Screen;
use xpui::testing::{self, DrawOp};
use xpui::{App, Key, Modifiers, NavigationScreen, Popup, Text, View};

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    let guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    testing::install();
    testing::reset();
    guard
}

/// A book's screen: "Saving" over it while `saving`, a note in its cover,
/// and Confirm shows "Downloading" at once, then the book is on the card.
struct Book {
    saving: bool,
    saved: bool,
}

impl Screen for Book {
    type Message = ();

    fn body(&self) -> impl View<()> {
        let word = if self.saved { "Read" } else { "Download" };
        NavigationScreen::new(Text::new(word))
            .cover(Text::new("note"))
            .popup(self.saving.then(|| Popup::new("Saving")))
    }

    fn on_key(&self, key: Key) -> Option<()> {
        (key == Key::Confirm).then_some(())
    }

    fn update(&mut self, _message: ()) {
        let popup = Popup::new("Downloading").show();
        self.saved = true;
        popup.hide();
    }
}

/// The words drawn since the last reset, in order.
fn words() -> Vec<String> {
    testing::ops_log()
        .into_iter()
        .filter_map(|op| match op {
            DrawOp::Text { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

fn painted(saving: bool) -> App {
    let mut app = App::new(Book {
        saving,
        saved: false,
    });
    testing::reset();
    app.render();
    app
}

/// While the state says so, the popup is drawn last, over the screen, in the
/// cover's place; without it the cover stays.
#[test]
fn a_screens_popup_is_drawn_over_it_in_the_covers_place() {
    let _guard = serial();
    drop(painted(true));
    let shown = words();
    assert_eq!(
        shown.last().map(String::as_str),
        Some("Saving"),
        "{shown:?}"
    );
    assert!(!shown.iter().any(|word| word == "note"), "{shown:?}");
    drop(painted(false));
    let plain = words();
    assert!(plain.iter().any(|word| word == "note"), "{plain:?}");
    assert!(!plain.iter().any(|word| word == "Saving"), "{plain:?}");
}

/// Shown from `update`, it is drawn and refreshed over the screen as it was,
/// with nothing cleared; the paint after `update` starts from a clear panel
/// and shows the outcome, without it.
#[test]
fn a_popup_shown_in_update_is_gone_with_the_next_paint() {
    let _guard = serial();
    let mut app = painted(false);
    testing::reset();
    testing::press(Key::Confirm);
    app.tick();
    assert_eq!(testing::refreshes(), 1);
    assert_eq!(words(), ["Downloading"]);
    assert!(!testing::ops_log().contains(&DrawOp::Clear));
    assert!(app.is_dirty());
    testing::reset();
    app.render();
    assert_eq!(testing::ops_log().first(), Some(&DrawOp::Clear));
    let after = words();
    assert!(after.iter().any(|word| word == "Read"), "{after:?}");
    assert!(!after.iter().any(|word| word == "Downloading"), "{after:?}");
}

/// A download under a popup with a Cancel button, its stops counted.
struct Fetching {
    stops: std::rc::Rc<std::cell::Cell<u32>>,
}

#[derive(Clone, Debug, PartialEq)]
enum Fetch {
    Stop,
    Other,
}

impl Screen for Fetching {
    type Message = Fetch;

    fn body(&self) -> impl View<Fetch> {
        let popup = Popup::new("Downloading")
            .progress(40)
            .cancel("Cancel", Fetch::Stop);
        NavigationScreen::new(Text::new("Book").on_tap(Fetch::Other)).popup(Some(popup))
    }

    fn update(&mut self, message: Fetch) {
        if message == Fetch::Stop {
            self.stops.set(self.stops.get() + 1);
        }
    }
}

/// The last Cancel button's draws before its label: its paper, then its
/// mark.
fn cancel_drawn() -> Vec<DrawOp> {
    let ops = testing::ops_log();
    let label = ops
        .iter()
        .rposition(|op| matches!(op, DrawOp::Text { text, .. } if text == "Cancel"));
    label.map_or_else(Vec::new, |at| ops[at.saturating_sub(2)..at].to_vec())
}

/// The button holds the focus: Confirm sends its message, and so does Back,
/// which leaves the screen where it is, as under any dialog.
#[test]
fn a_popups_cancel_takes_confirm_and_back() {
    let _guard = serial();
    let stops = std::rc::Rc::default();
    let mut app = App::new(Fetching {
        stops: std::rc::Rc::clone(&stops),
    });
    app.render();
    testing::press(Key::Confirm);
    app.tick();
    app.render_if_dirty();
    testing::next_frame();
    testing::press(Key::Back);
    app.tick();
    app.render_if_dirty();
    assert_eq!(
        testing::dismissals(),
        0,
        "Back stops the work, not the screen"
    );
    assert!(app.is_running());
    assert_eq!(stops.get(), 2);
}

/// Under the message and its bar, a capsule of paper under the highlight
/// while it holds the focus, whatever the app's selection style, its label
/// in ink: a host may lay the light grey as dots over what is there.
#[test]
fn a_popups_cancel_is_marked_in_the_highlight_even_under_a_ring() {
    let _guard = serial();
    let stops = std::rc::Rc::default();
    let ring = xpui::SelectionStyle::ring();
    let mut app = App::new(Fetching { stops }).selection_style(ring);
    // The second paint, after the first walk put the focus on the button.
    app.render();
    app.render();
    let drawn = cancel_drawn();
    let [
        DrawOp::Shape {
            rect: paper,
            ink: xpui::Ink::White,
            stroke: None,
            ..
        },
        DrawOp::Shape {
            rect: mark,
            ink: xpui::Ink::LightGrey,
            stroke: None,
            ..
        },
    ] = drawn.as_slice()
    else {
        panic!("paper, then the highlight over it: {drawn:?}")
    };
    assert_eq!(paper, mark);
    let shown = words();
    assert_eq!(
        shown.last().map(String::as_str),
        Some("Cancel"),
        "{shown:?}"
    );
    let ink = testing::ops_log().into_iter().find_map(|op| match op {
        DrawOp::Text { text, ink, .. } if text == "Cancel" => Some(ink),
        _ => None,
    });
    assert_eq!(ink, Some(xpui::Ink::Black));
}
