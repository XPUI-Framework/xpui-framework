//! Turning one frame of input into a message.
//!
//! Pure functions over the interactions a tree declared. Kept apart from the
//! runtime so the *policy* — which control a touch resolves to, what Confirm
//! fires, which control Left/Right nudge — can be read and tested without the
//! lifecycle around it.

use crate::Point;
use crate::host::{Theme, ThemeMetric};
use crate::view::{InputMask, Interaction, Interactions, Trigger};

/// The message from the first interaction under `point` that accepts `kind`.
///
/// Later declarations win: a container declares its own region before its
/// children in a `Tappable`, so scanning backwards resolves to the innermost
/// control.
pub(crate) fn resolve<M: Clone>(
    interactions: &Interactions<M>,
    point: Point,
    kind: InputMask,
) -> Option<M> {
    under(interactions, point, kind).and_then(|item| item.trigger.resolve_at(item.rect, point))
}

/// The interaction a touch at `point` reaches that accepts `kind`: the last
/// declared whose control drew under it, or else the last whose finger's
/// [reach](Interaction::reach) holds it.
///
/// **What a control drew comes before a neighbour's reach.** A reach grown
/// to a finger's width may spill into the control beside it; a touch inside
/// what that control drew is still its own.
fn under<M>(
    interactions: &Interactions<M>,
    point: Point,
    kind: InputMask,
) -> Option<&Interaction<M>> {
    let finger = Theme::metric(ThemeMetric::MinTouchSize);
    let (mut drawn, mut reached) = (None, None);
    for item in interactions.items() {
        if !item.mask.contains(kind) {
            continue;
        }
        if item.rect.contains(point) {
            drawn = Some(item);
        } else if item.reaches(point, finger) {
            reached = Some(item);
        }
    }
    drawn.or(reached)
}

/// The first region that claims a swipe of `kind` ([`InputMask::SWIPE_UP`]
/// or [`InputMask::SWIPE_DOWN`]), wherever it is, and the message it sends:
/// `Some(None)` for a claim with no message, which holds the swipe and does
/// nothing, as a paged view does at its last page.
pub(crate) fn swiped<M: Clone>(
    interactions: &Interactions<M>,
    kind: InputMask,
) -> Option<Option<M>> {
    interactions
        .items()
        .iter()
        .find(|item| item.mask.contains(kind))
        .map(|item| item.trigger.resolve_at(item.rect, item.rect.origin))
}

/// Whether the innermost tap region under `point` is a [`Trigger::Back`].
pub(crate) fn back_at<M>(interactions: &Interactions<M>, point: Point) -> bool {
    under(interactions, point, InputMask::TAP)
        .is_some_and(|item| matches!(item.trigger, Trigger::Back))
}

/// Whether the innermost `LONG_PRESS` region under `origin`, where the finger
/// went down, fires: the finger at `now` is still inside it, and it has a
/// message to send, which [`resolve`] at `origin` then finds.
///
/// A finger that slid off the control fires nothing, as a tap released outside
/// its control does not.
pub(crate) fn long_press<M>(interactions: &Interactions<M>, origin: Point, now: Point) -> bool {
    under(interactions, origin, InputMask::LONG_PRESS)
        .is_some_and(|item| item.reach().contains(now) && !matches!(item.trigger, Trigger::Back))
}

/// The focused interaction, if any.
pub(crate) fn focused<M>(interactions: &Interactions<M>, focus: usize) -> Option<&Interaction<M>> {
    interactions
        .items()
        .iter()
        .filter(|item| item.mask.contains(InputMask::FOCUS))
        .nth(focus)
}

/// Whether this is a control the keys move rather than fire.
///
/// **One question, asked in three places**: a control that is adjustable to
/// one of them and not the others opens a mode that nothing can drive.
/// Whether an edit may *open* on it needs a way back as well, and
/// [`Trigger::is_editable`](crate::view::Trigger::is_editable) asks that.
pub(crate) fn adjustable<M>(item: &Interaction<M>) -> bool {
    item.mask.contains(InputMask::ADJUST)
}

/// A relative nudge for the focused control, for Left/Right.
pub(crate) fn focused_step<M: Clone>(
    interactions: &Interactions<M>,
    focus: usize,
    delta: i32,
) -> Option<M> {
    let item = focused(interactions, focus)?;
    if !adjustable(item) {
        return None;
    }
    item.trigger.resolve_step(delta)
}

/// The focused interaction's message, for Confirm.
pub(crate) fn focused_message<M: Clone>(interactions: &Interactions<M>, focus: usize) -> Option<M> {
    let item = focused(interactions, focus)?;

    // **Confirm never fires a control the keys move.** Asked through
    // `adjustable` rather than of the trigger's shape: an absolute trigger
    // fired from a focus rather than a touch has no position to resolve, and
    // resolves at the centre of its own track.
    if adjustable(item) {
        return None;
    }

    let x = item.rect.x() + item.rect.width() / 2;
    item.trigger.resolve(item.rect, x)
}

#[cfg(test)]
mod tests;
