//! The way back: an arrow and the screen's title, as one target.

use alloc::string::String;

use super::bar_height;
use crate::layout::{Modifiers, Report};
use crate::view::{Either, Element, View};
use crate::widgets::{BackArrow, Text};

/// The arrow back and a bold title, as one tap target as tall as the bar.
///
/// A tap acts as the Back key: the screen is finished, or the dialog that is
/// up is dismissed, and the screen sends nothing.
/// [`on_tap`](BackButton::on_tap) sends a message instead. It is for a
/// finger: a key already has Back, so it adds no focus stop.
///
/// A pushed [`NavigationScreen`](crate::NavigationScreen) leads its bar with
/// one; a screen rarely builds its own.
///
/// ```rust
/// # use xpui::BackButton;
/// # xpui::testing::install();
/// let back: BackButton<()> = BackButton::new("Shelf 3");
/// ```
pub struct BackButton<M> {
    title: String,
    message: Option<M>,
}

impl<M> BackButton<M> {
    /// The way back, titled `title`.
    pub fn new(title: impl Into<String>) -> Self {
        BackButton {
            title: title.into(),
            message: None,
        }
    }

    /// Sends `message` when tapped, rather than acting as the Back key.
    pub fn on_tap(mut self, message: M) -> Self {
        self.message = Some(message);
        self
    }
}

/// Between the arrow and the title.
const GAP: i32 = 8;

impl<M: Clone + 'static> View for BackButton<M> {
    type Message = M;

    /// Bar-high: the arrow, then the title in what the arrow leaves, each
    /// centred on the bar's height on its own.
    fn body(self) -> impl Element<M> {
        let height = bar_height();
        let report = Report::new("button", &self.title).state("role", "back");
        let label = crate::hstack![GAP;
            BackArrow::new().frame(0, height),
            Text::new(self.title).bold().frame(0, height).flexible(),
        ];
        match self.message {
            Some(message) => Either::First(label.on_touch(message)),
            None => Either::Second(label.on_touch_back()),
        }
        .report(report)
    }
}
