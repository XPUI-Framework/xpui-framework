//! One frame of input, in the order a screen is offered it: touch, then a
//! swipe, then the buttons and the back gesture — and the screen gets first
//! refusal of each.

use super::anchor::Place;
use super::{Core, Editing};
use crate::host::{Input, Key, SwipeDir, dismiss, millis, request_update, stray};
use crate::screen::routing::{focused, focused_message, focused_region, focused_step};
use crate::view::{InputMask, NO_FOCUS, Trigger};

/// How long a press is held before it starts repeating.
const REPEAT_DELAY_MS: u32 = 500;
/// The gap between one repeat and the next.
const REPEAT_INTERVAL_MS: u32 = 500;

/// Every button, each offered to the screen before the runtime gives it a
/// meaning. The last seven have none of the runtime's; a screen that wants one
/// claims it, and one that does not loses nothing.
const KEYS: [Key; 15] = [
    Key::Left,
    Key::Right,
    Key::Up,
    Key::Down,
    Key::Confirm,
    Key::Back,
    Key::PageBack,
    Key::PageForward,
    Key::Power,
    Key::NavNext,
    Key::NavPrevious,
    Key::ScreenLeft,
    Key::ScreenRight,
    Key::ScreenUp,
    Key::ScreenDown,
];

/// Auto-repeat timing for the button being held; or, on a covered screen,
/// where its focus was ([`Held`]).
pub(super) struct Repeat {
    /// When input was last looked at, so a frame can tell how long the loop
    /// went without seeing the button it believes is held.
    seen_at: u32,
    pub(super) held: Held,
}

impl Repeat {
    /// Nothing held, and input never looked at.
    pub(super) const NONE: Repeat = Repeat {
        seen_at: 0,
        held: Held::None,
    };
}

/// The button being held; or, while a screen pushed over this one covers it,
/// where its focus was.
///
/// **One or the other, in the same words**: only the screen on top reads
/// input, so a covered one times no button, and it is told it shows again
/// before its next frame. Its place kept here costs a screen pushed no heap.
pub(super) enum Held {
    /// No button down, or none this screen saw go down.
    None,
    /// `button` is down: when it went down, and when it last fired.
    Down {
        button: Key,
        pressed_at: u32,
        fired_at: u32,
    },
    /// A screen covers this one: see [`Core::cover`].
    Covered(Place),
}

