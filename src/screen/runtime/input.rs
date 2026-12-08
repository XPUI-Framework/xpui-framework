//! One frame of input, in the order a screen is offered it: touch, then a
//! swipe, then the buttons and the back gesture — and the screen gets first
//! refusal of each.

use super::{Core, Editing, Repeat};
use crate::host::{Button, Input, SwipeDir, finish_screen, millis, request_update, stray};
use crate::screen::routing::{focused, focused_message, focused_step, swiped};
use crate::view::{InputMask, NO_FOCUS, Trigger};

/// How long a press is held before it starts repeating.
const REPEAT_DELAY_MS: u32 = 500;
/// The gap between one repeat and the next.
const REPEAT_INTERVAL_MS: u32 = 500;

/// Every button, each offered to the screen before the runtime gives it a
/// meaning. The last seven have none of the runtime's; a screen that wants one
/// claims it, and one that does not loses nothing.
const KEYS: [Button; 15] = [
    Button::Left,
    Button::Right,
    Button::Up,
    Button::Down,
    Button::Confirm,
    Button::Back,
    Button::PageBack,
    Button::PageForward,
    Button::Power,
    Button::NavNext,
    Button::NavPrevious,
    Button::ScreenLeft,
    Button::ScreenRight,
    Button::ScreenUp,
    Button::ScreenDown,
];

impl<M: Clone> Core<'_, M> {
    /// Which button, if any, should act this frame — including auto-repeat for
    /// one held down.
    fn active_key(&mut self) -> Option<Button> {
        let now = millis();
        // Every frame that reaches here has looked at input, whatever it
        // decides — so the gap below measures blindness, not inactivity.
        let seen_at = core::mem::replace(&mut self.repeat.seen_at, now);

        // The back gesture is Back, arriving by another road: offered to the
        // screen, cancelling an edit, dismissing a dialog, leaving. An edge
        // with nothing held behind it, so it never repeats.
        if Input::was_back_gesture() {
            self.repeat.button = None;
            return Some(Button::Back);
        }

        for key in KEYS {
            if Input::was_pressed(key) {
                self.repeat = Repeat {
                    button: Some(key),
                    pressed_at: now,
                    fired_at: now,
                    seen_at: now,
                };
                return Some(key);
            }
        }

        // Repeat only while the same button is still down.
        let held = self.repeat.button?;
        if !Input::is_pressed(held) {
            self.repeat.button = None;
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
            self.repeat.pressed_at = now;
            self.repeat.fired_at = now;
            return None;
        }
        if now.wrapping_sub(self.repeat.pressed_at) < REPEAT_DELAY_MS {
            return None;
        }
        if now.wrapping_sub(self.repeat.fired_at) < REPEAT_INTERVAL_MS {
            return None;
        }
        self.repeat.fired_at = now;
        Some(held)
    }

    /// One frame of input, in priority order. See the module docs.
    pub(in crate::screen) fn loop_(&mut self) {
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
        // A vertical swipe anywhere moves focus. Declined during an edit, as
        // touch is. Which way is the host's preference: see
        // `InputSource::swipe_moves_selection`.
        if self.editing.is_none() && self.painted {
            let direction = Input::swipe();
            if direction != SwipeDir::None {
                stray::settle();
                if let Some(message) = self.screen.on_swipe(direction) {
                    self.dispatch(message);
                    return;
                }
                // Then a view that pages, such as a `PagedView`.
                let claim = match direction {
                    SwipeDir::Up => Some(InputMask::SWIPE_UP),
                    SwipeDir::Down => Some(InputMask::SWIPE_DOWN),
                    _ => None,
                };
                if let Some(held) = claim.and_then(|kind| swiped(&self.collect_settled(), kind)) {
                    if let Some(message) = held {
                        self.dispatch(message);
                    }
                    return;
                }

                // Left/Right are left alone: the back and home gestures own
                // that axis, and claiming it here would break navigation.
                let forward = if Input::swipe_moves_selection() {
                    -1
                } else {
                    1
                };
                let delta = match direction {
                    SwipeDir::Up => forward,
                    SwipeDir::Down => -forward,
                    _ => 0,
                };
                if delta != 0 {
                    let count = self.collect_settled().focusable_count();
                    // A device without keys shows no focus. A swipe that moves
                    // the selection brings it in, on the first control going
                    // forward and the last going back; one that moves the
                    // content leaves it out.
                    if self.focus == NO_FOCUS {
                        if Input::swipe_moves_selection() && count > 0 {
                            self.focus = if delta > 0 { 0 } else { count - 1 };
                            request_update();
                        }
                        return;
                    }
                    if self.move_focus(delta, count) {
                        request_update();
                    }
                    return;
                }
            }
        }

        // -- buttons --------------------------------------------------------
        let Some(key) = self.active_key() else { return };
        stray::settle();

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
        if self.focus == NO_FOCUS && key != Button::Back {
            self.focus = 0;
            request_update();
            return;
        }

        match key {
            Button::Confirm => {
                let interactions = self.collect_settled();

                // Confirm opens an adjustable control rather than firing it —
                // and only where there is no pair to nudge it with, because
                // that pair is otherwise the way in. `focused_message` declines
                // the same controls, which is what leaves this branch free.
                if let Some(item) = focused(&interactions, self.focus)
                    && let Trigger::Adjust(adjust) = &item.trigger
                    && let Some(start) = (adjust.rules.opens)(item)
                {
                    self.editing = Some(Editing {
                        focus: self.focus,
                        value: start,
                    });
                    request_update();
                    return;
                }

                if let Some(message) = focused_message(&interactions, self.focus) {
                    self.dispatch(message);
                }
            }
            // The page pair. On a reader these turn pages; everywhere else they
            // are the second way to walk a list, which is what the devices with
            // only two side keys rely on.
            Button::Up | Button::Down | Button::PageBack | Button::PageForward => {
                let interactions = self.collect_settled();
                let count = interactions.focusable_count();
                let delta = if matches!(key, Button::Up | Button::PageBack) {
                    -1
                } else {
                    1
                };
                if self.move_focus(delta, count) || self.scroll_by(delta, &interactions) {
                    request_update();
                }
            }
            Button::Left | Button::Right => {
                // Nudge whatever holds focus, so one pair of keys drives every
                // adjustable control instead of the screen wiring them to one.
                // When nothing under the focus adjusts, they walk the list: a
                // screen with no slider on it would otherwise have two dead
                // keys.
                let interactions = self.collect_settled();
                let delta = if key == Button::Left { -1 } else { 1 };

                if let Some(message) = focused_step(&interactions, self.focus, delta) {
                    self.dispatch(message);
                } else {
                    let count = interactions.focusable_count();
                    let step = delta as isize;
                    if self.move_focus(step, count) || self.scroll_by(step, &interactions) {
                        request_update();
                    }
                }
            }
            Button::Back => self.back(),
            _ => {}
        }
    }

    /// Back that nothing claimed and no edit took.
    ///
    /// **Never finishes the screen from under a dialog.** The dialog is what
    /// the reader is looking at, so Back is about the dialog: it sends the
    /// dialog's dismiss message, or, when it has none, does nothing at all.
    pub(super) fn back(&mut self) {
        let interactions = self.collect_settled();
        if interactions.captured_focus().is_none() {
            finish_screen();
            return;
        }
        if let Some(message) = interactions.dismissal().cloned() {
            self.dispatch(message);
        }
    }
}
