//! One frame of touch: a drag, a long press, then a tap.

use super::Core;
use crate::geometry::{Point, Rect};
use crate::host::{Input, Key, millis, request_update, stray};
use crate::screen::routing::{back_at, focused, long_press, resolve, tapped};
use crate::view::{InputMask, Interactions};

/// How long a finger rests before a hold becomes a long press.
///
/// The delay before a held key starts repeating, so a finger and a key cross
/// from a press into a hold at the same moment. Time rather than a theme
/// metric: every metric the theme answers is a length in pixels.
const LONG_PRESS_MS: u32 = 500;

/// A finger that has stayed down, and what became of it; or a tap that
/// selected its control, waiting for the paint that shows it.
pub(super) struct Hold {
    /// Where the finger was first seen down. A long press resolves here, the
    /// way a tap resolves where the finger went down. For a waiting tap,
    /// where it landed from the corner of the control it selected.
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
    /// A tap moved the selection to its control. The frame after the paint
    /// that shows it sends the message, so the selection is on the panel
    /// before an action that leaves the screen or the app runs.
    Tapped,
    /// A long press moved the selection to its control: as a tap does, the
    /// frame after the paint that shows it sends the long press.
    Pressed,
}

impl Hold {
    /// A tap that selected its control, waiting for the paint that shows it:
    /// `origin` is where it landed, from the control's corner.
    pub(super) fn tapped(origin: Point) -> Self {
        Hold::settled(origin, Outcome::Tapped)
    }

    fn settled(origin: Point, outcome: Outcome) -> Self {
        Hold {
            origin,
            since: 0,
            seen: 0,
            outcome,
        }
    }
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
                // A long press selects what it acts on, as a tap does: a
                // selection that moves is painted first, and the frame after
                // sends it, so a menu opens over the row it is about.
                if let Some(offset) = self.select_at(&interactions, origin) {
                    self.hold = Some(Hold::settled(offset, Outcome::Pressed));
                    request_update();
                    return true;
                }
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
        let mut interactions = self.collect_settled();
        if back_at(&interactions, point) {
            // The arrow is the Back key drawn: the screen hears it first, so
            // one that asks before leaving asks on touch too.
            if let Some(message) = self.screen.on_key(Key::Back) {
                self.dispatch(message);
            } else {
                self.back();
            }
            return true;
        }
        if let Some((message, selected)) = tapped(&interactions, point) {
            // A tap selects what it acts on: focus moves there, and a screen
            // the message opens returns to it. Inside a dialog focus walks
            // its options, and the tap only acts.
            // A selection that moves is painted first, on every board, and
            // the frame after acts: an action that leaves the screen or the
            // app would otherwise run before it was ever shown.
            if let Some(origin) = self.select(selected, &interactions, point) {
                self.hold = Some(Hold::tapped(origin));
                request_update();
                return true;
            }
            self.dispatch_routed(&mut interactions, message);
            return true;
        }
        // Outside every row of a dialog that says how to dismiss it. A dialog
        // without one leaves the tap to the screen, as it always did; one
        // dismissed by Back only, a popup's Cancel, takes the tap and does
        // nothing, and the frame's keys still run.
        if interactions.captured_focus().is_some()
            && let Some(message) = interactions.dismissal().cloned()
        {
            if interactions.back_only() {
                return false;
            }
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

impl<M: Clone> Core<'_, M> {
    /// One frame. A tap that selected its control a frame ago acts, now the
    /// paint has shown the selection, and nothing else runs; otherwise the
    /// frame's input runs as [`run_loop`](Self::run_loop) reads it.
    ///
    /// Out of line, so each screen's driver calls one copy per message type.
    #[inline(never)]
    pub(in crate::screen) fn frame(&mut self) {
        self.arrive();
        if !self.act_on_tap() {
            self.input();
        }
    }

    /// Sends what a view that came into sight in the last paint sends,
    /// once that paint is on the panel: see
    /// [`on_appear`](crate::Modifiers::on_appear).
    fn arrive(&mut self) {
        if !crate::view::appear::arrived() {
            return;
        }
        let mut table = self.collect();
        if let Some(message) = table.take_arrival() {
            self.dispatch_routed(&mut table, message);
        }
    }

    /// The frame's input, in a frame of its own: the act above keeps its
    /// table out of every other path's stack.
    #[inline(never)]
    fn input(&mut self) {
        self.run_loop();
    }

    /// Focus moves to `selected`, the control a touch at `point` reached,
    /// unless a dialog holds it. Returns where the touch landed from the
    /// control's corner when the selection moved, which is then painted
    /// before anything acts.
    fn select(
        &mut self,
        selected: Option<(usize, Rect)>,
        interactions: &Interactions<M>,
        point: Point,
    ) -> Option<Point> {
        let (index, rect) = selected.filter(|_| interactions.captured_focus().is_none())?;
        let moved = index != self.focus;
        self.focus = index;
        self.anchor_at(rect);
        moved.then(|| Point::new(point.x - rect.x(), point.y - rect.y()))
    }

    /// [`select`](Self::select) for a long press at `origin`: the control
    /// a tap there would select.
    fn select_at(&mut self, interactions: &Interactions<M>, origin: Point) -> Option<Point> {
        let selected = tapped(interactions, origin).and_then(|(_, selected)| selected);
        self.select(selected, interactions, origin)
    }

    /// Acts on the tap or long press a frame ago: sends what the selected
    /// control sends for it where that one landed. Returns whether there
    /// was one.
    fn act_on_tap(&mut self) -> bool {
        let (offset, outcome) = match self.hold {
            Some(Hold {
                origin,
                outcome: outcome @ (Outcome::Tapped | Outcome::Pressed),
                ..
            }) => (origin, outcome),
            _ => return false,
        };
        // A finger still on a long press ends it: its release sends nothing.
        let still_held = outcome == Outcome::Pressed && Input::touch_held().is_some();
        self.hold = still_held.then(|| Hold::settled(offset, Outcome::Fired));
        let mut interactions = self.collect_settled();
        let message = focused(&interactions, self.focus).and_then(|item| {
            let at = Point::new(item.rect.x() + offset.x, item.rect.y() + offset.y);
            match outcome {
                Outcome::Pressed => resolve(&interactions, at, InputMask::LONG_PRESS),
                _ => item.trigger.resolve_at(item.rect, at),
            }
        });
        // The table is let go before the update, as a fresh tap's is.
        if let Some(message) = message {
            self.dispatch_routed(&mut interactions, message);
        }
        true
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
