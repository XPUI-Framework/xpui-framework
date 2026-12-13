//! Where the focused control was painted, so focus follows the control, not
//! its place in the order, when the screen's state changes the tree.
//!
//! Focus is an index into the focusable controls in tree order, which a
//! control added or removed above the focused one shifts. So the runtime
//! keeps where the focused control was painted, and after a change moves
//! focus to the control of the same size nearest that place; with none of
//! that size left, focus keeps its index, on the last control if the order
//! got shorter.
//!
//! **Kept once for the app, not in each runtime**: only the screen on top
//! takes input, and a place in each boxed runtime would be heap for every
//! screen pushed. The place belongs to the runtime that painted it, by
//! address, and only that runtime seeks with it. A runtime covered keeps its
//! own in the room a held button takes ([`Held`]), to seek with when shown.

use super::Core;
use super::input::Held;
use crate::geometry::Rect;
use crate::screen::routing::focused;
use crate::view::{InputMask, Interactions, NO_FOCUS};

impl<M> Core<'_, M> {
    /// This runtime, as the place's owner is kept.
    fn identity(&self) -> usize {
        core::ptr::from_ref(self).cast::<()>() as usize
    }

    /// The control focus should move to, when the screen's state may have
    /// changed since focus was last painted and it is not the control focus
    /// indexes; `None` otherwise, or while a dialog holds input, whose
    /// options are another order.
    /// Focus lost ([`lost`](Self::lost)) goes to the screen's default stop
    /// when there is one.
    pub(super) fn refound(&self, interactions: &Interactions<M>) -> Option<usize> {
        if interactions.captured_focus().is_some() {
            return None;
        }
        let seeking = place::seeking() && place::owner() == self.identity();
        if (self.lost || seeking && gone(interactions, place::get()))
            && let Some(preferred) = interactions.preferred()
        {
            return (preferred != self.focus).then_some(preferred);
        }
        match seeking {
            true => seek(interactions, place::get(), self.focus),
            false => None,
        }
    }

    /// Moves focus to the control [`refound`](Self::refound) names. Returns
    /// whether it moved.
    pub(super) fn refind(&mut self, interactions: &Interactions<M>) -> bool {
        match self.refound(interactions) {
            Some(index) => {
                self.focus = index;
                true
            }
            None => false,
        }
    }

    /// Keeps where the focused control is in a tree just painted, and stops
    /// seeking. A tree behind a dialog keeps nothing, so the control the
    /// dialog was opened from is what focus returns to when it goes.
    ///
    /// The last screen painted owns the place: under an overlay, the screen
    /// beneath paints first, and a message the overlay sent between its
    /// paints finds focus by its place in the order, as before.
    ///
    /// Focus is lost while the control it was on is gone, or it names none,
    /// and the screen's default stop is not there to take it.
    pub(super) fn anchor_to(&mut self, interactions: &Interactions<M>) {
        if interactions.captured_focus().is_some() {
            return;
        }
        let seeking = place::seeking() && place::owner() == self.identity();
        let item = focused(interactions, self.focus);
        let gone =
            seeking && gone(interactions, place::get()) || item.is_none() && self.focus != NO_FOCUS;
        self.lost = (self.lost || gone) && interactions.preferred().is_none();
        match item {
            Some(item) => place::set(self.identity(), item.rect),
            None => place::set(0, Rect::default()),
        }
    }

    /// Where focus starts on a screen not yet painted, when that is not where
    /// it is: its first control that is not secondary, as a tag is, so a
    /// book opens on its actions and not on its first subject. A screen
    /// shown again keeps the focus it had.
    pub(super) fn opening(&self, interactions: &Interactions<M>) -> Option<usize> {
        if self.painted || self.focus == NO_FOCUS {
            return None;
        }
        let first = interactions.first_primary();
        (first < interactions.focusable_count() && first != self.focus).then_some(first)
    }

    /// Settles focus where [`opening`](Self::opening) says. Returns whether
    /// it moved.
    pub(super) fn open_on(&mut self, interactions: &Interactions<M>) -> bool {
        self.opening(interactions)
            .inspect(|&index| self.focus = index)
            .is_some()
    }

    /// Keeps `rect` as where focus is: the control a tap just selected, which
    /// the paint has not shown focused yet.
    pub(super) fn anchor_at(&mut self, rect: Rect) {
        self.lost = false;
        place::set(self.identity(), rect);
    }

    /// A message is about to change the screen's state: focus is to follow
    /// its control into the tree the change builds. Only from `dispatch`: a
    /// lifecycle hook runs as a screen goes under another or comes back, and
    /// the screen on top has painted its own place over this one's by then;
    /// [`uncover`](Self::uncover) seeks with the place kept as it went under.
    pub(super) fn seek_after_change(&self) {
        if place::owner() == self.identity() {
            place::seek();
        }
    }

    /// A screen pushed over this one covers it: what the last paint declared
    /// no longer stands, and where it showed focus is kept, if that paint was
    /// this screen's, for [`uncover`](Self::uncover). A button held is let
    /// go: the screen on top reads input now.
    pub(in crate::screen) fn cover(&mut self) {
        self.forget();
        self.repeat.held = match place::owner() == self.identity() {
            true => Held::Covered(place::now()),
            false => Held::None,
        };
    }

    /// The screen over this one went and it shows again: what the last paint
    /// declared no longer stands, and focus follows its control from the
    /// place kept as it went under, as after a message.
    pub(in crate::screen) fn uncover(&mut self) {
        self.forget();
        if let Held::Covered(kept) = core::mem::replace(&mut self.repeat.held, Held::None) {
            place::give(self.identity(), kept);
        }
    }

    /// Focus moved with no change to the screen: the place no longer says
    /// where it is until the paint that shows it. Inside a dialog focus walks
    /// its options, and the place it was opened from stands.
    pub(super) fn unanchor(&mut self) {
        if self.focus_before_capture.is_none() {
            self.lost = false;
        }
        if self.focus_before_capture.is_none() && place::owner() == self.identity() {
            place::set(0, Rect::default());
        }
    }
}

