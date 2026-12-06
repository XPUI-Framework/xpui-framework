//! A capsule button.

use alloc::boxed::Box;
use alloc::string::String;

use super::bar_height;
use crate::geometry::{Point, Rect, Size};
use crate::host::{Ink, Renderer, Shape};
use crate::layout::{draw_ring, touch_area};
use crate::view::{InputMask, Interactions, Trigger, View};
use crate::widgets::Text;

/// How a [`PushButton`] is drawn.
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
enum Content<M> {
    Title(Text),
    View(Box<dyn View<M>>),
}

/// A button: a label in a capsule as tall as the screen's bar, that sends a
/// message when tapped or confirmed.
///
/// [`ButtonStyle::Bordered`] unless told otherwise; the screen standards ask
/// for one [`Prominent`](ButtonStyle::Prominent) button per screen, for its
/// next step. It joins the focus order, and is ringed while it holds focus.
/// Its tap target is at least the theme's minimum touch size.
///
/// Named `PushButton` because [`Button`](crate::Button) is the hardware key.
///
/// ```rust
/// # use xpui::{ButtonStyle, PushButton};
/// # #[derive(Clone)]
/// # enum Msg { NewShelf, Help }
/// # xpui::testing::install();
/// PushButton::new("New Shelf", Msg::NewShelf).style(ButtonStyle::Prominent);
/// PushButton::new("?", Msg::Help);
/// ```
pub struct PushButton<M> {
    content: Content<M>,
    message: M,
    style: ButtonStyle,
    focused: bool,
    measured: Size,
}

impl<M> PushButton<M> {
    /// A button titled `title` that sends `message`.
    pub fn new(title: impl Into<String>, message: M) -> Self {
        PushButton {
            content: Content::Title(Text::new(title).bold()),
            message,
            style: ButtonStyle::Bordered,
            focused: false,
            measured: Size::ZERO,
        }
    }

    /// A button showing `view` rather than a title, that sends `message`.
    pub fn label(view: impl View<M> + 'static, message: M) -> Self {
        PushButton {
            content: Content::View(Box::new(view)),
            message,
            style: ButtonStyle::Bordered,
            focused: false,
            measured: Size::ZERO,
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

    /// Outlined if it was solid, for a place the screen standards keep for
    /// outlined actions: the bar's toolbar.
    pub(crate) fn outlined(self) -> Self {
        match self.style {
            ButtonStyle::Prominent => self.style(ButtonStyle::Bordered),
            _ => self,
        }
    }

    fn content(&self) -> &dyn View<M> {
        match &self.content {
            Content::Title(text) => text,
            Content::View(view) => view.as_ref(),
        }
    }
}

impl<M: Clone> View<M> for PushButton<M> {
    fn measure(&mut self, available: Size) {
        let height = bar_height();
        // Half the height of room at each end, where a capsule rounds off.
        let room = Size::new((available.width - height).max(0), height);
        match &mut self.content {
            Content::Title(text) => View::<M>::measure(text, room),
            Content::View(view) => view.measure(room),
        }
        let inner = self.content().size();
        self.measured = Size::new((inner.width + height).max(height), height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        let bounds = Rect {
            origin,
            size: self.measured,
        };
        crate::describe!("button", bounds, match &self.content {
                Content::Title(text) => text.as_str(),
                Content::View(_) => "",
            },
            "style" => match self.style {
                ButtonStyle::Plain => "plain",
                ButtonStyle::Bordered => "bordered",
                ButtonStyle::Prominent => "prominent",
            },
            "focused" => crate::host::inspect::yes(self.focused));
        match self.style {
            ButtonStyle::Plain => {}
            ButtonStyle::Bordered => Renderer::stroke_shape(bounds, Shape::Capsule, 2, Ink::Black),
            ButtonStyle::Prominent => Renderer::fill_shape(bounds, Shape::Capsule, Ink::Black),
        }
        let inner = self.content().size();
        self.content().render(origin.offset(
            (self.measured.width - inner.width) / 2,
            (self.measured.height - inner.height) / 2,
        ));
        if self.focused {
            draw_ring(bounds, Shape::Capsule);
        }
    }

    fn interactions(&mut self, origin: Point, out: &mut Interactions<M>) {
        let area = touch_area(Rect {
            origin,
            size: self.measured,
        });
        self.focused = out.declare(
            area,
            InputMask::DEFAULT,
            Trigger::Message(self.message.clone()),
        );
    }
}
