//! One frame of touch: a drag, a long press, then a tap.

use super::Core;
use crate::geometry::Point;
use crate::host::{Input, millis, stray};
use crate::screen::routing::{back_at, long_press, resolve};
use crate::view::{InputMask, Interactions};

/// How long a finger rests before a hold becomes a long press.
///
/// The delay before a held key starts repeating, so a finger and a key cross
/// from a press into a hold at the same moment. Time rather than a theme
/// metric: every metric the theme answers is a length in pixels.
const LONG_PRESS_MS: u32 = 500;

/// A finger that has stayed down, and what became of it.
pub(super) struct Hold {
    /// Where the finger was first seen down. A long press resolves here, the
    /// way a tap resolves where the finger went down.
    origin: Point,
    /// When the hold started, or last re-armed.
    since: u32,
    /// When a held frame was last seen, so a blind loop cannot time the hold.
    seen: u32,
    /// Whether the threshold has been crossed, and whether that fired.
    outcome: Outcome,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Outcome {
    /// Still under the threshold.
    Waiting,
    /// A long press fired. The release that ends the hold fires nothing.
    Fired,
    /// Crossed the threshold with nothing to fire, so the release is a tap.
    Declined,
}

impl<M: Clone> Core<'_, M> {
    /// One frame of touch. Returns whether it consumed the frame.
    pub(super) fn touch(&mut self) -> bool {
        if let Some(point) = Input::touch_held() {
            let interactions = self.collect_settled();
            if let Some(message) = resolve(&interactions, point, InputMask::DRAG) {
                self.dragging = true;
                self.hold = None;
                self.dispatch(message);
                return true;
            }
            // Timed only for a tree that watches for a long press: see
            // `Holds`.
            if let Some(holds) = interactions.holds()
                && let Some(origin) = (holds.held)(&mut self.hold, &interactions, point)
                && let Some(message) = resolve(&interactions, origin, InputMask::LONG_PRESS)
            {
                self.dispatch(message);
                return true;
            }
        }

        let released = Input::touch_released();
        if released && self.dragging {
            // Swallow the release that ended a drag: otherwise it reads as
            // a tap elsewhere and, on an overlay, closes the panel.
            self.dragging = false;
            self.hold = None;
            return true;
        }

        let tap = Input::tap();
        let fired = self
            .hold
            .as_ref()
            .is_some_and(|hold| hold.outcome == Outcome::Fired);
        if released || tap.is_some() {
            self.hold = None;
        }
        // The same finger already said what it meant. Its release is the end
        // of the long press, not a second, shorter one.
        if fired && (released || tap.is_some()) {
            return true;
        }

        let Some(point) = tap else {
            return false;
        };
        let interactions = self.collect_settled();
        if back_at(&interactions, point) {
            self.back();
            return true;
        }
        if let Some(message) = resolve(&interactions, point, InputMask::TAP) {
            self.dispatch(message);
            return true;
        }
        // Outside every row of a dialog that says how to dismiss it. A dialog
        // without one leaves the tap to the screen, as it always did.
        if interactions.captured_focus().is_some()
            && let Some(message) = interactions.dismissal().cloned()
        {
            self.dispatch(message);
            return true;
        }
        if let Some(message) = self.screen.on_background_tap(point) {
            self.dispatch(message);
            return true;
        }
        // A tap on nothing at all. Noted, and shown, only for a tree that
        // asked, and not past a dialog: anywhere else a repaint would change
        // nothing.
        if !interactions.has_captured() {
            stray::note();
        }
        false
    }
}

/// How the runtime turns a held finger into a long press: a function pointer
/// that only a region declaring a long press stores, so a tree with
/// nothing that answers a long press links none of the timing or routing.
pub(crate) struct Holds<M> {
    /// Where the finger held at `point` went down, on the frame its hold
    /// long-presses a region; times the hold in `hold` and settles its
    /// outcome. The runtime resolves the message there, as for a tap.
    pub(super) held: fn(&mut Option<Hold>, &Interactions<M>, Point) -> Option<Point>,
}

impl<M> Holds<M> {
    /// The runtime's long press.
    pub(crate) fn new() -> Self {
        Holds { held: held::<M> }
    }
}

impl<M> Clone for Holds<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for Holds<M> {}

/// One held frame at `point`: where the finger went down, once the hold
/// crosses the threshold on a region that answers a long press.
fn held<M>(hold: &mut Option<Hold>, interactions: &Interactions<M>, point: Point) -> Option<Point> {
    let origin = crossed(hold, point)?;
    let fires = long_press(interactions, origin, point);
    if let Some(hold) = hold.as_mut() {
        hold.outcome = match fires {
            true => Outcome::Fired,
            false => Outcome::Declined,
        };
    }
    fires.then_some(origin)
}

/// Times a held finger. Returns where it went down on the frame the hold
/// crosses the threshold, and `None` on every other.
///
/// The caller settles the outcome, so this answers once per hold.
fn crossed(hold: &mut Option<Hold>, point: Point) -> Option<Point> {
    let now = millis();
    let hold = hold.get_or_insert(Hold {
        origin: point,
        since: now,
        seen: now,
        outcome: Outcome::Waiting,
    });
    let gap = now.wrapping_sub(core::mem::replace(&mut hold.seen, now));
    if hold.outcome != Outcome::Waiting {
        return None;
    }
    // The guard auto-repeat has, for the same reason: a panel blocking
    // through a refresh leaves the loop blind, and crediting that gap to the
    // hold turns a tap into a long press.
    if gap >= LONG_PRESS_MS {
        hold.since = now;
        return None;
    }
    (now.wrapping_sub(hold.since) >= LONG_PRESS_MS).then_some(hold.origin)
}
