//! What a screen shows is a function of its state, and its state changes only
//! in `update` and the lifecycle hooks: so the tree built for input declares
//! what the last paint walked, until one of them runs.
//!
//! Under `testing` the runtime keeps what the paint declared and compares, so
//! a screen breaking that rule fails here rather than misrouting a tap on a
//! device.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard};

use xpui::screen::{Driver, Runtime, Screen};
use xpui::{App, Button, Element, Modifiers, NavigationScreen, Text, testing, vstack};

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    let guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    testing::install();
    testing::reset();
    guard
}

/// One frame with `button` pressed in it, and no paint after it.
fn route(app: &mut App, button: Button) {
    testing::press(button);
    app.tick();
}

/// Two rows, or three: how many is `rows`, which `update` sets from a
/// message, or a test sets from outside.
struct Rows {
    rows: Rc<Cell<usize>>,
    chosen: Rc<Cell<Option<usize>>>,
    /// Whether each lifecycle hook adds a row.
    hooks_grow: bool,
}

impl Rows {
    fn hook(&mut self) {
        if self.hooks_grow {
            self.rows.set(self.rows.get() + 1);
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Msg {
    Chose(usize),
    Grow,
}

impl Screen for Rows {
    type Message = Msg;

    fn body(&self) -> impl Element<Msg> {
        let mut rows = vstack![0];
        for row in 0..self.rows.get() {
            rows = rows.push(Text::new("row").on_tap(Msg::Chose(row)));
        }
        NavigationScreen::new(rows)
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Chose(row) => self.chosen.set(Some(row)),
            Msg::Grow => self.rows.set(self.rows.get() + 1),
        }
    }

    fn on_key(&self, key: Button) -> Option<Msg> {
        (key == Button::Right).then_some(Msg::Grow)
    }

    // A hook may change the state as `update` does.
    fn on_enter(&mut self) {
        self.hook();
    }

    fn on_cover(&mut self) {
        self.hook();
    }

    fn on_uncover(&mut self) {
        self.hook();
    }

    fn on_exit(&mut self) {
        self.hook();
    }

    fn handle_home_gesture(&mut self) -> bool {
        self.hook();
        true
    }
}

fn rows(count: usize) -> (App, Rc<Cell<usize>>, Rc<Cell<Option<usize>>>) {
    let rows = Rc::new(Cell::new(count));
    let chosen = Rc::new(Cell::new(None));
    let app = App::new(Rows {
        rows: rows.clone(),
        chosen: chosen.clone(),
        hooks_grow: false,
    });
    (app, rows, chosen)
}

/// The rule broken: the tree changed with no update. Routing against what was
/// painted is what notices.
#[test]
#[should_panic(expected = "`body` must read only the screen's state")]
fn a_tree_that_changes_with_no_update_is_caught() {
    let _guard = serial();
    let (mut app, rows, _) = rows(2);
    app.render();
    rows.set(3);
    route(&mut app, Button::Confirm);
}

/// A message changes the state, so the table painted before it is not the
/// one the next input meets, even before anything is painted again.
#[test]
fn an_update_lets_go_of_the_painted_table() {
    let _guard = serial();
    let (mut app, rows, chosen) = rows(2);
    app.render();
    route(&mut app, Button::Right);
    assert_eq!(rows.get(), 3);
    for _ in 0..3 {
        route(&mut app, Button::Down);
    }
    route(&mut app, Button::Confirm);
    assert_eq!(
        chosen.get(),
        Some(0),
        "three rows to walk, so three Downs wrap"
    );
}

/// Each lifecycle hook, and the home gesture, may change the state: the
/// table painted before one is not the one the input after it meets.
#[test]
fn every_hook_lets_go_of_the_painted_table() {
    let _guard = serial();
    let hooks: [(&str, fn(&mut dyn Driver)); 5] = [
        ("on_enter", |driver| driver.on_enter()),
        ("on_cover", |driver| driver.on_cover()),
        ("on_uncover", |driver| driver.on_uncover()),
        ("on_exit", |driver| driver.on_exit()),
        ("handle_home_gesture", |driver| {
            driver.handle_home_gesture();
        }),
    ];
    for (name, hook) in hooks {
        let rows = Rc::new(Cell::new(2));
        let chosen = Rc::new(Cell::new(None));
        let mut runtime = Runtime::new(Rows {
            rows: rows.clone(),
            chosen: chosen.clone(),
            hooks_grow: true,
        });
        runtime.render();
        hook(&mut runtime);
        assert_eq!(rows.get(), 3, "{name} adds a row");
        for _ in 0..3 {
            testing::press(Button::Down);
            runtime.loop_();
        }
        testing::press(Button::Confirm);
        runtime.loop_();
        assert_eq!(
            chosen.get(),
            Some(0),
            "{name}: three rows, so three Downs wrap"
        );
    }
}
