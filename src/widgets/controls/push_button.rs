//! A capsule button.

use alloc::borrow::Cow;

use super::bar_height;
use crate::geometry::Insets;
use crate::host::{Ink, Shape};
use crate::layout::{Description, Modifiers, NATURAL, Paint};
use crate::view::{AnyView, View};
use crate::widgets::Text;

/// How a [`Button`] is drawn.
///
/// ```rust
/// # use xpui::{Button, ButtonStyle, HStack, hstack};
/// # #[derive(Clone)]
/// # enum Msg { Skip, Save }
/// # xpui::testing::install();
/// let _: HStack<Msg> = hstack![8;
///     Button::new("Skip", Msg::Skip).style(ButtonStyle::Plain),
///     Button::new("Save", Msg::Save).style(ButtonStyle::Prominent),
/// ];
/// assert_eq!(ButtonStyle::default(), ButtonStyle::Bordered);
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Its label alone: for a secondary action set among others.
    Plain,
    /// A 2-pixel capsule outline: every action but the one next step.
    #[default]
    Bordered,
    /// A solid capsule with light text: the screen's one next step.
    Prominent,
}

/// What a button shows.
enum Content<'a, M> {
    Title(Text<'a>),
    Label(AnyView<'a, M>),
}

/// A button: a label in a capsule as tall as the screen's bar, that sends a
/// message when tapped or confirmed.
///
/// [`ButtonStyle::Bordered`] unless told otherwise; the screen standards ask
/// for one [`Prominent`](ButtonStyle::Prominent) button per screen, for its
/// next step. It joins the focus order, and is marked while it holds focus.
/// Its tap target is at least the theme's minimum touch size.
///
/// SwiftUI's `Button`; the hardware keys are [`Key`](crate::Key).
///
/// ```rust
/// # use xpui::{ButtonStyle, Button};
/// # #[derive(Clone)]
/// # enum Msg { NewShelf, Help }
/// # xpui::testing::install();
/// Button::new("New Shelf", Msg::NewShelf).style(ButtonStyle::Prominent);
/// Button::new("How to Play", Msg::Help);
/// ```
pub struct Button<'a, M> {
    content: Content<'a, M>,
    message: M,
    style: ButtonStyle,
}

impl<'a, M> Button<'a, M> {
    /// A button titled `title` that sends `message`.
    pub fn new(title: impl Into<Cow<'a, str>>, message: M) -> Self {
        Button {
            content: Content::Title(Text::new(title).bold()),
            message,
            style: ButtonStyle::Bordered,
        }
    }

    /// A button showing `view` rather than a title, that sends `message`.
    pub fn label(view: impl View<M> + 'a, message: M) -> Self
    where
        M: 'static,
    {
        Button {
            content: Content::Label(view.boxed()),
            message,
            style: ButtonStyle::Bordered,
        }
    }

    /// Draws it in `style`.
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        if let Content::Title(text) = self.content {
            let ink = match style {
                ButtonStyle::Prominent => Ink::White,
                _ => Ink::Black,
            };
            self.content = Content::Title(text.foreground(ink));
        }
        self
    }

    /// The title, or nothing for a button showing a view of its own.
    fn title(&self) -> &str {
        match &self.content {
            Content::Title(text) => text.as_str(),
            Content::Label(_) => "",
        }
    }
}

impl<M: Clone + 'static> View<M> for Button<'_, M> {
    /// The content centred in a capsule as tall as the bar, half that height
    /// clear at each end; marked while it holds focus; a tap or Confirm sends
    /// the message.
    fn body(self) -> impl View<M> {
        let height = bar_height();
        let (style, label) = match self.style {
            ButtonStyle::Plain => ("plain", self.title()),
            ButtonStyle::Bordered => ("bordered", self.title()),
            ButtonStyle::Prominent => ("prominent", self.title()),
        };
        let report = Description::new("button", label)
            .state("style", style)
            .focus();
        let ends = Insets {
            left: height / 2,
            right: height - height / 2,
            top: 0,
            bottom: 0,
        };
        // `Padding` holds its child boxed, so both arms are one type.
        let content = match self.content {
            Content::Title(text) => text.padding(ends),
            Content::Label(view) => view.padding(ends),
        };
        let solid = self.style == ButtonStyle::Prominent;
        let paint = match self.style {
            ButtonStyle::Plain => Paint::None,
            ButtonStyle::Bordered => Paint::Stroke(2, Ink::Black),
            ButtonStyle::Prominent => Paint::Fill(Ink::Black),
        };
        let capsule = content
            .frame(NATURAL.height(height))
            .background(Shape::Capsule, paint);
        capsule
            .on_tap(self.message)
            .focus_ring()
            .shape(Shape::Capsule)
            .solid(solid)
            .reported(false)
            .describe(report)
    }
}
