//! An open edit: the keys moving a value the framework holds, under the rules
//! a value control carries.
//!
//! Reached only through [`Rules`], which only a value control's trigger builds
//! ([`Trigger::value`](crate::Trigger::value), [`Trigger::step`](crate::Trigger::step)),
//! so an app without one links none of it: whether Confirm opens an edit, and
//! what a key does to one. The rules are handed the control and the edit, and
//! move or close it; the runtime walks the tree and sends what they answer.
//! They are never handed the runtime itself: a runtime passed through a
//! function pointer can no longer be told which screen it drives, and every
//! app paid for that.

use super::{Core, Editing};
use crate::geometry::Rect;
use crate::host::{Button, Input, request_update};
use crate::screen::routing::{adjustable, focused};
use crate::view::{Adjust, Interaction, Trigger};

/// How a value control resolves a touch, whether Confirm opens an edit on it,
/// and what a key does to an open edit: function pointers a value control's
/// trigger carries, so they are linked only where one is built.
pub(crate) struct Rules<M> {
    /// The message for a touch at `x` on `track`.
    pub(crate) touched: fn(&Adjust<M>, Rect, i32) -> M,
    /// The message for Left or Right, `delta` one way or the other.
    pub(crate) stepped: fn(&Adjust<M>, i32) -> M,
    /// The value an edit opens with when Confirm reaches the focused `item`,
    /// or `None` where Confirm opens nothing.
    pub(crate) opens: fn(&Interaction<M>) -> Option<i32>,
    /// One key, not Back, for the edit open in `editing` on the control
    /// that declared `trigger`: moves its value or closes it, and answers what
    /// the screen is sent.
    pub(crate) keys: fn(&Trigger<M>, &mut Option<Editing>, Button) -> Option<M>,
}

impl<M> Rules<M> {
    /// The rules every value control follows.
    pub(crate) fn new() -> Self {
        Rules {
            touched: Adjust::touched,
            stepped: Adjust::step,
            opens,
            keys,
        }
    }
}

impl<M> Clone for Rules<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for Rules<M> {}

/// What a key does to an open edit.
pub(crate) enum Edit<M> {
    /// Nothing.
    Keep,
    /// Moves the edit's copy to this value.
    Move(i32),
    /// Closes the edit, sending this.
    Commit(Option<M>),
}

/// Where Confirm opens an edit, and on what: only where there is no Left/Right
/// pair to nudge the control with, since that pair is otherwise the way in,
/// and only on a control that can be set to what the edit ends on.
fn opens<M>(item: &Interaction<M>) -> Option<i32> {
    let open = !Input::has_left_right_keys() && adjustable(item) && item.trigger.is_editable();
    open.then(|| item.trigger.current_value()).flatten()
}

/// [`Rules::keys`]: what `key` does, applied to the edit.
fn keys<M>(trigger: &Trigger<M>, editing: &mut Option<Editing>, key: Button) -> Option<M> {
    let open = editing.as_mut()?;
    match edit_key(trigger, open.value, key) {
        Edit::Keep => None,
        Edit::Move(value) => {
            open.value = value;
            request_update();
            None
        }
        Edit::Commit(message) => {
            *editing = None;
            request_update();
            message
        }
    }
}

/// One key while a value is open.
///
/// Up **raises** and Down lowers, which is the opposite of what they mean in a
/// list — there Up walks towards the top, here it walks the number upwards.
/// Reading the two side by side looks like a sign error and is not.
fn edit_key<M>(trigger: &Trigger<M>, value: i32, key: Button) -> Edit<M> {
    let delta = match key {
        Button::Up | Button::PageBack => 1,
        Button::Down | Button::PageForward => -1,
        // A board with this pair never opens an edit, so these arrive only
        // from a host that sends them while answering that it has no pair.
        // Moved like everything else, so the value tracks the keys.
        Button::Left => -1,
        Button::Right => 1,
        // **Commit: the screen's one and only sight of this edit.** Every key
        // up to here moved the framework's copy and told the screen nothing,
        // so a screen that writes to flash on every change writes once, and
        // what it writes is the number the panel was showing.
        Button::Confirm => return Edit::Commit(trigger.set_to(value)),
        _ => return Edit::Keep,
    };
    match trigger.stepped(value, delta) {
        // Already against the end of the track: repainting an identical frame
        // is a second of a slow panel's life for nothing.
        Some(moved) if moved != value => Edit::Move(moved),
        _ => Edit::Keep,
    }
}

/// Whether an open edit takes no notice of `key`: Power, and the reader's and
/// the screen's own keys, which are numbered after PageForward (cheaper than
/// naming the seven it takes; the test below holds the numbering to it).
fn ignored(key: Button) -> bool {
    key == Button::Power || key as u8 > Button::PageForward as u8
}

impl<M> Core<'_, M> {
    /// One frame of input while a value is open, at focus stop `focus`.
    pub(super) fn edit(&mut self, focus: usize, key: Button) {
        // **Cancel dispatches nothing at all.** The screen's value never
        // moved, so dropping the copy is already the value it opened on —
        // exact for a screen that clamps and one that scales alike, which no
        // sum of undo steps could be.
        //
        // And **do not leave the screen**: Back is the first key on the boards
        // this mode exists for, so a stray press costs the edit and nothing
        // more.
        if key == Button::Back {
            self.editing = None;
            request_update();
            return;
        }
        // A key an edit takes no notice of costs no walk of the screen.
        if ignored(key) {
            return;
        }
        let interactions = self.collect_settled();
        let message = match focused(&interactions, focus).map(|item| &item.trigger) {
            Some(trigger @ Trigger::Adjust(adjust)) => {
                (adjust.rules.keys)(trigger, &mut self.editing, key)
            }
            // The control is gone from under the edit: Confirm still closes
            // it, and nothing is left for a step to move.
            _ => {
                if key == Button::Confirm {
                    self.editing = None;
                    request_update();
                }
                None
            }
        };
        drop(interactions);
        if let Some(message) = message {
            self.dispatch(message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ignored;
    use crate::host::Button;

    #[test]
    fn an_edit_ignores_exactly_the_keys_it_does_nothing_with() {
        let every = [
            Button::Back,
            Button::Confirm,
            Button::Left,
            Button::Right,
            Button::Up,
            Button::Down,
            Button::Power,
            Button::PageBack,
            Button::PageForward,
            Button::NavNext,
            Button::NavPrevious,
            Button::ScreenLeft,
            Button::ScreenRight,
            Button::ScreenUp,
            Button::ScreenDown,
        ];
        for key in every {
            let used = matches!(
                key,
                Button::Back
                    | Button::Confirm
                    | Button::Left
                    | Button::Right
                    | Button::Up
                    | Button::Down
                    | Button::PageBack
                    | Button::PageForward
            );
            assert_eq!(ignored(key), !used, "{key:?}");
        }
    }
}
