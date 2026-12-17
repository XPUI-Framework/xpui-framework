//! A popup put on the panel before work that blocks, and the one shown
//! before it, which the next papers over.

use alloc::borrow::Cow;

use super::sealed::Bar;
use crate::geometry::{Point, Rect};
use crate::host::{Ink, Renderer, request_update};
use crate::view::Node;
use crate::widgets::Text;

/// A popup [`show`](super::Popup::show) put on the panel, until the screen paints
/// again.
///
/// ```rust
/// # use xpui::Popup;
/// # xpui::testing::install();
/// let mut shown = Popup::new("Downloading").progress(0).show();
/// let refreshed = xpui::testing::refreshes();
/// shown.progress(40);
/// assert_eq!(xpui::testing::refreshes(), refreshed + 1, "each step reaches the panel");
/// shown.hide();
/// ```
#[must_use = "the popup stays only until the screen paints again: keep this while the work runs"]
pub struct ShownPopup<'a, Progress: Bar = ()>(Progress::Kept<'a>);

impl<'a, Progress: Bar> ShownPopup<'a, Progress> {
    /// What [`show`](super::Popup::show) returns, keeping `kept`.
    pub(super) fn new(kept: Progress::Kept<'a>) -> Self {
        Self(kept)
    }

    /// Takes the popup down: the screen paints again, without it, once
    /// `update` returns.
    pub fn hide(self) {}

    /// Says `message` instead, where it is: the popup alone is put up again,
    /// over the one before, and handed to the panel while the work goes on.
    ///
    /// For work that reports how it is going in words, one blocking step
    /// after another. Work that a screen can take one step a frame is better
    /// as the screen's state, read by its body.
    ///
    /// ```rust
    /// # use xpui::Popup;
    /// # xpui::testing::install();
    /// let mut shown = Popup::new("Connecting").show();
    /// shown.message("Downloading");
    /// let said = xpui::testing::drawn_text().into_iter().map(|text| text.2);
    /// assert_eq!(said.collect::<Vec<_>>(), ["Connecting", "Downloading"]);
    /// shown.hide();
    /// ```
    pub fn message(&mut self, message: impl Into<Cow<'a, str>>) {
        Progress::retitle(&mut self.0, Text::new(message).foreground(Ink::White));
    }
}

impl ShownPopup<'_, u32> {
    /// Fills `percent` of the bar: the popup alone is drawn again, where it
    /// is, and handed to the panel, while the work goes on.
    pub fn progress(&mut self, percent: u32) {
        let popup = &mut self.0;
        popup.progress = percent.min(100);
        Node::<()>::render(popup, Point::ORIGIN);
        Renderer::refresh();
    }
}

impl<Progress: Bar> Drop for ShownPopup<'_, Progress> {
    fn drop(&mut self) {
        request_update();
    }
}

/// Papers over the panel of the popup shown last, rim and all, when no
/// paint has come since: the popup drawn next may be narrower.
pub(super) fn clear_last() {
    if let Some(panel) = last::get() {
        Renderer::fill_rect(panel, false);
    }
}

/// Keeps `panel` as the popup shown last, until the next paint.
pub(super) fn keep(panel: Rect) {
    last::set(Some(panel));
}

/// Whether a popup is on the panel: one was shown, and no paint has come
/// since.
pub(crate) fn is_up() -> bool {
    last::get().is_some()
}

/// A paint begins: it draws over every popup shown before it.
pub(crate) fn painting() {
    last::set(None);
}

/// Two atomics on a device, which has one thread and one panel: the panel's
/// corner and its size, each as two 16-bit halves, a size of 0 for none.
/// Load and store only: see `NEEDS_PAINT` in `host::chrome`.
#[cfg(not(all(any(test, feature = "testing"), not(target_os = "none"))))]
mod last {
    use core::sync::atomic::{AtomicU32, Ordering};

    use crate::geometry::Rect;

    static CORNER: AtomicU32 = AtomicU32::new(0);
    static SIZE: AtomicU32 = AtomicU32::new(0);

    /// `high` and `low` in one word, 16 bits each.
    fn pack(high: i32, low: i32) -> u32 {
        (high as u32) << 16 | (low as u32 & 0xffff)
    }

    pub(super) fn get() -> Option<Rect> {
        let size = SIZE.load(Ordering::Relaxed);
        let corner = CORNER.load(Ordering::Relaxed);
        let half = |word: u32, shift: u32| i32::from((word >> shift) as i16);
        (size != 0).then(|| {
            Rect::new(
                half(corner, 16),
                half(corner, 0),
                half(size, 16),
                half(size, 0),
            )
        })
    }

    pub(super) fn set(panel: Option<Rect>) {
        let panel = panel.unwrap_or(Rect::new(0, 0, 0, 0));
        CORNER.store(pack(panel.x(), panel.y()), Ordering::Relaxed);
        SIZE.store(pack(panel.width(), panel.height()), Ordering::Relaxed);
    }
}

/// **Thread-local under test**, as the value mode is: a test binary runs its
/// cases on parallel threads that share every static.
#[cfg(all(any(test, feature = "testing"), not(target_os = "none")))]
mod last {
    use core::cell::Cell;

    use crate::geometry::Rect;

    thread_local! {
        static LAST: Cell<Option<Rect>> = const { Cell::new(None) };
    }

    pub(super) fn get() -> Option<Rect> {
        LAST.with(Cell::get)
    }

    pub(super) fn set(panel: Option<Rect>) {
        LAST.with(|last| last.set(panel));
    }
}
