//! A long list in a [`LazyVStack`]: the heap and the allocations of a frame
//! are those of the rows in sight wherever it is scrolled, and a row is known
//! by its index.
//!
//! A shelf of rows 40 px tall under a one-line header, all in a scroll view
//! that is the whole 480×800 panel.

mod appear;
mod heap;
mod identity;

use core::cell::Cell;
use std::format;
use std::string::String;
use std::vec::Vec;

use super::Core;
use crate::host::Key;
use crate::layout::{ForEach, LazyVStack, Modifiers, NATURAL, ScrollView, VStack};
use crate::screen::driver::Driver;
use crate::screen::{Runtime, Screen};
use crate::testing;
use crate::view::{Interactions, View};
use crate::widgets::Text;

/// A row's height, and a row's after [`TALLER`].
const ROW: i32 = 40;
const TALL_ROW: i32 = 60;
/// The header's message; and the message that makes every row taller.
const HEADER: usize = usize::MAX;
const TALLER: usize = usize::MAX - 1;

/// `rows` rows, each sending its index; with a label each, and a header above
/// them, when `labelled`. Without, a frame draws no text and allocates for
/// nothing but the rows: the same wherever the list is scrolled.
struct Shelf {
    rows: usize,
    labelled: bool,
    labels: Vec<String>,
    tall: bool,
    opened: Option<usize>,
    /// The bytes the heap held when the last update ran.
    held: isize,
    /// How many rows its body has built, read by tests only.
    built: Cell<usize>,
}

impl Shelf {
    fn new(rows: usize, labelled: bool) -> Self {
        let labels = match labelled {
            true => (0..rows).map(|row| format!("book {row:04}")).collect(),
            false => Vec::new(),
        };
        Shelf {
            rows,
            labelled,
            labels,
            tall: false,
            opened: None,
            held: 0,
            built: Cell::new(0),
        }
    }
}

impl Screen for Shelf {
    type Message = usize;

    fn body(&self) -> impl View<usize> {
        let height = if self.tall { TALL_ROW } else { ROW };
        let rows = LazyVStack::new(
            0,
            ForEach::new(0..self.rows, move |row| {
                self.built.set(self.built.get() + 1);
                let label = self.labels.get(row).map_or("", String::as_str);
                let framed =
                    Modifiers::<usize>::frame(Text::new(label), NATURAL.width(200).height(height));
                framed.on_tap(row)
            }),
        );
        let header = self.labelled.then(|| Text::new("Shelf").on_tap(HEADER));
        ScrollView::new(VStack::new(0).push(header).push(rows))
    }

    fn update(&mut self, message: usize) {
        self.held = testing::allocations::live_bytes();
        match message {
            TALLER => self.tall = true,
            row => self.opened = Some(row),
        }
    }
}

/// `shelf`, pushed on a fresh board with keys and touch, not yet painted.
fn pushed(shelf: Shelf) -> Runtime<Shelf> {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(shelf);
    runtime.on_enter();
    runtime
}

/// `shelf`, pushed and painted once.
fn open(shelf: Shelf) -> Runtime<Shelf> {
    let mut runtime = pushed(shelf);
    paint(&mut runtime);
    runtime
}

/// A paint, with what the fake recorded of the last one dropped first: a
/// frame then holds only what it draws.
fn paint(runtime: &mut Runtime<Shelf>) {
    testing::reset();
    runtime.render();
}

/// One frame of whatever input is pending, and the paint after it when it
/// asked for one.
fn frame(runtime: &mut Runtime<Shelf>) {
    let before = testing::updates();
    runtime.run_loop();
    testing::next_frame();
    if testing::updates() > before {
        paint(runtime);
    }
}

/// `button` pressed, in a frame of its own.
fn press(runtime: &mut Runtime<Shelf>, button: Key) {
    testing::press(button);
    frame(runtime);
}

/// `button` pressed until focus is on stop `stop`: a test fails, rather than
/// spins, when two thousand presses do not get it there.
fn press_to(runtime: &mut Runtime<Shelf>, button: Key, stop: usize) {
    for _ in 0..2000 {
        if runtime.focused_index() == stop {
            return;
        }
        press(runtime, button);
    }
    panic!(
        "focus is on {} after 2,000 presses, not on {stop}",
        runtime.focused_index()
    );
}

/// A swipe, in a frame of its own.
#[cfg(feature = "touch")]
fn swipe(runtime: &mut Runtime<Shelf>, direction: crate::host::SwipeDir) {
    testing::set_swipe(direction);
    frame(runtime);
}

/// The table a tree built now declares, as routing reads it.
fn table(runtime: &Runtime<Shelf>) -> Interactions<usize> {
    let core: &Core<'_, usize> = runtime;
    core.collect()
}

/// The rows the table declares, by the message each sends.
fn declared(table: &Interactions<usize>) -> Vec<usize> {
    table
        .focusables()
        .filter_map(|(_, item)| match item.trigger {
            crate::view::Trigger::Message(row) if row < TALLER => Some(row),
            _ => None,
        })
        .collect()
}
