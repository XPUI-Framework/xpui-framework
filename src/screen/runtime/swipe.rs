//! A vertical swipe the screen did not claim: a paging view's, else a page
//! of a scroll view, or the focus moved by one control on a screen with
//! nothing that scrolls.

#[cfg(all(test, feature = "touch"))]
mod tests;

use super::{Core, Step};
use crate::host::{Input, request_update};
use crate::screen::routing::swiped;
use crate::view::{InputMask, Interactions, NO_FOCUS};

impl<M: Clone> Core<'_, M> {
    /// A vertical swipe `delta` controls on, which the screen did not claim.
    ///
    /// A view that pages and declares `claim` takes it first; what it sends
    /// is returned, to dispatch once the table is gone: one tree for both.
    /// **In a scroll view it turns a page**: the content moves by the view
    /// less a list row (see [`Step::Page`]), and stops at either end; content
    /// that fits does not move, and nothing repaints. Focus follows the page,
    /// never the other way: on a board with keys it lands on the first
    /// control wholly in sight in the direction of travel, or, with none in
    /// sight, goes until a key brings it back; on a board without keys it
    /// goes. Left on a control the page scrolled away, it would scroll the
    /// page straight back. Elsewhere, and while a dialog holds input, focus
    /// moves by one control.
    ///
    /// Out of line, so the tables it builds are gone before the frame goes on.
    #[inline(never)]
    pub(super) fn swiped_by(&mut self, delta: isize, claim: InputMask) -> Option<M> {
        let interactions = self.collect_settled();
        if let Some(held) = swiped(&interactions, claim) {
            return held;
        }
        let count = interactions.focusable_count();
        let idle = interactions.idle_stops();
        if interactions.captured_focus().is_none()
            && let Some(scrolls) = interactions.scrolls()
        {
            let next = (scrolls.by)(&interactions, self.scroll, delta, Step::Page)?;
            // Dropped before the tree is built again at the new offset, so
            // the heap never holds both tables.
            drop(interactions);
            self.scroll = next;
            request_update();
            // Walked with no focus: where it lands does not depend on where
            // it was, and a lazy list would place the row the page left by
            // measuring every row between it and those in sight.
            let left = core::mem::replace(&mut self.focus, NO_FOCUS);
            let landed = match Input::has_keys() {
                true => landing(&self.collect(), delta > 0),
                false => None,
            };
            self.focus = left;
            let focus = landed.unwrap_or(NO_FOCUS);
            if focus != self.focus {
                self.focus = focus;
                self.unanchor();
            }
            return None;
        }
        drop(interactions);
        // A device without keys shows no focus. A swipe that moves the
        // selection brings it in, on the first control going forward and the
        // last going back; one that moves the content leaves it out.
        if self.focus == NO_FOCUS {
            if Input::swipe_moves_selection() && count > 0 {
                self.focus = if delta > 0 { 0 } else { count - 1 };
                request_update();
            }
            return None;
        }
        if self.move_focus(delta, count, idle) {
            request_update();
        }
        None
    }
}

/// The control a page lands focus on, in a table walked at the new offset:
/// going `forward`, the first in the focus order that the scroll would leave
/// where it is and that lies in the view, the topmost wholly in sight; going
/// back, the last, the bottommost. `None` when no control is wholly in sight.
///
/// The control in sight nearest the edge the content came in from: the one
/// beside the row or line the page kept from before, so the eye that follows
/// the seam finds the ring there, and the next key goes on the way the swipe
/// went. Asked of the scroll itself, through [`Scrolls`](super::Scrolls), so
/// what counts as in sight is what the scroll would not move to show: a
/// control and its ring's reach, the first control only at the very top and
/// the last only at the very bottom.
fn landing<M>(interactions: &Interactions<M>, forward: bool) -> Option<usize> {
    let scrolls = interactions.scrolls()?;
    let (viewport, _) = interactions.viewport()?;
    let scroll = interactions.scroll();
    let mut landed = None;
    // A control outside the view stays put however far it scrolls, as one in
    // a bar does: never in sight of the page.
    for (index, item) in interactions.focusables() {
        if item.rect.intersects(viewport) && (scrolls.settle)(interactions, index, scroll).is_none()
        {
            landed = Some(index);
            if forward {
                break;
            }
        }
    }
    landed
}
