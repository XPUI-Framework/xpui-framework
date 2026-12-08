//! What the runtime keeps of a paint under `testing`, to hold a screen to
//! the rule at `Screen::body`; elsewhere it keeps nothing.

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
        self.build(false, Paint::IfSettled).1
    }

    /// [`paint_if_settled`](Self::paint_if_settled), keeping what the
    /// paint declared for [`check_kept`](Self::check_kept).
    #[cfg(any(test, feature = "testing"))]
    pub(super) fn paint_if_settled(&mut self) -> bool {
        let (table, painted) = self.build(false, Paint::IfSettled);
        if painted {
            self.kept = Some(table.regions());
        }
        painted
    }
}
