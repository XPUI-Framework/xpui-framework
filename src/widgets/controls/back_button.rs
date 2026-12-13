//! The way back: an arrow and the screen's title, as one target.

use alloc::borrow::Cow;

use super::bar_height;
use crate::layout::{Description, Modifiers, NATURAL, tap_only};
use crate::view::{Either, View};
use crate::widgets::{BackArrow, Text};

/// The arrow back and a bold title, as one tap target as tall as the bar.
///
/// A tap acts as the Back key: the screen is finished, or the dialog that is
/// up is dismissed, and the screen sends nothing.
/// [`on_tap`](BackButton::on_tap) sends a message instead. It is for a
/// finger: a key already has Back, so it adds no focus stop on any board.
///
/// A pushed [`NavigationScreen`](crate::NavigationScreen) leads its bar with
/// one; a screen rarely builds its own.
///
/// ```rust
/// # use xpui::BackButton;
/// # xpui::testing::install();
/// let back: BackButton<()> = BackButton::new("Shelf 3");
/// ```
pub struct BackButton<'a, M> {
    title: Cow<'a, str>,
    message: Option<M>,
}

impl<'a, M> BackButton<'a, M> {
    /// The way back, titled `title`.
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        BackButton {
            title: title.into(),
            message: None,
        }
    }

    /// Sends `message` when tapped, rather than acting as the Back key.
    ///
    /// Still no focus stop: the keys reach it through Back, which sends what
    /// the screen's [`on_key`](crate::Screen::on_key) gives for
    /// [`Key::Back`](crate::Key::Back), so a screen that wants the two
    /// alike gives it `message` there.
    pub fn on_tap(mut self, message: M) -> Self {
        self.message = Some(message);
        self
    }
}

/// Between the arrow and the title.
const GAP: i32 = 8;

impl<M: Clone + 'static> View<M> for BackButton<'_, M> {
    /// Bar-high: the arrow, then the title in what the arrow leaves, each
    /// centred on the bar's height on its own.
    fn body(self) -> impl View<M> {
        let height = bar_height();
        let report = Description::new("button", &self.title).state("role", "back");
        let label = crate::hstack![GAP;
            BackArrow::new().frame(NATURAL.height(height)),
            Text::new(self.title).bold().frame(NATURAL.height(height)).flexible(),
        ];
        match self.message {
            Some(message) => Either::First(tap_only(label, message)),
            None => Either::Second(label.on_touch_back()),
        }
        .describe(report)
    }
}
