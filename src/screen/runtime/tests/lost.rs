//! Focus whose control went away goes to the screen's default stop once
//! it is back, unless it was moved by hand meanwhile.

use core::cell::Cell;

use super::{Msg, fresh};
use crate::host::Key;
use crate::layout::{Modifiers, VStack};
use crate::screen::driver::Driver;
use crate::screen::{Runtime, Screen};
use crate::testing;
use crate::view::View;

/// A book: More and its default Download, which a Wait replaces while it
/// runs, above More or below it; a tick says it is done.
struct Book {
    busy: bool,
    done: Cell<bool>,
    wait_above: bool,
}

impl Book {
    fn new(wait_above: bool) -> Self {
        Book {
            busy: false,
            done: Cell::new(false),
            wait_above,
        }
    }
}

impl Screen for Book {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let busy = self.busy;
        let wait = || crate::Button::new("Wait", Msg::Chose);
        VStack::new(0)
            .push((busy && self.wait_above).then(wait))
            .push(crate::Button::new("More", Msg::Chose))
            .push((busy && !self.wait_above).then(wait))
            .push((!busy).then(|| crate::Button::new("Download", Msg::Grow).default_focus()))
    }

    fn update(&mut self, message: Msg) {
        if matches!(message, Msg::Grow) {
            self.busy = !self.busy;
        }
    }

    fn tick(&self) -> Option<Msg> {
        self.done.replace(false).then_some(Msg::Grow)
    }
}

/// Download goes, focus stands in on More (the same index), and comes back
/// to Download when it is there again, not to More, where it stood.
#[test]
fn focus_lost_with_its_control_goes_to_the_default_when_it_is_back() {
    fresh();
    let mut runtime = Runtime::new(Book::new(true));
    runtime.render();
    assert_eq!(runtime.focused_index(), 1, "the screen opens on Download");
    testing::press(Key::Confirm);
    runtime.run_loop();
    testing::next_frame();
    runtime.render();
    assert_eq!(runtime.focused_index(), 1, "Download is put away: More");
    runtime.screen().done.set(true);
    runtime.run_loop();
    runtime.render();
    assert_eq!(
        runtime.focused_index(),
        1,
        "Download, the default, not More"
    );
}

/// Focus put on More by hand while Download is away stays there.
#[test]
fn focus_moved_by_hand_is_not_lost() {
    fresh();
    let mut runtime = Runtime::new(Book::new(false));
    runtime.render();
    testing::press(Key::Confirm);
    runtime.run_loop();
    testing::next_frame();
    runtime.render();
    assert_eq!(runtime.focused_index(), 1, "Download is put away: Wait");
    testing::press(Key::Up);
    runtime.run_loop();
    testing::next_frame();
    runtime.render();
    assert_eq!(runtime.focused_index(), 0, "up to More");
    runtime.screen().done.set(true);
    runtime.run_loop();
    runtime.render();
    assert_eq!(
        runtime.focused_index(),
        0,
        "it stays on More, where it was put"
    );
}