/// Where focus was painted, as a covered runtime keeps it in the room of a
/// held button: x, y, width and height, each held to an `i16`, which a
/// panel's sides are far inside. A side past it (a lazy row scrolled to
/// more than 32,767 px down) stops at the end of the range rather than
/// wrapping to the other side: the seek then finds the control nearest it.
pub(super) struct Place([i16; 4]);

/// `side`, held to the range of an `i16`.
fn cut(side: i32) -> i16 {
    i16::try_from(side).unwrap_or(if side < 0 { i16::MIN } else { i16::MAX })
}

/// Whether the control focus was painted on at `anchor` is gone: no
/// control of its size is left that [`seek`] could land on.
fn gone<M>(interactions: &Interactions<M>, anchor: Rect) -> bool {
    !interactions.focusables().any(|(_, item)| {
        item.rect.size == anchor.size
            && (!item.mask.contains(InputMask::IDLE) || item.rect == anchor)
    })
}

/// The index of the focusable control as large as `anchor` nearest it,
/// counted along both axes and the first in tree order on a tie; with none
/// that large, the last control when `focus` is past it, else `focus`. An
/// idle control is never found, but at `anchor` itself: the control focus
/// was on, gone idle under it. Where the rule would land on an idle one, the
/// nearest control of any size that is not. `None` when that is the control
/// at `focus` already.
fn seek<M>(interactions: &Interactions<M>, anchor: Rect, focus: usize) -> Option<usize> {
    let distance = |rect: Rect| rect.x().abs_diff(anchor.x()) + rect.y().abs_diff(anchor.y());
    let mut nearest = None;
    let mut least = u32::MAX;
    let mut awake = None;
    let mut least_awake = u32::MAX;
    let count = interactions.focusable_count();
    for (index, item) in interactions.focusables() {
        let (rect, idle) = (item.rect, item.mask.contains(InputMask::IDLE));
        let away = distance(rect);
        if rect.size == anchor.size && away < least && (!idle || rect == anchor) {
            least = away;
            nearest = Some(index);
        }
        if !idle && away < least_awake {
            least_awake = away;
            awake = Some(index);
        }
    }
    let found = match nearest {
        Some(index) => index,
        None if focus >= count && count > 0 => count - 1,
        None => focus,
    };
    let found = match nearest.is_none() && interactions.is_idle(found) {
        true => awake.unwrap_or(found),
        false => found,
    };
    (found != focus).then_some(found)
}

