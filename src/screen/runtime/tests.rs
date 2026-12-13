//! A key that only walks the controls, or leaves, is routed from what the
//! last paint declared, with no tree built; anything that may change the
//! tree first makes the next key build one.

use core::cell::Cell;
use std::thread_local;

use crate::host::Key;
use crate::layout::{Modifiers, VStack};
use crate::screen::driver::Driver;
use crate::screen::{Runtime, Screen};
use crate::testing;
use crate::view::View;
use crate::widgets::Text;

mod lost;
mod presses;

thread_local! {
    /// Trees built to route an input on this thread, not counting the
    /// paints, nor the builds `painted_count` checks itself against.
    static ROUTING_BUILDS: Cell<usize> = const { Cell::new(0) };
}

/// One more tree built to route an input.
pub(super) fn count_routing_build() {
    ROUTING_BUILDS.with(|builds| builds.set(builds.get() + 1));
}

/// How many trees were built to route inputs since the last call.
fn routing_builds() -> usize {
    ROUTING_BUILDS.with(|builds| builds.replace(0))
}

fn fresh() {
    testing::install();
    testing::reset();
    routing_builds();
}

/// A column of rows; a message, `tick` or any lifecycle hook adds one.
struct Rows {
    rows: Cell<usize>,
    /// Whether the next `tick` sends `Grow`.
    grow_on_tick: Cell<bool>,
}

#[derive(Clone, Copy)]
enum Msg {
    Chose,
    Grow,
}

impl Rows {
    fn new(rows: usize) -> Self {
        Rows {
            rows: Cell::new(rows),
            grow_on_tick: Cell::new(false),
        }
    }

    fn grow(&self) {
        self.rows.set(self.rows.get() + 1);
    }
}

impl Screen for Rows {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        VStack::new(0).extend((0..self.rows.get()).map(|_| Text::new("row").on_tap(Msg::Chose)))
    }

    fn update(&mut self, message: Msg) {
        if let Msg::Grow = message {
            self.grow();
        }
    }

    fn tick(&self) -> Option<Msg> {
        self.grow_on_tick.replace(false).then_some(Msg::Grow)
    }

    fn on_enter(&mut self) {
        self.grow();
    }

    fn on_cover(&mut self) {
        self.grow();
    }

    fn on_uncover(&mut self) {
        self.grow();
    }

    fn on_exit(&mut self) {
        self.grow();
    }

    fn handle_home_gesture(&mut self) -> bool {
        self.grow();
        true
    }
}

fn key(runtime: &mut Runtime<Rows>, button: Key) {
    testing::press(button);
    runtime.run_loop();
}

/// The first key after a paint walks the controls the paint declared, and
/// builds nothing; the paint's count is spent by it, so a second key with no
/// paint between builds the tree.
#[test]
fn a_walking_key_after_a_paint_builds_no_tree() {
    fresh();
    let mut runtime = Runtime::new(Rows::new(3));
    runtime.render();
    routing_builds();
    key(&mut runtime, Key::Down);
    assert_eq!(runtime.focused_index(), 1);
    assert_eq!(routing_builds(), 0, "the paint said how many rows");
    key(&mut runtime, Key::Down);
    assert_eq!(runtime.focused_index(), 2);
    assert_eq!(routing_builds(), 1, "no paint since the last key");
    key(&mut runtime, Key::Up);
    assert_eq!(runtime.focused_index(), 1);
    assert_eq!(routing_builds(), 1);
}

/// Back with nothing capturing input leaves, and builds nothing to find
/// that out.
///
/// Through the runtime and the fake's navigator, not an `App`: `App::new`
/// installs its own navigator for the whole process, and a navigation test
/// running beside this one would then lose its way back.
#[test]
fn back_after_a_paint_leaves_without_building_a_tree() {
    fresh();
    let mut runtime = Runtime::new(Rows::new(3));
    runtime.render();
    routing_builds();
    key(&mut runtime, Key::Back);
    assert_eq!(testing::dismissals(), 1, "Back left the only screen");
    assert_eq!(routing_builds(), 0);
}

/// Two rows painted with focus on the second, then a third added before the
/// key: Down reaches the third, where the painted two would wrap to the first.
fn after_growing(grow: impl FnOnce(&mut Runtime<Rows>)) -> usize {
    fresh();
    let mut runtime = Runtime::new(Rows::new(2));
    runtime.render();
    key(&mut runtime, Key::Down);
    runtime.render();
    assert_eq!(runtime.focused_index(), 1);
    grow(&mut runtime);
    key(&mut runtime, Key::Down);
    runtime.focused_index()
}

/// A message `tick` sends in the frame of the key changes the tree first.
#[test]
fn a_message_before_the_key_spends_the_paints_count() {
    let focus = after_growing(|runtime| runtime.screen().grow_on_tick.set(true));
    assert_eq!(focus, 2, "three rows after the message");
}

