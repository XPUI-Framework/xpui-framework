//! A press held past the threshold, for a tree that answers one.

use super::Interactions;
use crate::screen::Holds;

impl<M> Interactions<M> {
    /// Says this tree has a region that answers a long press, so the runtime
    /// times a held finger.
    ///
    /// [`declare`](Interactions::declare) calls it for a mask with
    /// [`InputMask::LONG_PRESS`](crate::InputMask::LONG_PRESS), so no view
    /// has to; a tree that declares none carries none of the timing, and a
    /// long press on it is a tap.
    pub(crate) fn watch_long_presses(&mut self) {
        self.holds = Some(Holds::new());
    }

    /// [`watch_long_presses`](Interactions::watch_long_presses), with the
    /// timing a view already holds.
    pub(crate) fn watch_holds(&mut self, holds: Holds<M>) {
        self.holds = Some(holds);
    }

    /// How the runtime times a hold on this tree, if it watches for a long
    /// press.
    pub(crate) fn holds(&self) -> Option<Holds<M>> {
        self.holds
    }
}
