//! The way back: an arrow and the screen's title, as one target.

use alloc::string::String;

use super::bar_height;
use crate::geometry::{Point, Rect, Size};
use crate::layout::touch_area;
use crate::view::{InputMask, Interactions, Trigger, View};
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
    label: BackLabel,
    message: Option<M>,
}

impl<M> BackButton<M> {
    /// The way back, titled `title`.
    pub fn new(title: impl Into<String>) -> Self {
        BackButton {
            label: BackLabel::new(title),
            message: None,
        }
    }

    /// Sends `message` when tapped, rather than acting as the Back key.
    pub fn on_tap(mut self, message: M) -> Self {
        self.message = Some(message);
        self
    }
}

impl<M: Clone> View<M> for BackButton<M> {
    fn measure(&mut self, available: Size) {
        self.label.measure(available.width);
    }

    fn size(&self) -> Size {
        self.label.measured
    }

    fn render(&self, origin: Point) {
        crate::describe!("button", Rect { origin, size: self.label.measured }, self.label.title.as_str(),
            "role" => "back");
        self.label.render(origin);
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let trigger = match &self.message {
            Some(message) => Trigger::Message(message.clone()),
            None => Trigger::Back,
        };
        out.declare(self.label.area(origin), InputMask::TAP, trigger);
    }
}

/// Between the arrow and the title.
const GAP: i32 = 8;

/// What a [`BackButton`] draws, apart from what it sends: kept free of the
/// message type so every screen's bar shares one copy of the code.
struct BackLabel {
    arrow: BackArrow,
    title: Text,
    measured: Size,
}

impl BackLabel {
    fn new(title: impl Into<String>) -> Self {
        BackLabel {
            arrow: BackArrow::new(),
            title: Text::new(title).bold(),
            measured: Size::ZERO,
        }
    }

    /// Bar-high, and no wider than `width`.
    fn measure(&mut self, width: i32) {
        let height = bar_height();
        View::<()>::measure(&mut self.arrow, Size::new(width, height));
        let arrow = View::<()>::size(&self.arrow).width;
        let room = Size::new((width - arrow - GAP).max(0), height);
        View::<()>::measure(&mut self.title, room);
        let title = View::<()>::size(&self.title).width;
        self.measured = Size::new(arrow + GAP + title, height);
    }

    fn render(&self, origin: Point) {
        let arrow = View::<()>::size(&self.arrow);
        let title = View::<()>::size(&self.title);
        let middle = |height: i32| (self.measured.height - height) / 2;
        View::<()>::render(&self.arrow, origin.offset(0, middle(arrow.height)));
        View::<()>::render(
            &self.title,
            origin.offset(arrow.width + GAP, middle(title.height)),
        );
    }

    /// Where a finger reaches it, placed at `origin`.
    fn area(&self, origin: Point) -> Rect {
        touch_area(Rect {
            origin,
            size: self.measured,
        })
    }
}