/// So does each lifecycle hook, and the home gesture.
#[test]
fn every_hook_spends_the_paints_count() {
    let hooks: [(&str, fn(&mut Runtime<Rows>)); 5] = [
        ("on_enter", |runtime| runtime.on_enter()),
        ("on_cover", |runtime| runtime.on_cover()),
        ("on_uncover", |runtime| runtime.on_uncover()),
        ("on_exit", |runtime| runtime.on_exit()),
        ("handle_home_gesture", |runtime| {
            runtime.handle_home_gesture();
        }),
    ];
    for (name, hook) in hooks {
        assert_eq!(after_growing(hook), 2, "{name}: three rows after it");
    }
}

/// The count is read where the paint left focus: a key handled with no
/// paint after it, here one the screen claimed, spends it.
#[test]
fn a_key_with_no_paint_after_it_spends_the_count() {
    fresh();
    let mut runtime = Runtime::new(Rows::new(3));
    runtime.render();
    key(&mut runtime, Key::Confirm);
    routing_builds();
    key(&mut runtime, Key::Down);
    assert_eq!(routing_builds(), 1, "Confirm spent the paint's count");
    assert_eq!(runtime.focused_index(), 1);
}

/// A tree built for any other input spends the count too: a swipe moves
/// focus by one, so the key after it, with no paint between, builds.
#[cfg(feature = "touch")]
#[test]
fn a_tree_built_for_a_swipe_spends_the_count() {
    fresh();
    let mut runtime = Runtime::new(Rows::new(3));
    runtime.render();
    testing::set_swipe(crate::host::SwipeDir::Up);
    runtime.run_loop();
    testing::set_swipe(crate::host::SwipeDir::None);
    routing_builds();
    key(&mut runtime, Key::Down);
    assert_eq!(routing_builds(), 1, "the swipe spent the paint's count");
}

/// A swipe is routed from one tree: the screen's paging views asked, then
/// focus moved, without building it again in between.
#[cfg(feature = "touch")]
#[test]
fn a_swipe_builds_the_tree_once() {
    fresh();
    let mut runtime = Runtime::new(Rows::new(3));
    runtime.render();
    routing_builds();
    testing::set_swipe(crate::host::SwipeDir::Up);
    runtime.run_loop();
    testing::set_swipe(crate::host::SwipeDir::None);
    assert_eq!(routing_builds(), 1);
    assert_eq!(runtime.focused_index(), 1, "and focus moved");
}

/// Rows enough that the table routing them is plainly visible on the heap.
const MANY: usize = 48;

/// Records what this thread holds on the heap when `update` runs.
struct Holding {
    held: Cell<isize>,
}

impl Screen for Holding {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        VStack::new(0).extend((0..MANY).map(|_| Text::new("row").on_tap(Msg::Chose)))
    }

    fn update(&mut self, _: Msg) {
        self.held.set(testing::allocations::live_bytes());
    }
}

/// Confirm's routing table is freed before the screen's update runs: an
/// update may build the next screen, and the heap need not hold both. Read
/// against the heap once the key is handled, when the table is gone either
/// way.
#[test]
fn confirm_frees_its_routing_table_before_the_update() {
    fresh();
    let mut runtime = Runtime::new(Holding { held: Cell::new(0) });
    runtime.render();
    testing::press(Key::Confirm);
    runtime.run_loop();
    let held = runtime.screen().held.get() - testing::allocations::live_bytes();
    let table = MANY * core::mem::size_of::<crate::view::Interaction<Msg>>();
    assert!(
        held < isize::try_from(table).unwrap(),
        "{held} bytes more held in update than after it; a table of {MANY} rows is {table}"
    );
}

#[test]
fn a_message_from_the_screen_asks_for_a_repaint_once_it_is_applied() {
    fresh();
    let mut runtime = Runtime::new(Rows::new(3));
    runtime.render();
    crate::host::chrome::clear_needs_paint();
    let rows = runtime.screen().rows.get();
    runtime.screen().grow_on_tick.set(true);
    runtime.run_loop();
    assert_eq!(
        runtime.screen().rows.get(),
        rows + 1,
        "the tick's message was applied"
    );
    assert!(
        crate::host::chrome::needs_paint(),
        "and its repaint is pending"
    );
}

/// Tags above a button: the screen opens on the button, not on a tag, and
/// focus then walks up to the tags and back down in reading order.
struct Tagged;

impl Screen for Tagged {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        VStack::new(0)
            .push(crate::TagList::new(["One", "Two"]).on_tag_tap(|_| Some(Msg::Chose)))
            .push(crate::Button::new("Go", Msg::Grow))
    }

    fn update(&mut self, _message: Msg) {}
}

#[test]
fn a_screen_opens_on_its_first_control_that_is_not_a_tag() {
    fresh();
    let mut runtime = Runtime::new(Tagged);
    runtime.render();
    assert_eq!(runtime.focused_index(), 2, "the button, after the two tags");
    testing::press(Key::Up);
    runtime.run_loop();
    assert_eq!(runtime.focused_index(), 1, "up to the second tag");
    runtime.render();
    assert_eq!(runtime.focused_index(), 1, "and it stays there");
}
