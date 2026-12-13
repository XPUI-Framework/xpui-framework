//! `on_appear`: a view sends its message once it comes into sight, once
//! for each arrival, not on every frame; in a lazy stack, a row as it is
//! scrolled to, and again only after it left and came back.

use std::vec::Vec;

use crate::host::Key;
use crate::layout::{ForEach, LazyVStack, Modifiers, NATURAL, ScrollView, VStack};
use crate::screen::driver::Driver;
use crate::screen::{Runtime, Screen};
use crate::testing;
use crate::view::{Either, View};
use crate::widgets::Text;

/// A note that sends [`NOTE`] as it appears, over `rows` rows of 40 px in a
/// scroll view, each sending its index on a tap; the rows in `marked` send
/// `MARK + row` as they appear.
struct Shelf {
    rows: usize,
    marked: Vec<usize>,
    /// Every message an appearance sent, in order.
    appeared: Vec<usize>,
}

const NOTE: usize = 10_000;
const MARK: usize = 20_000;

impl Screen for Shelf {
    type Message = usize;

    fn body(&self) -> impl View<usize> {
        let rows = LazyVStack::new(
            0,
            ForEach::new(0..self.rows, move |row| {
                let framed =
                    Modifiers::<usize>::frame(Text::new("book"), NATURAL.width(200).height(40))
                        .on_tap(row);
                match self.marked.contains(&row) {
                    true => Either::First(framed.on_appear(MARK + row)),
                    false => Either::Second(framed),
                }
            }),
        );
        let note = Text::new("Shelf").on_appear(NOTE);
        ScrollView::new(VStack::new(0).push(note).push(rows))
    }

    fn update(&mut self, message: usize) {
        if message >= NOTE {
            self.appeared.push(message);
        }
    }
}

/// `shelf`, pushed on a fresh board with keys and touch, and painted.
fn open(shelf: Shelf) -> Runtime<Shelf> {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(shelf);
    runtime.on_enter();
    runtime.render();
    settle(&mut runtime);
    runtime
}

/// Quiet frames, each painted when it asked, until one asks for nothing:
/// as a board runs after an input.
fn settle(runtime: &mut Runtime<Shelf>) {
    for _ in 0..20 {
        let before = testing::updates();
        runtime.run_loop();
        testing::next_frame();
        if testing::updates() == before {
            return;
        }
        testing::reset();
        runtime.render();
    }
    panic!("twenty frames in a row asked for a paint");
}

/// `button` pressed `times` times, each frame painted and settled.
fn press(runtime: &mut Runtime<Shelf>, button: Key, times: usize) {
    for _ in 0..times {
        testing::press(button);
        let before = testing::updates();
        runtime.run_loop();
        testing::next_frame();
        if testing::updates() > before {
            testing::reset();
            runtime.render();
        }
        settle(runtime);
    }
}

fn appeared(runtime: &Runtime<Shelf>) -> &[usize] {
    &runtime.screen().appeared
}

/// A view outside a lazy stack sends once, after the first paint, however
/// many frames follow.
#[test]
fn a_view_appears_once() {
    let mut runtime = open(Shelf {
        rows: 3,
        marked: Vec::new(),
        appeared: Vec::new(),
    });
    assert_eq!(appeared(&runtime), [NOTE]);
    for _ in 0..3 {
        testing::reset();
        runtime.render();
        settle(&mut runtime);
    }
    press(&mut runtime, Key::Down, 2);
    assert_eq!(appeared(&runtime), [NOTE], "once, not every frame");
}

/// A row sends as it is scrolled into sight, once; scrolled away and back,
/// it sends again. Two that come into sight together send one a frame,
/// each once.
#[test]
fn a_row_appears_as_it_is_scrolled_to() {
    let mut runtime = open(Shelf {
        rows: 200,
        marked: std::vec![1, 60, 61],
        appeared: Vec::new(),
    });
    assert_eq!(appeared(&runtime), [NOTE, MARK + 1], "in sight at once");
    // Down to row 60: 20 rows are in sight, so it scrolls.
    press(&mut runtime, Key::Down, 61);
    assert_eq!(appeared(&runtime), [NOTE, MARK + 1, MARK + 60, MARK + 61]);
    press(&mut runtime, Key::Down, 3);
    assert_eq!(appeared(&runtime).len(), 4, "still in sight: nothing again");
    press(&mut runtime, Key::Up, 64);
    // The note is outside the lazy stack: built on every frame, scrolled
    // out of sight or not, it appeared once, with the screen.
    assert_eq!(appeared(&runtime)[4..], [MARK + 1], "back at the top");
    press(&mut runtime, Key::Down, 61);
    assert_eq!(appeared(&runtime)[5..], [MARK + 60, MARK + 61], "and again");
}

/// `rows` frames of 40 px in a plain stack, and a note under them that
/// sends [`NOTE`] as it appears: a tail far down a scroll view.
struct Tail {
    rows: usize,
    appeared: Vec<usize>,
}

impl Screen for Tail {
    type Message = usize;

    fn body(&self) -> impl View<usize> {
        let mut stack = VStack::new(0);
        for row in 0..self.rows {
            let framed =
                Modifiers::<usize>::frame(Text::new("book"), NATURAL.width(200).height(40))
                    .on_tap(row);
            stack = stack.push(framed);
        }
        ScrollView::new(stack.push(Text::new("End").on_tap(NOTE + 1).on_appear(NOTE)))
    }

    fn update(&mut self, message: usize) {
        self.appeared.push(message);
    }
}

/// A view outside a lazy stack, far down a scroll view, waits to be
/// scrolled to before it sends, then sends once.
#[test]
fn a_view_far_down_a_scroll_view_appears_when_scrolled_to() {
    testing::install();
    testing::reset();
    let mut runtime = Runtime::new(Tail {
        rows: 40,
        appeared: Vec::new(),
    });
    runtime.on_enter();
    runtime.render();
    let mut reached = None;
    for step in 0..60 {
        testing::press(Key::Down);
        runtime.run_loop();
        testing::next_frame();
        testing::reset();
        runtime.render();
        runtime.run_loop();
        if reached.is_none() && runtime.screen().appeared.contains(&NOTE) {
            reached = Some(step);
        }
    }
    let reached = reached.expect("the note appeared once scrolled to");
    assert!(
        reached > 20,
        "not before the walk reached it: step {reached}"
    );
    let sent = runtime
        .screen()
        .appeared
        .iter()
        .filter(|&&message| message == NOTE);
    assert_eq!(sent.count(), 1, "once");
}
