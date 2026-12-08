//! What a screen shows when it has nothing to show yet, or nothing at all.

use alloc::boxed::Box;
use alloc::string::String;

use crate::geometry::Insets;
use crate::host::{Font, IconRef};
use crate::layout::{Modifiers, Report, VStack};
use crate::view::{AnyElement, Element, Node, View, ViewExt};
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
pub struct ContentUnavailable<'a, M> {
    /// Boxed, so a placeholder without an icon never links the host's icons.
    icon: Option<Box<dyn Node<M> + 'a>>,
    title: Text,
    description: Option<Text>,
    action: Option<AnyElement<'a, M>>,
}

impl<'a, M: Clone> ContentUnavailable<'a, M> {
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
        }
    }

    /// `icon` above the title.
    pub fn icon(mut self, icon: impl Into<IconRef>) -> Self {
        self.icon = Some(Box::new(Icon::new(icon)));
        self
    }

    /// The one thing to do about it, under the rest.
    pub fn action(mut self, button: PushButton<'a, M>) -> Self
    where
        M: Clone + 'static,
    {
        self.action = Some(button.boxed());
        self
    }
}

impl<'a, M: Clone + 'static> View for ContentUnavailable<'a, M> {
    type Message = M;

    /// The parts stacked `GAP` apart, each centred across all the room, the
    /// stack centred in it.
    fn body(self) -> impl Element<M> {
        let report = Report::new("empty", self.title.as_str());
        VStack::new(GAP)
            .push_some(self.icon.map(|icon| icon.padding_centred(Insets::ZERO)))
            .push(self.title.padding_centred(Insets::ZERO))
            .push_some(
                self.description
                    .map(|text| text.padding_centred(Insets::ZERO)),
            )
            .push_some(
                self.action
                    .map(|button| button.padding_centred(Insets::ZERO)),
            )
            .frame_fill()
            .flexible()
            .report(report)
    }
}

/// A message centred in the space it is offered, while something slow runs:
/// "Making a puzzle…". Shown with [`App::splash`](crate::App::splash) before
/// the first screen exists.
///
/// ```rust
/// # use xpui::LoadingView;
/// # xpui::testing::install();
/// LoadingView::<()>::new("Making a puzzle…");
/// ```
pub struct LoadingView<M> {
    text: Text,
    message: core::marker::PhantomData<fn() -> M>,
}

impl<M> LoadingView<M> {
    /// A loading view saying `message`.
    pub fn new(message: impl Into<String>) -> Self {
        let text = Text::new(message)
            .wrap()
            .multiline_alignment(TextAlignment::Center);
        LoadingView {
            text,
            message: core::marker::PhantomData,
        }
    }
}

impl<M> View for LoadingView<M> {
    type Message = M;

    /// The message centred in all the room it is given.
    fn body(self) -> impl Element<M> {
        let report = Report::new("empty", self.text.as_str()).state("loading", "yes");
        self.text.frame_fill().flexible().report(report)
    }
}
