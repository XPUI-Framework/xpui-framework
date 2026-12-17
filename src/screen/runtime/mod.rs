//! The state a screen never sees: which interaction holds focus, how far the
//! content is scrolled, and the tree painted from the two.

mod anchor;
mod edit;
mod input;
mod kept;
#[cfg(test)]
mod lazy;
mod page;
mod scroll;
mod swipe;
mod touch;

#[cfg(test)]
mod tests;

pub(crate) use edit::{Editing, Rules};
use input::Repeat;
pub(crate) use page::Page;
pub(crate) use scroll::Scrolls;
use scroll::Step;
pub(crate) use touch::Holds;

use core::num::NonZeroU16;

use super::Screen;
use crate::host::{Input, Renderer, request_update};
use crate::host::{ValueMode, Walk};
use crate::screen::routing::{focused, walks_a_row};
use crate::view::{Interactions, NO_FOCUS, Trigger};

/// The runtime as its code sees it: the screen behind a [`Page`].
pub(crate) type Core<'s, M> = Runtime<dyn Page<M> + 's>;

/// How [`Runtime::build`] treats the tree it walked.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Paint {
    /// Walk it only.
    No,
    /// Paint it, unless focus has to settle first or a dialog holds input.
    IfSettled,
    /// Paint it.
    Yes,
}

/// Drives a [`Screen`]: owns focus, input routing, repeat timing and the
/// first-paint guard.
///
/// Under the `testing` feature it also holds a screen to the rule at
/// [`Screen::body`]: the interactions the last paint declared are kept until
/// the screen's state may change, and a tree built for input that declares
/// anything else fails the test driving it.
///
/// The screen is the last field, so the runtime's code works on
/// `Runtime<dyn Page<M>>` and is shared by every screen sending `M`.
pub struct Runtime<S: ?Sized> {
    /// Index into the focusable interactions, in tree order.
    focus: usize,
    /// No touch is routed before the first paint: the tree a touch would be
    /// tested against has not been shown yet.
    painted: bool,
    /// Swallows the release that ends a drag, so it cannot also read as a tap.
    dragging: bool,
    /// The control focus was on went away (none of its size left, or none
    /// at all), and focus goes to the screen's default stop
    /// ([`default_focus`](crate::Modifiers::default_focus)) as soon as one
    /// is there: a book's Download, put away while it downloads, hands focus
    /// to the Read that replaces it. Focus moved by hand is not lost.
    lost: bool,
    /// The finger resting on the panel, timed towards a long press; or a tap
    /// that selected its control, waiting for the paint that shows it.
    hold: Option<touch::Hold>,
    /// Where focus sat before a view captured input, so dismissing a dialog
    /// returns to the row that opened it rather than wherever its index landed.
    focus_before_capture: Option<usize>,
    /// Which capturing view focus was last adopted for, so one dialog
    /// replacing another opens on its own preference.
    adopted_capture: u32,
    /// How far the screen's scrolling view is scrolled. Owned here because the
    /// view tree is rebuilt every frame and could not remember it, and because
    /// keeping focus visible is the runtime's job — a screen never sees it.
    scroll: i32,
    repeat: Repeat,
    /// `Some` while a value is being changed in place.
    editing: Option<Editing>,
    /// How many controls the last paint declared, plus one, until an input
    /// or a change of state spends it: see
    /// [`painted_count`](Core::painted_count).
    painted_focusables: Option<NonZeroU16>,
    /// Under `testing`, what the last paint declared, until the screen's
    /// state may change: see [`check_kept`](Runtime::check_kept).
    #[cfg(any(test, feature = "testing"))]
    kept: Option<crate::view::Regions>,
    pub(super) screen: S,
}

impl<S: Screen> Runtime<S> {
    /// A runtime driving `screen`, focus on its first control; on a device
    /// with no keys ([`Input::has_keys`]), no focus, and so no ring, until a
    /// key arrives or a swipe that moves the selection brings it in.
    pub fn new(screen: S) -> Self {
        Runtime {
            focus: if Input::has_keys() { 0 } else { NO_FOCUS },
            painted: false,
            dragging: false,
            lost: false,
            hold: None,
            focus_before_capture: None,
            adopted_capture: 0,
            scroll: 0,
            repeat: Repeat::NONE,
            editing: None,
            painted_focusables: None,
            #[cfg(any(test, feature = "testing"))]
            kept: None,
            screen,
        }
    }

    /// The screen itself.
    ///
    /// Exposed only for tests that drive the runtime directly.
    #[cfg(any(test, feature = "testing"))]
    pub fn screen(&self) -> &S {
        &self.screen
    }

