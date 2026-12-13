//! The hint bar's Previous and Next say which way the keys walk from the
//! focused control: Up and Down from row to row, Left and Right along a tab
//! bar or any other row of controls.
//!
//! What is asserted is the word reaching the chrome, `Hint::Left` and
//! `Hint::Right`; which *word* each becomes is the board's business and is
//! asserted where the board is.

use xpui::screen::{Driver, Runtime};
use xpui::testing::{self, DrawOp};
use xpui::{
    Button, HStack, Hint, IconRef, Key, Label, NavigationScreen, Screen, Stepper, TabBar, VStack,
    View,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Msg {
    Row(usize),
    Tab(usize),
    Set(i32),
    Step(i32),
}

/// The host's own Up and Down: what a slot left to it says.
const UP_DOWN: [Option<&str>; 2] = [None, None];

/// The host's Left and Right.
const LEFT_RIGHT: [Option<&str>; 2] = [Some("<left>"), Some("<right>")];

/// The last bar painted: its Confirm slot, then Previous and Next.
fn bar() -> (Option<String>, [Option<String>; 2]) {
    testing::ops_log()
        .iter()
        .rev()
        .find_map(|op| match op {
            DrawOp::Hints(slots) => Some((slots[1].clone(), [slots[2].clone(), slots[3].clone()])),
            _ => None,
        })
        .expect("the screen paints a hint bar")
}

/// Previous and Next of the last bar painted.
fn moves() -> [Option<String>; 2] {
    bar().1
}

/// A pair of words, owned, to compare with what was painted.
fn words(pair: [Option<&str>; 2]) -> [Option<String>; 2] {
    pair.map(|word| word.map(String::from))
}

/// Two buttons, one under the other, over a tab bar of three cells.
struct Home {
    previous: Hint,
}

impl Screen for Home {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let tabs = ["Files", "Shelf", "Settings"]
            .iter()
            .enumerate()
            .map(|(index, &title)| Label::new(IconRef::new(index as u16 + 1), title));
        NavigationScreen::new(
            VStack::new(8)
                .push(Button::new("First", Msg::Row(0)))
                .push(Button::new("Second", Msg::Row(1))),
        )
        .footer(TabBar::new(tabs, Some(0)).on_select(Msg::Tab))
        .button_hints(
            Hint::Standard,
            Hint::Standard,
            self.previous.clone(),
            Hint::Standard,
        )
    }

    fn update(&mut self, _: Msg) {}
}

fn press(runtime: &mut Runtime<impl Screen<Message = Msg>>, button: Key) {
    testing::press(button);
    runtime.run_loop();
    runtime.render();
}

/// Up and Down over the buttons, Left and Right over every tab, the first
/// (reached from the button above it) and the last (whose Next wraps to the
/// top) included, and Up and Down again once the focus wraps back.
#[test]
fn the_moves_say_left_and_right_along_a_tab_bar() {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(Home {
        previous: Hint::Standard,
    });
    runtime.render();
    assert_eq!(moves(), words(UP_DOWN), "on the first button");
    press(&mut runtime, Key::Down);
    assert_eq!(moves(), words(UP_DOWN), "on the second button");
    for tab in 0..3 {
        press(&mut runtime, Key::Down);
        assert_eq!(moves(), words(LEFT_RIGHT), "on tab {tab}");
    }
    press(&mut runtime, Key::Down);
    assert_eq!(moves(), words(UP_DOWN), "back on the first button");
}

/// A screen that wrote its own word over Previous keeps it on a tab; Next,
/// left to the host, still turns to Right.
#[test]
fn a_screens_own_word_stands_along_a_row() {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(Home {
        previous: Hint::text("Back a tab"),
    });
    runtime.render();
    assert_eq!(moves(), [Some("Back a tab".into()), None]);
    for _ in 0..3 {
        press(&mut runtime, Key::Down);
    }
    assert_eq!(moves(), [Some("Back a tab".into()), Some("<right>".into())]);
}

/// A stepper beside a button: a row, with Confirm offering to open the value.
struct Light {
    value: i32,
}

impl Screen for Light {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        NavigationScreen::new(
            HStack::new(8)
                .push(
                    Stepper::new(self.value)
                        .on_change(Msg::Set)
                        .on_step(Msg::Step),
                )
                .push(Button::new("Reset", Msg::Row(0))),
        )
    }

    fn update(&mut self, message: Msg) {
        if let Msg::Set(value) = message {
            self.value = value;
        }
    }
}

/// An open value takes Previous and Next for itself, so they walk nothing and
/// keep the host's own words; closed, the row is walked again. Both words ride
/// in the one byte the Edit offer does, and neither hides the other.
#[test]
fn an_open_value_walks_nothing() {
    testing::install();
    testing::reset();
    testing::set_has_left_right_keys(false);
    let mut runtime = Runtime::new(Light { value: 5 });
    runtime.render();
    assert_eq!(bar(), (Some("<edit>".into()), words(LEFT_RIGHT)));
    press(&mut runtime, Key::Confirm);
    assert_eq!(bar(), (Some("<done>".into()), words(UP_DOWN)));
    press(&mut runtime, Key::Back);
    assert_eq!(bar(), (Some("<edit>".into()), words(LEFT_RIGHT)));
}