/// The place on a device, which has one thread: atomics, read and written
/// whole.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod place {
    use core::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};

    use super::Place;
    use crate::geometry::Rect;

    /// The runtime the place is for; 0 for none.
    static OWNER: AtomicUsize = AtomicUsize::new(0);
    static SEEKING: AtomicBool = AtomicBool::new(false);
    /// x, y, width and height.
    static RECT: [AtomicI32; 4] = [const { AtomicI32::new(0) }; 4];

    pub(super) fn owner() -> usize {
        OWNER.load(Ordering::Relaxed)
    }

    pub(super) fn seeking() -> bool {
        SEEKING.load(Ordering::Relaxed)
    }

    pub(super) fn seek() {
        SEEKING.store(true, Ordering::Relaxed);
    }

    pub(super) fn get() -> Rect {
        let [x, y, width, height] = &RECT;
        Rect::new(
            x.load(Ordering::Relaxed),
            y.load(Ordering::Relaxed),
            width.load(Ordering::Relaxed),
            height.load(Ordering::Relaxed),
        )
    }

    /// Keeps `rect` for `owner`, and stops seeking.
    pub(super) fn set(owner: usize, rect: Rect) {
        let [x, y, width, height] = &RECT;
        x.store(rect.x(), Ordering::Relaxed);
        y.store(rect.y(), Ordering::Relaxed);
        width.store(rect.width(), Ordering::Relaxed);
        height.store(rect.height(), Ordering::Relaxed);
        OWNER.store(owner, Ordering::Relaxed);
        SEEKING.store(false, Ordering::Relaxed);
    }

    /// The place as the last paint left it, for a runtime going under
    /// another to keep.
    pub(super) fn now() -> Place {
        let [x, y, width, height] = &RECT;
        Place([x, y, width, height].map(|side| super::cut(side.load(Ordering::Relaxed))))
    }

    /// Gives `owner` back the place it kept, and seeks with it.
    pub(super) fn give(owner: usize, kept: Place) {
        let [x, y, width, height] = &RECT;
        let Place([kept_x, kept_y, kept_width, kept_height]) = kept;
        x.store(kept_x.into(), Ordering::Relaxed);
        y.store(kept_y.into(), Ordering::Relaxed);
        width.store(kept_width.into(), Ordering::Relaxed);
        height.store(kept_height.into(), Ordering::Relaxed);
        OWNER.store(owner, Ordering::Relaxed);
        SEEKING.store(true, Ordering::Relaxed);
    }
}

/// **Thread-local under test**, as `host::stray`'s flags are: a test binary
/// runs its cases in parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod place {
    use core::cell::Cell;

    use super::Place;
    use crate::geometry::Rect;

    thread_local! {
        static OWNER: Cell<usize> = const { Cell::new(0) };
        static SEEKING: Cell<bool> = const { Cell::new(false) };
        static RECT: Cell<Rect> = Cell::new(Rect::default());
    }

    pub(super) fn owner() -> usize {
        OWNER.with(Cell::get)
    }

    pub(super) fn seeking() -> bool {
        SEEKING.with(Cell::get)
    }

    pub(super) fn seek() {
        SEEKING.with(|seeking| seeking.set(true));
    }

    pub(super) fn get() -> Rect {
        RECT.with(Cell::get)
    }

    /// Keeps `rect` for `owner`, and stops seeking.
    pub(super) fn set(owner: usize, rect: Rect) {
        RECT.with(|kept| kept.set(rect));
        OWNER.with(|kept| kept.set(owner));
        SEEKING.with(|seeking| seeking.set(false));
    }

    /// The place as the last paint left it, for a runtime going under
    /// another to keep.
    pub(super) fn now() -> Place {
        let rect = get();
        Place([rect.x(), rect.y(), rect.width(), rect.height()].map(super::cut))
    }

    /// Gives `owner` back the place it kept, and seeks with it.
    pub(super) fn give(owner: usize, kept: Place) {
        let [x, y, width, height] = kept.0.map(i32::from);
        set(owner, Rect::new(x, y, width, height));
        seek();
    }
}

#[cfg(test)]
mod tests {
    use super::super::input::Repeat;
    use super::seek;
    use crate::geometry::Rect;
    use crate::view::{InputMask, Interactions, Trigger};

    /// An idle control is never where focus follows to, though it is the
    /// nearest of the size; at the place focus was, it is the control focus
    /// was on, gone idle under it, and focus stays.
    #[test]
    fn an_idle_control_is_found_only_where_focus_was() {
        let idle = Rect::new(0, 100, 40, 40);
        let mut table = Interactions::<u8>::new(0);
        table.declare(idle, InputMask::DEFAULT, Trigger::Message(0));
        table.mark_from(0, InputMask::IDLE, true);
        let awake = Rect::new(400, 100, 40, 40);
        table.declare(awake, InputMask::DEFAULT, Trigger::Message(1));
        assert_eq!(seek(&table, Rect::new(0, 200, 40, 40), 5), Some(1));
        assert_eq!(seek(&table, idle, 0), None, "it stays");
    }

    /// A covered screen keeps its place in a held button's room: a runtime,
    /// and so every screen pushed, is no larger for it.
    #[test]
    fn a_covered_place_takes_no_room_of_its_own() {
        assert_eq!(
            core::mem::size_of::<Repeat>(),
            16,
            "when input was seen, a button, when it went down and when it last fired"
        );
    }

    /// A side past an `i16` stops at the end of its range, not wrapped to
    /// the other side: a focused row far down a long list stays down.
    #[test]
    fn a_place_past_the_range_stops_at_its_end() {
        assert_eq!(super::cut(40_000), i16::MAX);
        assert_eq!(super::cut(-40_000), i16::MIN);
        assert_eq!(super::cut(-12), -12);
    }
}
