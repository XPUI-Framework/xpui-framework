//! What dismissing a view that captured input sends, and whether a tap
//! outside it does.

use super::{Interaction, Interactions};
use crate::geometry::Rect;
use crate::view::{InputMask, Trigger};

impl<M> Interactions<M> {
    /// Says what dismissing the view that just captured input sends.
    ///
    /// The runtime sends it for a Back the screen does not claim, and for a
    /// tap that lands on nothing the capturing view declared. Called after
    /// [`capture`](Interactions::capture), which clears it. Ignored while
    /// nothing has captured.
    pub fn dismiss_with(&mut self, message: M) {
        if self.captured.is_some() {
            self.dismissal = Some(message);
        }
    }

    /// [`dismiss_with`](Interactions::dismiss_with), for Back only: a tap on
    /// nothing the capturing view declared does nothing, as on a popup that
    /// keeps a stray finger from cancelling its work.
    pub(crate) fn dismiss_on_back(&mut self, message: M) {
        self.dismiss_with(message);
        self.back_only = true;
    }

    /// [`capture`](Interactions::capture), but a way back already declared
    /// (the bar's back arrow) stays in reach where it lies clear of
    /// `covered`, the capturing view's area: the arrow is the Back key drawn,
    /// and the Back key still works.
    pub(crate) fn capture_keeping_back(&mut self, preferred_focus: usize, covered: Rect) {
        let mut items = core::mem::take(&mut self.items);
        items.retain(|item| way_back(item) && !item.rect.intersects(covered));
        self.capture(preferred_focus);
        self.items = items;
    }

    /// In a pass that ignores what lies behind a capturing view, keeps a
    /// way back all the same, for one that leaves it in reach
    /// ([`capture_keeping_back`](Interactions::capture_keeping_back)); a
    /// plain [`capture`](Interactions::capture) clears it with the rest. It
    /// takes no focus stop, so the stops after it count as they did.
    pub(super) fn keep_back(&mut self, rect: Rect, mask: InputMask, trigger: Trigger<M>) {
        let item = Interaction {
            rect,
            mask,
            trigger,
        };
        if way_back(&item) {
            self.items.push(item);
        }
    }

    /// Whether the dismissal is for Back only.
    pub(crate) fn back_only(&self) -> bool {
        self.back_only
    }

    /// What dismissing the capturing view sends, if it said.
    pub fn dismissal(&self) -> Option<&M> {
        self.dismissal.as_ref()
    }
}

/// A tap that goes back and takes no focus stop: a bar's back arrow.
fn way_back<M>(item: &Interaction<M>) -> bool {
    matches!(item.trigger, Trigger::Back) && !item.mask.contains(InputMask::FOCUS)
}
