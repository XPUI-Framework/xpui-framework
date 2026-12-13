//! What a screen shows when it has nothing to show yet, or nothing at all.

use alloc::borrow::Cow;
use alloc::boxed::Box;

use crate::host::{Font, IconRef};
use crate::layout::{Alignment, Description, Fill, INFINITY, Modifiers, NATURAL, VStack};
use crate::view::{AnyView, Node, View};
use crate::widgets::{Button, Icon, Text, TextAlignment};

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
/// # use xpui::{ContentUnavailable, Button};
/// # xpui::testing::install();
/// # #[derive(Clone)] enum Msg { Files }
/// # let _: ContentUnavailable<Msg> =
/// ContentUnavailable::new("No Books", "Copy books to the card to read them here.")
///     .action(Button::new("Open Files", Msg::Files))
/// # ;
/// ```
pub struct ContentUnavailable<'a, M> {
    /// Boxed, so a placeholder without an icon never links the host's icons.
    icon: Option<Box<dyn Node<M> + 'a>>,
    title: Text<'a>,
    description: Option<Text<'a>>,
    action: Option<AnyView<'a, M>>,
}

impl<'a, M: Clone> ContentUnavailable<'a, M> {
    /// An empty state titled `title`, saying `message` under it: wrapped,
    /// centred, and left out when empty.
    pub fn new(title: impl Into<Cow<'a, str>>, message: impl Into<Cow<'a, str>>) -> Self {
        let message = message.into();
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
        }
    }

    /// `icon` above the title.
    pub fn icon(mut self, icon: impl Into<IconRef>) -> Self {
        self.icon = Some(Box::new(Icon::new(icon)));
        self
    }

    /// The one thing to do about it, under the rest.
    pub fn action(mut self, button: Button<'a, M>) -> Self
    where
        M: Clone + 'static,
    {
        self.action = Some(button.boxed());
        self
    }
}

impl<'a, M: Clone + 'static> View<M> for ContentUnavailable<'a, M> {
    /// The parts stacked `GAP` apart and centred across the stack, the stack
    /// centred in all the room.
    fn body(self) -> impl View<M> {
        let report = Description::new("empty", self.title.as_str());
        let parts = VStack::new(GAP)
            .align(Alignment::Center)
            .push(self.icon)
            .push(self.title)
            .push(self.description)
            .push(self.action);
        parts
            .frame(NATURAL.max_width(INFINITY).max_height(INFINITY))
            .describe(report)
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
pub struct LoadingView<'a> {
    text: Text<'a>,
}

impl<'a> LoadingView<'a> {
    /// A loading view saying `message`.
    pub fn new(message: impl Into<Cow<'a, str>>) -> Self {
        let text = Text::new(message)
            .wrap()
            .multiline_alignment(TextAlignment::Center);
        LoadingView { text }
    }
}

impl<M> View<M> for LoadingView<'_> {
    /// The message centred in all the room it is given.
    fn body(self) -> impl View<M> {
        let report = Description::new("empty", self.text.as_str()).state("loading", "yes");
        // The splash's fill: the frame's layout without its whole rule, so
        // an app showing only a splash and fixed frames links none of it.
        Fill::new(View::lower(self.text, crate::view::engine::Seal))
            .flexible()
            .describe(report)
    }
}
