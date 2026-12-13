//! The scroll view's side of a walk: the offset it applies, and the viewport
//! it publishes for the runtime to scroll.

use core::num::NonZeroU16;

use super::Interactions;
use crate::geometry::Rect;
use crate::screen::Scrolls;

/// A scroll view's band, how tall its content is, and which focus stops it
/// holds: the controls the runtime may scroll to show.
#[derive(Copy, Clone, PartialEq, Debug)]
pub(crate) struct Viewport {
    rect: Rect,
    content_height: i32,
    /// The first focus stop inside, as the walk counted it on the way in.
    first: u16,
    /// One past the last focus stop inside, plus one, as the walk counted it
    /// on the way out; [`OPEN`] until then, which counts every stop as
    /// inside, as a scroll view that never says where it ends did before.
    /// Non-zero, so the viewport is no larger for it.
    end: NonZeroU16,
}

/// The end of a viewport nothing has closed.
const OPEN: NonZeroU16 = NonZeroU16::MAX;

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
        self.viewport = Some(Viewport {
            rect: viewport,
            content_height,
            first: u16::try_from(self.focusable).unwrap_or(u16::MAX),
            end: OPEN,
        });
        self.scrolls = Some(Scrolls::new());
    }

    /// Ends the scroll view published at `viewport`: the focus stops declared
    /// since are the ones inside it. Another scroll view's, published inside
    /// this one, is left as it is.
    pub(crate) fn close_viewport(&mut self, viewport: Rect) {
        let past = u16::try_from(self.focusable).unwrap_or(u16::MAX);
        if let Some(open) = self.viewport.as_mut()
            && open.rect == viewport
            && let Some(end) = past.checked_add(1).and_then(NonZeroU16::new)
        {
            open.end = end;
        }
    }

    /// Whether the focus stop at `focus` is inside the scroll view, so that
    /// scrolling can show it. One outside, in a footer, a bar or a tab bar,
    /// stays where it is however far the content scrolls.
    pub(crate) fn scrolls_with(&self, focus: usize) -> bool {
        self.viewport.is_some_and(|viewport| {
            viewport.end == OPEN
                || (usize::from(viewport.first)..usize::from(viewport.end.get() - 1))
                    .contains(&focus)
        })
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
            .map(|viewport| (viewport.rect, viewport.content_height))
    }

    /// Rect of the focusable interaction at `focus`, in tree order.
    ///
    /// The runtime scrolls to bring this into view.
    pub fn focused_rect(&self, focus: usize) -> Option<Rect> {
        self.focusables()
            .find(|&(index, _)| index == focus)
            .map(|(_, item)| item.rect)
    }
}
