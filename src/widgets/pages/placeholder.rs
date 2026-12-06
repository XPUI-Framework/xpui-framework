//! What a screen shows when it has nothing to show yet, or nothing at all.

use alloc::string::String;

use crate::geometry::{Point, Size};
use crate::host::{Font, IconRef};
use crate::layout::UNBOUNDED;
use crate::view::{Interactions, View};
use crate::widgets::{Icon, PushButton, Text, TextAlignment};

/// Between the parts of a placeholder.
const GAP: i32 = 12;

/// The empty state: an icon, a bold title, a message saying why, and the one
/// thing to do about it. "No Books", "Copy books to the card to read them
/// here.", Open Files.
///
/// It fills the space it is offered and centres itself in it; the message
/// wraps, centred.
///
/// ```rust
/// # use xpui::{ContentUnavailable, PushButton};
/// # xpui::testing::install();
/// # #[derive(Clone)] enum Msg { Files }
/// # let _: ContentUnavailable<Msg> =
/// ContentUnavailable::new("No Books", "Copy books to the card to read them here.")
///     .action(PushButton::new("Open Files", Msg::Files))
/// # ;
/// ```
pub struct ContentUnavailable<M> {
    icon: Option<Icon>,
    title: Text,
    description: Option<Text>,
    action: Option<PushButton<M>>,
    measured: Size,
}

impl<M: Clone> ContentUnavailable<M> {
    /// An empty state titled `title`, saying `message` under it: wrapped,
    /// centred, and left out when empty.
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> Self {
        let message: String = message.into();
        let description = (!message.is_empty()).then(|| {
            Text::new(message)
                .wrap()
                .multiline_alignment(TextAlignment::Center)
        });
        ContentUnavailable {
            icon: None,
            title: Text::new(title).font(Font::ui().bold()),
            description,
            action: None,
            measured: Size::ZERO,
        }
    }

    /// `icon` above the title.
    pub fn icon(mut self, icon: impl Into<IconRef>) -> Self {
        self.icon = Some(Icon::new(icon));
        self
    }

    /// The one thing to do about it, under the rest.
    pub fn action(mut self, button: PushButton<M>) -> Self {
        self.action = Some(button);
        self
    }
}

impl<M: Clone + 'static> ContentUnavailable<M> {
    fn parts(&self) -> [Option<&dyn View<M>>; 4] {
        [
            self.icon.as_ref().map(|v| v as &dyn View<M>),
            Some(&self.title as &dyn View<M>),
            self.description.as_ref().map(|v| v as &dyn View<M>),
            self.action.as_ref().map(|v| v as &dyn View<M>),
        ]
    }

    /// Each part's top-left corner, centred in a placeholder at `origin`.
    fn places(&self, origin: Point) -> [Point; 4] {
        let parts = self.parts();
        let total: i32 = parts
            .iter()
            .flatten()
            .map(|p| p.size().height + GAP)
            .sum::<i32>()
            - GAP;
        let mut y = origin.y + (self.measured.height - total.max(0)) / 2;
        let mut places = [origin; 4];
        for (place, part) in places.iter_mut().zip(parts) {
            if let Some(part) = part {
                let size = part.size();
                *place = Point::new(origin.x + (self.measured.width - size.width) / 2, y);
                y += size.height + GAP;
            }
        }
        places
    }
}

impl<M: Clone + 'static> View<M> for ContentUnavailable<M> {
    fn measure(&mut self, available: Size) {
        let room = Size::new(available.width.max(0), UNBOUNDED);
        if let Some(icon) = self.icon.as_mut() {
            View::<M>::measure(icon, room);
        }
        View::<M>::measure(&mut self.title, room);
        if let Some(text) = self.description.as_mut() {
            View::<M>::measure(text, room);
        }
        if let Some(button) = self.action.as_mut() {
            button.measure(room);
        }
        let total: i32 = self
            .parts()
            .iter()
            .flatten()
            .map(|p| p.size().height + GAP)
            .sum::<i32>()
            - GAP;
        let height = if available.height >= UNBOUNDED {
            total
        } else {
            available.height.max(total)
        };
        self.measured = Size::new(available.width.max(0), height.max(0));
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn is_flexible(&self) -> bool {
        true
    }

    fn render(&self, origin: Point) {
        crate::describe!(
            "empty",
            crate::Rect {
                origin,
                size: self.measured
            },
            self.title.as_str()
        );
        for (part, place) in self.parts().into_iter().zip(self.places(origin)) {
            if let Some(part) = part {
                part.render(place);
            }
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let place = self.places(origin)[3];
        if let Some(button) = self.action.as_mut() {
            button.interactions(place, out);
        }
    }
}

/// A message centred in the space it is offered, while something slow runs:
/// "Making a puzzle…". Shown with [`App::splash`](crate::App::splash) before
/// the first screen exists.
///
/// ```rust
/// # use xpui::LoadingView;
/// # xpui::testing::install();
/// LoadingView::new("Making a puzzle…");
/// ```
pub struct LoadingView {
    text: Text,
    measured: Size,
}

impl LoadingView {
    /// A loading view saying `message`.
    pub fn new(message: impl Into<String>) -> Self {
        let text = Text::new(message)
            .wrap()
            .multiline_alignment(TextAlignment::Center);
        LoadingView {
            text,
            measured: Size::ZERO,
        }
    }
}

impl<M> View<M> for LoadingView {
    fn measure(&mut self, available: Size) {
        View::<M>::measure(&mut self.text, Size::new(available.width, UNBOUNDED));
        let text = View::<M>::size(&self.text);
        let height = if available.height >= UNBOUNDED {
            text.height
        } else {
            available.height.max(text.height)
        };
        self.measured = Size::new(available.width.max(0), height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn is_flexible(&self) -> bool {
        true
    }

    fn render(&self, origin: Point) {
        crate::describe!("empty", crate::Rect { origin, size: self.measured }, self.text.as_str(), "loading" => "yes");
        let text = View::<M>::size(&self.text);
        let at = origin.offset(
            (self.measured.width - text.width) / 2,
            (self.measured.height - text.height) / 2,
        );
        View::<M>::render(&self.text, at);
    }
}
