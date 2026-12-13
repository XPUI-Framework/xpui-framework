//! Telling the screens a push hides, and a pop shows again.

use super::App;

impl App {
    /// The screens on show: the top one, and every one beneath it down to the
    /// first that is not an overlay.
    fn showing(&self) -> core::ops::Range<usize> {
        let bottom = self
            .stack
            .iter()
            .rposition(|screen| !screen.is_overlay())
            .unwrap_or(0);
        bottom..self.stack.len()
    }

    /// Before `pushing` goes on: covers what shows, top first, unless it is
    /// an overlay, which hides nothing.
    pub(super) fn cover_for(&mut self, pushing_overlay: bool) {
        if !pushing_overlay {
            self.tell_showing(true);
        }
    }

    /// After screens came off and were dropped: uncovers what shows again,
    /// bottom first, unless all were overlays, which hid nothing. Going home
    /// pops many and calls this once, so the screens between are never woken
    /// to be dropped; a replacement goes where the finished screen was, and
    /// calls neither.
    pub(super) fn uncover_after(&mut self, popped_overlay: bool) {
        if !popped_overlay {
            self.tell_showing(false);
        }
    }

    /// Covers what shows, top first, or uncovers it, bottom first. Kept out
    /// of line: it is linked into every app, and called from three places.
    #[inline(never)]
    fn tell_showing(&mut self, covering: bool) {
        let showing = self.showing();
        let shown = &mut self.stack[showing];
        if covering {
            shown.iter_mut().rev().for_each(|screen| screen.on_cover());
        } else {
            shown.iter_mut().for_each(|screen| screen.on_uncover());
        }
    }
}
