//! The scroll view's side of a walk: the offset it applies, and the viewport
//! it publishes for the runtime to scroll.

use super::{InputMask, Interactions};
use crate::geometry::Rect;
use crate::screen::Scrolls;

impl<M> Interactions<M> {
    /// Starts the walk with a scroll offset the scroll view should apply.
    pub fn scrolled(mut self, offset: i32) -> Self {
        self.scroll = offset;
        self
    }

    /// The offset a scroll view should apply to its content.
    pub fn scroll(&self) -> i32 {
        self.scroll
    }

    /// Published by a scroll view: the visible band, and how tall its content
    /// is.
    ///
    /// Until a scroll view calls this, [`viewport`](Interactions::viewport)
    /// answers `None`: nothing on this screen scrolls.
    pub fn set_viewport(&mut self, viewport: Rect, content_height: i32) {
        self.viewport = Some((viewport, content_height));
        self.scrolls = Some(Scrolls::new());
    }

    /// How the runtime scrolls this tree, if a scroll view published a
    /// viewport.
    pub(crate) fn scrolls(&self) -> Option<Scrolls<M>> {
        self.scrolls
    }

    /// The scrolling viewport and its content height, if a scroll view
    /// published one.
    pub fn viewport(&self) -> Option<(Rect, i32)> {
        self.viewport
    }

    /// Rect of the focusable interaction at `focus`, in tree order.
    ///
    /// The runtime scrolls to bring this into view.
    pub fn focused_rect(&self, focus: usize) -> Option<Rect> {
        self.items
            .iter()
            .filter(|item| item.mask.contains(InputMask::FOCUS))
            .nth(focus)
            .map(|item| item.rect)
    }
}
