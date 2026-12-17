//! Everything the fake remembers between calls, and the only place a test
//! writes to it.

use alloc::vec::Vec;
use core::cell::RefCell;

use super::ops::DrawOp;
use crate::host::ThemeMetric;
use crate::{Key, SwipeDir};

/// How many metrics there are: one past the highest tag.
const METRICS: usize = ThemeMetric::SelectionOffset as usize + 1;

thread_local! {
    static OPS: RefCell<Vec<DrawOp>> = const { RefCell::new(Vec::new()) };
    pub(super) static NOW: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
    pub(super) static SWIPE: core::cell::Cell<SwipeDir> = const { core::cell::Cell::new(SwipeDir::None) };
    pub(super) static PRESSED: core::cell::Cell<Option<Key>> = const { core::cell::Cell::new(None) };
    pub(super) static HELD: core::cell::Cell<Option<Key>> = const { core::cell::Cell::new(None) };
    /// How this frame's press came, as a firmware that times keys says:
    /// `Some(true)` held, `Some(false)` the second of two, `None` plain.
    pub(super) static LONG: core::cell::Cell<Option<bool>> = const { core::cell::Cell::new(None) };
    pub(super) static SWIPE_MOVES_SELECTION: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    pub(super) static HOME_GESTURE: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    pub(super) static HAS_LEFT_RIGHT_KEYS: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    pub(super) static HAS_KEYS: core::cell::Cell<bool> = const { core::cell::Cell::new(true) };
    pub(super) static HAS_TOUCHSCREEN: core::cell::Cell<bool> = const { core::cell::Cell::new(true) };
    pub(super) static FINISHES: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
    pub(super) static UPDATES: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
    pub(super) static PRESENTS: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
    pub(super) static REFRESHES: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
    pub(super) static CAN_GO_BACK: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    /// Whether the frame now being reported has looked at its edges yet.
    static READ: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    pub(super) static UNAVAILABLE_TEXT: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
    /// What a test set each metric to, by its tag.
    pub(super) static METRIC: core::cell::Cell<[Option<i32>; METRICS]> = const { core::cell::Cell::new([None; METRICS]) };
    /// The panel, when a test gives one other than 480×800.
    pub(super) static PANEL: core::cell::Cell<Option<crate::geometry::Size>> = const { core::cell::Cell::new(None) };
    /// Each rect the host was told the way back is at, in order.
    pub(super) static BACK_BUTTONS: RefCell<Vec<crate::geometry::Rect>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn push(op: DrawOp) {
    OPS.with(|ops| ops.borrow_mut().push(op));
}

/// Forgets every recorded draw, pending input, input flag and counter, every
/// metric [`set_metric`] set, and a [`SelectionStyle`](crate::SelectionStyle)
/// a test left in force mid-frame.
///
/// Call at the start of each test. It also ends the frame, as [`next_frame`]
/// does. The clock [`set_millis`] moved stays where it is.
pub fn reset() {
    OPS.with(|ops| ops.borrow_mut().clear());
    next_frame();
    HELD.with(|held| held.set(None));
    SWIPE_MOVES_SELECTION.with(|flag| flag.set(false));
    HOME_GESTURE.with(|flag| flag.set(false));
    HAS_LEFT_RIGHT_KEYS.with(|flag| flag.set(false));
    HAS_KEYS.with(|flag| flag.set(true));
    HAS_TOUCHSCREEN.with(|flag| flag.set(true));
    FINISHES.with(|count| count.set(0));
    UPDATES.with(|count| count.set(0));
    PRESENTS.with(|count| count.set(0));
    REFRESHES.with(|count| count.set(0));
    CAN_GO_BACK.with(|flag| flag.set(false));
    UNAVAILABLE_TEXT.with(|count| count.set(0));
    METRIC.with(|metric| metric.set([None; METRICS]));
    PANEL.with(|panel| panel.set(None));
    BACK_BUTTONS.with(|rects| rects.borrow_mut().clear());
    crate::layout::clear_selection_style();
    crate::host::stray::clear();
    crate::host::network::clear();
    crate::host::back_button::clear();
    crate::widgets::popup::painting();
    #[cfg(feature = "inspect")]
    super::reports::clear();
}

/// Ends the frame the fake is reporting input for.
///
/// A press or swipe is an edge: it reads the same however often one frame asks,
/// and is gone on the next. Call this between two frames that should not both
/// see it. A button put down with [`hold`] stays down.
///
/// Rarely needed by name. The first [`press`], [`hold`], [`release`],
/// [`set_swipe`] or [`set_millis`] after a frame has read input starts the next
/// frame on its own, so each write describes the frame that reads it.
pub fn next_frame() {
    SWIPE.with(|swipe| swipe.set(SwipeDir::None));
    PRESSED.with(|pressed| pressed.set(None));
    LONG.with(|long| long.set(None));
    READ.with(|read| read.set(false));
}

/// Notes that a frame has read its edges, so the next write belongs to another.
pub(super) fn mark_read() {
    READ.with(|read| read.set(true));
}

/// Starts a new frame if the current one has already been read.
fn after_read() {
    if READ.with(core::cell::Cell::get) {
        next_frame();
    }
}

/// How many times text in font id `0` was handed to the fake since the last
/// [`reset`]. The fake records none of them, so this is the only trace.
#[cfg(test)]
pub(crate) fn unavailable_text_draws() -> u32 {
    UNAVAILABLE_TEXT.with(core::cell::Cell::get)
}

/// Everything drawn since the last [`reset`], in order.
pub fn ops_log() -> Vec<DrawOp> {
    OPS.with(|ops| ops.borrow().clone())
}

/// Reports one swipe to the next frame the runtime reads input, so navigation
/// can be tested without a finger.
///
/// It reads the same for the whole frame, however often that frame asks, and is
/// cleared when the frame ends: see [`next_frame`].
pub fn set_swipe(direction: SwipeDir) {
    after_read();
    SWIPE.with(|swipe| swipe.set(direction));
}

/// Reports one button press to the next frame the runtime reads input.
///
/// It reads the same for the whole frame, however often that frame asks, and is
/// cleared when the frame ends: see [`next_frame`].
pub fn press(button: Key) {
    after_read();
    PRESSED.with(|pressed| pressed.set(Some(button)));
}

/// A press the device says was held past its long press, as a firmware
/// that times its keys reports one: the edge, with
/// [`long_pressed`](crate::host::InputSource::long_pressed) true for it.
#[cfg(test)]
pub(crate) fn press_long(button: Key) {
    press(button);
    LONG.with(|long| long.set(Some(true)));
}

/// A press the device says was the second of two in quick succession: the
/// edge, with [`double_pressed`](crate::host::InputSource::double_pressed)
/// true for it.
#[cfg(test)]
pub(crate) fn press_double(button: Key) {
    press(button);
    LONG.with(|long| long.set(Some(false)));
}

/// Reports the edge *and* leaves the button down, as a finger does.
///
/// [`press`] alone is a key tapped so briefly that no frame ever saw it held,
/// which is not what hardware sends. Ended with [`release`].
pub fn hold(button: Key) {
    press(button);
    HELD.with(|held| held.set(Some(button)));
}

/// Lifts whatever [`hold`] put down.
pub fn release() {
    after_read();
    HELD.with(|held| held.set(None));
}

/// Says whether the input reports a home gesture, frame after frame, until
/// set back.
///
/// `false` until set, and reset to `false` by [`reset`].
/// See [`InputSource::was_home_gesture`](crate::host::InputSource::was_home_gesture).
pub fn set_home_gesture(made: bool) {
    HOME_GESTURE.with(|flag| flag.set(made));
}

/// Chooses which way a swipe moves focus, so both readings can be tested.
///
/// `false` until set, and reset to `false` by [`reset`].
/// See [`InputSource::swipe_moves_selection`](crate::host::InputSource::swipe_moves_selection).
pub fn set_swipe_moves_selection(enabled: bool) {
    SWIPE_MOVES_SELECTION.with(|flag| flag.set(enabled));
}

/// Says whether the device the fake stands for has a Left/Right pair, so a
/// control that branches on it can be tested both ways.
///
/// `false` until set, and reset to `false` by [`reset`].
/// See [`InputSource::has_left_right_keys`](crate::host::InputSource::has_left_right_keys).
pub fn set_has_left_right_keys(present: bool) {
    HAS_LEFT_RIGHT_KEYS.with(|flag| flag.set(present));
}

/// Says whether the device the fake stands for has keys at all, so a screen
/// can be tested on a touch-only device.
///
/// `true` until set, and reset to `true` by [`reset`].
/// See [`InputSource::has_keys`](crate::host::InputSource::has_keys).
pub fn set_has_keys(present: bool) {
    HAS_KEYS.with(|flag| flag.set(present));
}

/// Says whether the device the fake stands for has a touchscreen, so a
/// screen can be tested on a buttons-only device.
///
/// `true` until set, and reset to `true` by [`reset`].
/// See [`InputSource::has_touchscreen`](crate::host::InputSource::has_touchscreen).
pub fn set_has_touchscreen(present: bool) {
    HAS_TOUCHSCREEN.with(|flag| flag.set(present));
}

/// Moves the fake clock, so repeat timing is deterministic.
pub fn set_millis(value: u32) {
    after_read();
    NOW.with(|now| now.set(value));
}

/// Notes that the host was told the way back is at `rect`.
pub(super) fn tell_back_button(rect: crate::geometry::Rect) {
    BACK_BUTTONS.with(|rects| rects.borrow_mut().push(rect));
}

/// Each rect the host was told the way back is at since the last
/// [`reset`], in order: an empty one for none.
#[cfg(test)]
pub(crate) fn back_buttons() -> Vec<crate::geometry::Rect> {
    BACK_BUTTONS.with(|rects| rects.borrow().clone())
}

/// How many times a screen asked to be finished since the last [`reset`].
pub fn dismissals() -> u32 {
    FINISHES.with(|count| count.get())
}

/// How many repaints were requested since the last [`reset`].
pub fn updates() -> u32 {
    UPDATES.with(|count| count.get())
}

/// How many screens were offered to the navigator since the last [`reset`].
pub fn presents() -> u32 {
    PRESENTS.with(|count| count.get())
}

/// How many times what was drawn was handed to the panel mid-frame, as a
/// [`Popup`](crate::Popup) shown does, since the last [`reset`].
pub fn refreshes() -> u32 {
    REFRESHES.with(|count| count.get())
}

/// Makes the fake theme answer `value` for `metric` until the next [`reset`].
///
/// For a layout that must hold whatever the theme says. Each metric keeps
/// its own: setting one leaves the others as they were set.
pub fn set_metric(metric: ThemeMetric, value: i32) {
    METRIC.with(|slot| {
        let mut set = slot.get();
        set[metric as usize] = Some(value);
        slot.set(set);
    });
}

/// Makes the fake navigator report a screen to go back to, or none, until
/// the next [`reset`].
pub fn set_can_go_back(value: bool) {
    CAN_GO_BACK.with(|flag| flag.set(value));
}

/// Gives the fake a `width` × `height` panel until the next [`reset`]: its
/// content area keeps its sides and its top, and ends the button hints'
/// height above the panel's bottom.
#[cfg(test)]
pub(crate) fn set_panel(width: i32, height: i32) {
    PANEL.with(|panel| panel.set(Some(crate::geometry::Size::new(width, height))));
}