    /// Which interaction holds focus.
    ///
    /// Exposed only for tests that drive the runtime directly; screens never
    /// see focus at all.
    #[cfg(any(test, feature = "testing"))]
    pub fn focused_index(&self) -> usize {
        self.focus
    }
}

impl<M> Core<'_, M> {
    /// Moves focus in or out of a capturing view. Returns whether it moved.
    ///
    /// Entering capture parks the outer focus and adopts the view's preference —
    /// a picker opens on the value already chosen. Leaving puts the old focus
    /// back, so dismissing a dialog returns to the row that opened it rather
    /// than wherever its index happened to land. A different view capturing in
    /// its place is adopted afresh, and the parked focus stays parked. With
    /// no dialog, focus follows the control a message moved (see
    /// [`refound`](Self::refound)).
    fn adopt_capture(&mut self, interactions: &Interactions<M>) -> bool {
        let identity = interactions.capture_identity();
        match interactions.captured_focus() {
            Some(preferred)
                if self.focus_before_capture.is_none() || identity != self.adopted_capture =>
            {
                self.focus_before_capture.get_or_insert(self.focus);
                self.adopted_capture = identity;
                self.focus = preferred.min(interactions.focusable_count().saturating_sub(1));
                true
            }
            None => match self.focus_before_capture.take() {
                Some(previous) => {
                    self.focus = previous;
                    // To the control the dialog was opened from, wherever
                    // the screen's answer moved it.
                    self.refind(interactions);
                    true
                }
                // With no dialog, to the control a message moved.
                None => self.refind(interactions),
            },
            _ => false,
        }
    }

    /// Scrolls the minimum needed to bring the focused interaction fully into
    /// view. Returns whether the offset moved.
    ///
    /// Minimum rather than centring: on a panel that repaints whole and takes a
    /// second or more, the less that shifts under the eye the better.
    fn settle_scroll(&mut self, interactions: &Interactions<M>) -> bool {
        match self.settled_scroll(interactions) {
            Some(next) => {
                self.scroll = next;
                true
            }
            None => false,
        }
    }

    /// The offset [`settle_scroll`](Self::settle_scroll) would move to, or
    /// `None` when it would stay, or nothing on the screen scrolls.
    fn settled_scroll(&self, interactions: &Interactions<M>) -> Option<i32> {
        (interactions.scrolls()?.settle)(interactions, self.focus, self.scroll)
    }

    /// Whether [`collect_settled`](Self::collect_settled) would build again:
    /// focus moving into or out of a dialog, or the scroll following focus.
    fn unsettled(&self, interactions: &Interactions<M>) -> bool {
        let capture_moves = match interactions.captured_focus() {
            Some(_) => {
                self.focus_before_capture.is_none()
                    || interactions.capture_identity() != self.adopted_capture
            }
            None => self.focus_before_capture.is_some(),
        };
        capture_moves
            || self.opening(interactions).is_some()
            || self.refound(interactions).is_some()
            || interactions.captured_focus().is_none()
                && self.settled_scroll(interactions).is_some()
    }

    /// Collects, then settles focus against whatever captured input this frame,
    /// so every caller — Confirm, Up/Down, taps — reads the same table.
    fn collect_settled(&mut self) -> Interactions<M> {
        // Built for this input, so the paint's count is spent.
        self.painted_focusables = None;
        let interactions = self.collect();
        self.check_kept(&interactions);
        // The scroll settles only while nothing has captured input. `self.focus`
        // then indexes the dialog's rows, not the screen's, so settling against
        // it reads "option 0" as "the top of the content" and drags the list
        // out from under the dialog. Content behind an overlay is frozen until
        // the overlay goes.
        let again = self.open_on(&interactions)
            || self.adopt_capture(&interactions)
            || (interactions.captured_focus().is_none() && self.settle_scroll(&interactions));
        if again {
            // Dropped before the tree is built again, so the heap never holds
            // both tables.
            drop(interactions);
            return self.collect();
        }
        interactions
    }

    /// Builds, measures and collects the tree's interactions.
    ///
    /// One pass is enough for routing: [`Interactions::capture`] discards
    /// whatever was declared before it, so the table already holds only what a
    /// dialog left reachable. Painting is the case that needs more — see
    /// [`render`](super::Driver::render).
    fn collect(&self) -> Interactions<M> {
        #[cfg(test)]
        tests::count_routing_build();
        self.build(false, Paint::No, &mut false)
    }

    /// Builds and measures the tree and collects its interactions, and paints
    /// it as `paint` says. Returns the interactions and puts in `painted`
    /// whether it painted: returned as a pair, they sat whole in each
    /// caller's frame to be taken apart, under the deepest part of a walk.
    ///
    /// `capturing` is for painting behind a dialog: a widget is told it holds
    /// focus *as it declares*, so a list behind would record a focused row and
    /// keep painting the highlight. Clearing the table afterwards is too late;
    /// a capturing pass ignores those declarations outright.
    fn build(&self, capturing: bool, paint: Paint, painted: &mut bool) -> Interactions<M> {
        let mut out = if capturing {
            Interactions::capturing(self.focus)
        } else {
            Interactions::new(self.focus)
        }
        .scrolled(self.scroll)
        .editing(self.editing_value());
        // Whether this walk paints: see `paints`.
        *painted = self.screen.walk(&mut out, self, paint);
        out
    }

    /// Whether to paint the tree that declared `out`, as `paint` says; said
    /// to the hint bar first when it does.
    ///
    /// The tree routing would build is the one to paint, unless focus has to
    /// settle first (a dialog appearing moves focus into it, and the frame it
    /// opens on must highlight the right option) or a dialog holds input. Only
    /// then is it built again.
    fn paints(&self, out: &Interactions<M>, paint: Paint) -> bool {
        let painted = match paint {
            Paint::No => false,
            Paint::IfSettled => !self.unsettled(out) && out.captured_focus().is_none(),
            Paint::Yes => true,
        };
        if painted {
            // Said before the tree paints, because the hint bar is inside it.
            // The screen supplied those hints and does not know a value is
            // open; this is what lets the bar say so without the screen being
            // told. An open value takes Previous and Next, which walk nothing.
            let walk = match self.editing.is_none() && walks_a_row(out, self.focus) {
                true => Walk::Row,
                false => Walk::Column,
            };
            crate::host::set_value_mode(self.value_mode(out), walk);
        }
        painted
    }

    /// What the focused control is doing, for the hint bar.
    ///
    /// Read from the same walk that painted, so the bar and the control cannot
    /// disagree about which frame they are describing.
    fn value_mode(&self, interactions: &Interactions<M>) -> ValueMode {
        if self.editing.is_some() {
            return ValueMode::Open;
        }
        // Offered only where Confirm would actually open it: a device with a
        // Left/Right pair nudges the value in place and never opens anything,
        // so promising Edit there would name a key that does nothing.
        let openable = focused(interactions, self.focus).is_some_and(|item| {
            matches!(&item.trigger, Trigger::Adjust(adjust) if (adjust.rules.opens)(item).is_some())
        });
        if openable {
            ValueMode::Openable
        } else {
            ValueMode::None
        }
    }

    /// Applies a message and schedules the repaint the screen would otherwise
    /// have to remember.
    ///
    /// One copy for its dozen callers. The repaint is asked for first, so the
    /// update is the tail call and adds no frame under the screen's own:
    /// nothing paints until the update returns, so the order is not seen.
    #[inline(never)]
    fn dispatch(&mut self, message: M) {
        self.forget();
        self.seek_after_change();
        request_update();
        self.screen.update(message);
    }

    /// [`dispatch`](Core::dispatch), with the table that routed `message`
    /// let go first: what the update builds takes the table's room, not the
    /// room above it. Its own call, so the caller holds nothing across it.
    #[inline(never)]
    fn dispatch_routed(&mut self, routed: &mut Interactions<M>, message: M) {
        *routed = Interactions::new(NO_FOCUS);
        self.dispatch(message);
    }

    /// Moves focus, wrapping at both ends, past the `idle` stops (a bit
    /// each). Returns whether anything moved.
    fn move_focus(&mut self, delta: isize, count: usize, idle: u32) -> bool {
        if count == 0 {
            return false;
        }
        let mut next = self.focus;
        for _ in 0..count {
            next = (next as isize + delta).rem_euclid(count as isize) as usize;
            if next >= 32 || idle & (1 << next) == 0 {
                break;
            }
        }
        if next == self.focus {
            return false;
        }
        self.focus = next;
        self.unanchor();
        true
    }

    /// Scrolls when moving the focus could not: see [`scroll::by`].
    fn scroll_by(&mut self, delta: isize, interactions: &Interactions<M>) -> bool {
        let Some(scrolls) = interactions.scrolls() else {
            return false;
        };
        match (scrolls.by)(interactions, self.scroll, delta, Step::Half) {
            Some(next) => {
                self.scroll = next;
                true
            }
            None => false,
        }
    }

    pub(super) fn render(&mut self) {
        crate::host::back_button::painting();
        if !self.screen.is_overlay() {
            Renderer::clear();
        }
        if !self.paint_if_settled() {
            let capturing = self.collect_settled().captured_focus().is_some();
            let table = self.build(capturing, Paint::Yes, &mut false);
            self.anchor_to(&table);
            table.painted_arrivals();
        }
        self.painted = true;
    }
}
