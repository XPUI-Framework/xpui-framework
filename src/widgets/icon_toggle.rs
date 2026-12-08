//! An icon that both shows and flips a boolean.

use crate::host::{IconRef, Theme, ThemeMetric};
use crate::layout::{Modifiers, Report};
use crate::view::{Either, Element, View};
use crate::widgets::Icon;

/// An icon whose fill shows a boolean, and whose tap flips it.
///
/// Solid means on, outline means off. The glyph keeps its natural size, but
/// the *control* reserves the theme's minimum touch target, so two sitting
/// side by side each own a full finger's worth of space.
///
/// Touch only: it deliberately stays out of the button focus order. A panel
/// meant for a finger should not grow focus stops that Up/Down has to walk
/// past. Give the screen an [`on_key`](crate::Screen::on_key) mapping if the
/// same action should also be reachable by button.
///
/// ```rust
/// # use xpui::{IconRef, IconToggle};
/// # /// What a backend publishes; the framework only ever sees the number.
/// # #[derive(Copy, Clone)]
/// # enum Glyph { Sun }
/// # impl From<Glyph> for IconRef {
/// #     fn from(glyph: Glyph) -> IconRef { IconRef::new(glyph as u16) }
/// # }
/// # #[derive(Clone, Copy)]
/// # enum Msg { Light(bool) }
/// # xpui::testing::install();
/// # let light_on = true;
/// IconToggle::new(Glyph::Sun, light_on).on_change(Msg::Light);
/// ```
pub struct IconToggle<M> {
    icon: Icon,
    on: bool,
    /// Set by [`on_change`](IconToggle::on_change); absent leaves the icon
    /// display-only, so it still draws.
    message: Option<M>,
}

impl<M: Clone> IconToggle<M> {
    /// An icon standing for `on`, drawn solid when true.
    pub fn new(icon: impl Into<IconRef>, on: bool) -> Self {
        IconToggle {
            icon: Icon::new(icon).filled(on),
            on,
            message: None,
        }
    }

    /// Sends `make(next_state)` when tapped.
    ///
    /// The framework flips the value, so the screen never writes
    /// `!self.something`.
    pub fn on_change(mut self, make: fn(bool) -> M) -> Self {
        self.message = Some(make(!self.on));
        self
    }
}

impl<M: Clone + 'static> View for IconToggle<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        // The whole control takes the touch, not just the glyph: the frame is
        // the theme's minimum, so a tap needs no growing.
        let target = Theme::metric(ThemeMetric::MinTouchSize);
        let control = Modifiers::<M>::frame(self.icon, target, target);
        let state = if self.on { "on" } else { "off" };
        let control = match self.message {
            Some(message) => Either::First(control.on_touch(message)),
            None => Either::Second(control),
        };
        control.report(Report::new("toggle", "").state("state", state))
    }
}
