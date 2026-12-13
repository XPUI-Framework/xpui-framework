//! What a firmware that times its own keys says of a Confirm: held past its
//! long press, or the second of two, sends the focused control's region for
//! it; otherwise the Confirm is a plain one.

use core::cell::Cell;
use std::thread_local;

use super::fresh;
use crate::host::Key;
use crate::layout::{Modifiers, VStack};
use crate::screen::driver::Driver;
use crate::screen::{Runtime, Screen};
use crate::testing;
use crate::view::{InputMask, View};
use crate::widgets::Text;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pick {
    Open(usize),
    Options(usize),
}

thread_local! {
    static SENT: Cell<Option<Pick>> = const { Cell::new(None) };
}

/// Two rows, each with a region round it taking one thing only, as OPDS's
/// server rows have: the first a double press, the second a long press.
struct Shelf;

impl Screen for Shelf {
    type Message = Pick;

    fn body(&self) -> impl View<Pick> {
        let dune = Text::new("Dune").on_tap(Pick::Open(0)).focus_ring();
        let emma = Text::new("Emma").on_tap(Pick::Open(1)).focus_ring();
        VStack::new(0)
            .push(
                dune.on_double_press(Pick::Options(0))
                    .accepting(InputMask::DOUBLE_PRESS),
            )
            .push(
                emma.on_long_press(Pick::Options(1))
                    .accepting(InputMask::LONG_PRESS),
            )
    }

    fn update(&mut self, message: Pick) {
        SENT.with(|sent| sent.set(Some(message)));
    }
}

/// Sends `button` as `press` reports it, and answers what the screen got.
fn sent(runtime: &mut Runtime<Shelf>, press: fn(Key), button: Key) -> Option<Pick> {
    press(button);
    runtime.run_loop();
    runtime.render();
    SENT.with(Cell::take)
}

/// A held Confirm sends the focused control's long press, and a doubled one
/// its double press; each, where the control takes only the other, taps it,
/// as a plain Confirm does.
#[test]
fn a_held_or_doubled_confirm_sends_the_focused_controls_own_region() {
    fresh();
    let mut runtime = Runtime::new(Shelf);
    runtime.render();
    let on_dune = [
        sent(&mut runtime, testing::press_double, Key::Confirm),
        sent(&mut runtime, testing::press_long, Key::Confirm),
        sent(&mut runtime, testing::press, Key::Confirm),
    ];
    assert_eq!(
        on_dune,
        [
            Some(Pick::Options(0)),
            Some(Pick::Open(0)),
            Some(Pick::Open(0))
        ]
    );
    assert_eq!(sent(&mut runtime, testing::press, Key::Down), None);
    let on_emma = [
        sent(&mut runtime, testing::press_long, Key::Confirm),
        sent(&mut runtime, testing::press_double, Key::Confirm),
        sent(&mut runtime, testing::press, Key::Confirm),
    ];
    assert_eq!(
        on_emma,
        [
            Some(Pick::Options(1)),
            Some(Pick::Open(1)),
            Some(Pick::Open(1))
        ]
    );
}
