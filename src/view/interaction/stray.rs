//! A tap that nothing claimed, for a view that shows something only then.

use super::Interactions;
use crate::host::stray;

impl<M> Interactions<M> {
    /// Whether the last input was a tap that landed on nothing, and nothing
    /// has happened since: no other tap, key or swipe that did something.
    ///
    /// The runtime notes such a tap only for a screen whose tree asked, with
    /// [`watch_stray_taps`](Interactions::watch_stray_taps), only after the
    /// screen's [`on_background_tap`](crate::Screen::on_background_tap)
    /// declined it, and not while a dialog holds the input. It repaints
    /// then, and again when the next input clears it. A
    /// [`NavigationScreen`](crate::NavigationScreen) shows its hint this way
    /// with [`HintMode::AfterStrayTap`](crate::HintMode::AfterStrayTap).
    pub fn stray_tap(&self) -> bool {
        stray::noted()
    }

    /// Asks the runtime to note a tap that lands on nothing, and repaint, so
    /// this view can answer it through [`stray_tap`](Interactions::stray_tap).
    ///
    /// Asked anew on every walk: a screen whose tree does not ask, one this
    /// screen pushed included, is never repainted for such a tap. Until a
    /// view asks, it costs the app nothing, not even the code that notes it.
    pub fn watch_stray_taps(&mut self) {
        stray::watch();
    }
}