impl<M: Clone> Core<'_, M> {
    /// Which button, if any, should act this frame — including auto-repeat for
    /// one held down.
    fn active_key(&mut self) -> Option<Key> {
        let now = millis();
        // Every frame that reaches here has looked at input, whatever it
        // decides — so the gap below measures blindness, not inactivity.
        let seen_at = core::mem::replace(&mut self.repeat.seen_at, now);

        // The back gesture is Back, arriving by another road: offered to the
        // screen, cancelling an edit, dismissing a dialog, leaving. An edge
        // with nothing held behind it, so it never repeats.
        if Input::was_back_gesture() {
            self.repeat.held = Held::None;
            return Some(Key::Back);
        }

        for key in KEYS {
            if Input::was_pressed(key) {
                self.repeat.held = Held::Down {
                    button: key,
                    pressed_at: now,
                    fired_at: now,
                };
                return Some(key);
            }
        }

        // Repeat only while the same button is still down.
        let Held::Down {
            button,
            pressed_at,
            fired_at,
        } = &mut self.repeat.held
        else {
            return None;
        };
        let held = *button;
        if !Input::is_pressed(held) {
            self.repeat.held = Held::None;
            return None;
        }
        // A gap longer than a repeat period re-arms the hold rather than
        // firing it. A panel that blocks for most of a second while it
        // refreshes leaves the loop blind, and a button released during the
        // refresh still reads as down on the frame after — input is sampled
        // at the top of a frame. Crediting that gap to the hold turns one tap
        // into a run; what is lost is a repeat earned by holding through a
        // refresh, what is kept is that a tap moves by one.
        if now.wrapping_sub(seen_at) >= REPEAT_INTERVAL_MS {
            *pressed_at = now;
            *fired_at = now;
            return None;
        }
        if now.wrapping_sub(*pressed_at) < REPEAT_DELAY_MS {
            return None;
        }
        if now.wrapping_sub(*fired_at) < REPEAT_INTERVAL_MS {
            return None;
        }
        *fired_at = now;
        Some(held)
    }

    /// One frame of input, in priority order. See the module docs.
    pub(in crate::screen) fn run_loop(&mut self) {
        // Before anything else, and on every frame including the quiet ones:
        // a screen holding a deadline has to hear that one passed.
        if let Some(message) = self.screen.tick() {
            self.dispatch(message);
        }

        // -- touch ----------------------------------------------------------
        //
        // **Declined while a value is open.** Touch and swipe run ahead of the
        // keys and know nothing about the edit, so a finger could set the value
        // the keys are driving, or walk the focus out from under it and leave
        // the keys acting on a control the highlight has left. A mode only some
        // inputs respect is not a mode.
        if self.editing.is_none() && self.painted && Input::has_touch() {
            if self.touch() {
                stray::settle();
                return;
            }
        } else {
            // A hold this frame cannot see is over, whatever ended it.
            self.hold = None;
        }

        // -- swipe ----------------------------------------------------------
        // A vertical swipe anywhere turns a scroll view's page, or else moves
        // focus: see `swiped_by`. Declined during an edit, as touch is. Which
        // way is the host's preference: see
        // `InputSource::swipe_moves_selection`.
        if self.editing.is_none() && self.painted {
            let direction = Input::swipe();
            if direction != SwipeDir::None {
                stray::settle();
                if let Some(message) = self.screen.on_swipe(direction) {
                    self.dispatch(message);
                    return;
                }
                // Then a view that pages, such as a `PagedView`, else a
                // scroll view's page: `swiped_by` asks both of one table.
                // Left/Right are left alone: the back and home gestures own
                // that axis, and claiming it here would break navigation.
                let forward = if Input::swipe_moves_selection() {
                    -1
                } else {
                    1
                };
                let swipe = match direction {
                    SwipeDir::Up => Some((forward, InputMask::SWIPE_UP)),
                    SwipeDir::Down => Some((-forward, InputMask::SWIPE_DOWN)),
                    _ => None,
                };
                if let Some((delta, claim)) = swipe {
                    // The table goes with `swiped_by`, before any update.
                    if let Some(message) = self.swiped_by(delta, claim) {
                        self.dispatch(message);
                    }
                    return;
                }
            }
        }

        // -- buttons --------------------------------------------------------
        let Some(key) = self.active_key() else { return };
        stray::settle();
        // Spent by this key, whatever it does: see `painted_count`.
        let kept = self.painted_focusables.take();

        // The screen gets first refusal, so a screen wanting Up/Down for
        // something other than focus simply claims them.
        if let Some(message) = self.screen.on_key(key) {
            self.dispatch(message);
            return;
        }

        // While a value is open, the same four keys mean something else. Kept
        // ahead of the ordinary match rather than threaded through it, so the
        // two readings never half-apply.
        if let Some(Editing { focus, .. }) = self.editing {
            self.edit(focus, key);
            return;
        }

        // A device said to have no keys started with no focus. A key that
        // arrives after all brings the focus in, on the first control, and
        // does nothing else: what Confirm would press was not on show.
        if self.focus == NO_FOCUS && key != Key::Back {
            self.focus = 0;
            request_update();
            return;
        }

        match key {
            Key::Confirm => {
                if let Some(message) = self.confirmed() {
                    self.dispatch(message);
                }
            }
            // The page pair. On a reader these turn pages; everywhere else they
            // are the second way to walk a list, which is what the devices with
            // only two side keys rely on.
            Key::Up | Key::Down | Key::PageBack | Key::PageForward => {
                let delta = if matches!(key, Key::Up | Key::PageBack) {
                    -1
                } else {
                    1
                };
                // Two or more controls: focus moves, wrapping, and the tree
                // the paint built says how many there are. Fewer, and the
                // content scrolls instead, which needs the tree.
                if let Some(count) = self.painted_count(kept)
                    && count > 1
                {
                    // A kept count means no stop is idle.
                    self.move_focus(delta, count, 0);
                    request_update();
                    return;
                }
                let interactions = self.collect_settled();
                let count = interactions.focusable_count();
                let idle = interactions.idle_stops();
                if self.move_focus(delta, count, idle) || self.scroll_by(delta, &interactions) {
                    request_update();
                }
            }
            Key::Left | Key::Right => {
                // Nudge whatever holds focus, so one pair of keys drives every
                // adjustable control instead of the screen wiring them to one.
                // When nothing under the focus adjusts, they walk the list: a
                // screen with no slider on it would otherwise have two dead
                // keys.
                let interactions = self.collect_settled();
                let delta = if key == Key::Left { -1 } else { 1 };

                if let Some(message) = focused_step(&interactions, self.focus, delta) {
                    self.dispatch(message);
                } else {
                    let count = interactions.focusable_count();
                    let step = delta as isize;
                    let idle = interactions.idle_stops();
                    if self.move_focus(step, count, idle) || self.scroll_by(step, &interactions) {
                        request_update();
                    }
                }
            }
            // A count kept means nothing captured input: Back leaves.
            Key::Back if self.painted_count(kept).is_some() => dismiss(),
            Key::Back => self.back(),
            _ => {}
        }
    }

    /// What Confirm sends, if anything; or it opens the focused value.
    ///
    /// Out of line, so the table it routes from is gone, from the heap and
    /// the stack, before the screen's update runs: an update may build the
    /// next screen.
    #[inline(never)]
    fn confirmed(&mut self) -> Option<M> {
        let interactions = self.collect_settled();
        // A Confirm the device says was held is the keys' long press, what
        // the control in focus would send for a finger held on it; one it says
        // came twice is a double press. Where nothing round the control takes
        // either, it is an ordinary Confirm.
        let kind = if Input::long_pressed(Key::Confirm) {
            Some(InputMask::LONG_PRESS)
        } else {
            Input::double_pressed(Key::Confirm).then_some(InputMask::DOUBLE_PRESS)
        };
        if let Some(kind) = kind
            && let Some(message) = focused_region(&interactions, self.focus, kind)
        {
            return Some(message);
        }
        // Confirm opens an adjustable control rather than firing it — and
        // only where there is no pair to nudge it with, because that pair is
        // otherwise the way in. `focused_message` declines the same controls,
        // which is what leaves this branch free.
        if let Some(item) = focused(&interactions, self.focus)
            && let Trigger::Adjust(adjust) = &item.trigger
            && let Some(start) = (adjust.rules.opens)(item)
        {
            self.editing = Some(Editing {
                focus: self.focus,
                value: start,
            });
            request_update();
            return None;
        }
        focused_message(&interactions, self.focus)
    }

    /// Back that nothing claimed and no edit took.
    ///
    /// **Never finishes the screen from under a dialog.** The dialog is what
    /// the reader is looking at, so Back is about the dialog: it sends the
    /// dialog's dismiss message, or, when it has none, does nothing at all.
    pub(super) fn back(&mut self) {
        let interactions = self.collect_settled();
        if interactions.captured_focus().is_none() {
            dismiss();
            return;
        }
        if let Some(message) = interactions.dismissal().cloned() {
            self.dispatch(message);
        }
    }
}
