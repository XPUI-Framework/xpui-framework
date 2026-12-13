//! What the runtime keeps of a paint: how many controls it declared, so a
//! key that only walks them, or leaves, needs no tree built to route it; and
//! under `testing`, what it declared, to hold a screen to the rule at
//! `Screen::body`.

use core::num::NonZeroU16;

use super::{Core, Paint};
use crate::view::Interactions;

impl<M> Core<'_, M> {
    /// **What a screen shows is a function of its state alone**, and its state
    /// changes only in `update` and the lifecycle hooks: so a tree built for
    /// input, with focus, scroll and the open edit where the last paint had
    /// them and no update since, declares what that paint walked.
    ///
    /// Under `testing` what the paint declared is kept until the state may
    /// change, and compared here; a `body` that reads a clock, a global or
    /// anything else outside the screen fails the test that drives it.
    /// Elsewhere nothing is kept and this does nothing.
    pub(super) fn check_kept(&mut self, interactions: &Interactions<M>) {
        #[cfg(any(test, feature = "testing"))]
        if let Some(kept) = self.kept.take()
            && kept.built_for(self.focus, self.scroll, self.editing_value())
        {
            assert!(
                kept == interactions.regions(),
                "the screen's tree changed with no update: `body` must read only the screen's state"
            );
        }
        let _ = interactions;
    }

    /// The screen's state may be about to change: what the last paint
    /// declared, kept under `testing`, no longer stands.
    pub(in crate::screen) fn forget(&mut self) {
        self.painted_focusables = None;
        // Its rows may change too: a lazy stack measures them again.
        crate::layout::lazy_stack::changed();
        #[cfg(any(test, feature = "testing"))]
        {
            self.kept = None;
        }
    }

    /// The open edit's value, as a table records it.
    pub(super) fn editing_value(&self) -> Option<i32> {
        self.editing.as_ref().map(|editing| editing.value)
    }

    /// Builds and paints the tree unless focus has to settle first or a
    /// dialog holds input; returns whether it painted.
    #[cfg(not(any(test, feature = "testing")))]
    pub(super) fn paint_if_settled(&mut self) -> bool {
        let mut painted = false;
        let table = self.build(false, Paint::IfSettled, &mut painted);
        self.keep_count(&table, painted);
        if painted {
            self.anchor_to(&table);
            table.painted_arrivals();
        }
        painted
    }

    /// [`paint_if_settled`](Self::paint_if_settled), keeping what the
    /// paint declared for [`check_kept`](Self::check_kept).
    #[cfg(any(test, feature = "testing"))]
    pub(super) fn paint_if_settled(&mut self) -> bool {
        let mut painted = false;
        let table = self.build(false, Paint::IfSettled, &mut painted);
        self.keep_count(&table, painted);
        if painted {
            self.anchor_to(&table);
            table.painted_arrivals();
            self.kept = Some(table.regions());
        }
        painted
    }

    /// Keeps how many controls a paint declared. Only a paint of the settled
    /// tree with nothing capturing input counts: it is the table
    /// [`collect_settled`](Self::collect_settled) would build next.
    ///
    /// Kept plus one, so none kept is zero; a screen of `u16::MAX` controls or
    /// more keeps none, and every key on it builds. So does one with an idle
    /// stop, which a walk skips and only the tree knows.
    fn keep_count(&mut self, table: &Interactions<M>, painted: bool) {
        let count = u16::try_from(table.focusable_count()).unwrap_or(u16::MAX);
        let walkable = painted && !table.has_idle();
        self.painted_focusables = NonZeroU16::new(count.wrapping_add(1)).filter(|_| walkable);
    }

    /// How many controls the last paint declared, when `kept` is what this
    /// input took of it: the input it routes is the first since that paint,
    /// and nothing that could change the tree has run.
    ///
    /// **What lets a key skip building the tree.** Up and Down walk the
    /// controls and need only how many there are; Back needs to know that
    /// nothing captured input, which a kept count says, since only a paint
    /// with nothing capturing keeps one. Every other input builds, and so
    /// does this one once anything may have changed: a message or lifecycle
    /// hook [`forget`](Self::forget)s the count, and the next input, or a
    /// tree built for one, spends it.
    ///
    /// Under `testing` the tree is still built, uncounted, and held to what
    /// the paint declared, as a routed one is.
    pub(super) fn painted_count(&mut self, kept: Option<NonZeroU16>) -> Option<usize> {
        let count = usize::from(kept?.get()) - 1;
        #[cfg(any(test, feature = "testing"))]
        {
            let table = self.build(false, Paint::No, &mut false);
            self.check_kept(&table);
            assert_eq!(
                table.focusable_count(),
                count,
                "the screen's tree changed with no update: `body` must read only the screen's state"
            );
        }
        Some(count)
    }
}
