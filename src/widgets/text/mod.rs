//! Text: one line cut to fit, or a word-wrapped paragraph.

use alloc::borrow::Cow;

use crate::geometry::{Point, Size};
use crate::host::text_layout::{cut, first_line};
use crate::host::{Font, FontId, FontStyle, Ink};
use crate::view::{Node, View};

pub(crate) mod join;
mod lines;

/// Where the lines of a wrapped text sit across its width.
///
/// ```rust
/// # use xpui::testing::{self, Node};
/// # use xpui::{Point, Size, Text, TextAlignment};
/// testing::install();
/// let start = |alignment| {
///     testing::reset();
///     let words = Text::new("Sleep after\nNever").wrap().multiline_alignment(alignment);
///     let mut text = testing::lower::<()>(words);
///     text.measure(Size::new(480, 800));
///     text.render(Point::ORIGIN);
///     // The short second line moves within the width of the first.
///     testing::drawn_text()[1].0
/// };
/// assert!(start(TextAlignment::Center) > start(TextAlignment::Leading));
/// assert!(start(TextAlignment::Trailing) > start(TextAlignment::Center));
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum TextAlignment {
    /// Against the leading edge.
    #[default]
    Leading,
    /// Centred.
    Center,
    /// Against the trailing edge.
    Trailing,
}

/// Draws text: one line by default, cut with "…" to the width it is offered.
///
/// [`line_limit`](Text::line_limit) wraps it on words over several lines, and
/// [`wrap`](Text::wrap) over as many as it needs. Lines are found while it is
/// measured and drawn, by walking the string; none is stored.
///
/// Borrows the words it is given, or keeps a `String` as it is: a host that
/// needs another representation, such as a NUL-terminated buffer for a C
/// renderer, makes one at its own edge. Format in `update()`, not `body()`,
/// and hand the view a `&str` of what `update` kept. Size comes
/// from the host's font metrics; in [`Font::UNAVAILABLE`] it measures zero
/// and never reaches the host.
///
/// ```rust
/// # use xpui::{Font, Ink, Text, TextAlignment};
/// # xpui::testing::install();
/// # let (percent, label) = (72, "Battery");
/// Text::new("Battery");
/// Text::new(format!("{percent}%")).bold(); // formatted once, in `update`
/// Text::new(label).font(Font::ui_small()).foreground(Ink::White); // on a dark fill
/// Text::new("Plant one tree in every row and column.")
///     .line_limit(3)
///     .multiline_alignment(TextAlignment::Center);
/// ```
pub struct Text<'a> {
    content: Cow<'a, str>,
    look: Look,
}

/// How a text is drawn, whatever holds its words: the code that measures and
/// draws it is one copy for every kind of text.
///
/// The font is kept as its id and its style apart: the style then packs
/// beside the other one-byte fields, and a `Look` is four bytes smaller.
struct Look {
    face: FontId,
    style: FontStyle,
    ink: Ink,
    /// The most lines drawn; 0 for as many as it takes.
    lines: u8,
    alignment: TextAlignment,
    /// The wrapping code, set only by `line_limit`: an app that never wraps
    /// text links none of it.
    wrapped: Option<&'static lines::Lines>,
    measured: Size,
}

impl Look {
    /// The font the text is drawn in.
    #[inline(always)]
    fn font(&self) -> Font {
        Font::from_parts(self.face, self.style)
    }

    #[inline(always)]
    fn set_font(&mut self, font: Font) {
        (self.face, self.style) = font.parts();
    }

    /// One line in the default interface font, in ink.
    #[inline(always)]
    fn plain() -> Look {
        let (face, style) = Font::ui().parts();
        Look {
            face,
            style,
            ink: Ink::Black,
            lines: 1,
            alignment: TextAlignment::Leading,
            wrapped: None,
            measured: Size::ZERO,
        }
    }
}

impl<'a> Text<'a> {
    /// Text in the default interface font: words the app keeps, borrowed for
    /// the frame, or words made for it, such as a [`join!`](crate::join).
    ///
    /// A string containing an interior NUL may render as empty: a host with a
    /// C boundary cannot pass it.
    pub fn new(content: impl Into<Cow<'a, str>>) -> Self {
        Text {
            content: content.into(),
            look: Look::plain(),
        }
    }

    /// The words, for a component that reports its title (`inspect`).
    pub(crate) fn as_str(&self) -> &str {
        &self.content
    }

    /// Draws in `font` instead of the default.
    pub fn font(mut self, font: Font) -> Self {
        self.look.set_font(font);
        self
    }

    /// Draws in `font` from now on, for a text already built.
    pub(crate) fn set_font(&mut self, font: Font) {
        self.look.set_font(font);
    }

    /// Draws bold.
    pub fn bold(mut self) -> Self {
        self.look.set_font(self.look.font().bold());
        self
    }

    /// Draws italic.
    pub fn italic(mut self) -> Self {
        self.look.set_font(self.look.font().italic());
        self
    }

    /// Draws in `ink`: [`Ink::White`] for text on a dark fill. No backend has
    /// a legible grey for glyphs, so [`Ink::Grey`] text is drawn in ink.
    pub fn foreground(mut self, ink: Ink) -> Self {
        self.look.ink = ink;
        self
    }

    /// Wraps on words over at most `lines` lines, the last cut with "…".
    ///
    /// 1 is the default: one line, cut. 0 means no limit, as
    /// [`wrap`](Text::wrap).
    pub fn line_limit(mut self, lines: u8) -> Self {
        self.look.lines = lines;
        self.look.wrapped = (lines != 1).then_some(&lines::LINES);
        self
    }

    /// Wraps on words over as many lines as the text needs.
    pub fn wrap(self) -> Self {
        self.line_limit(0)
    }

    /// Places each line of a wrapped text across its width.
    pub fn multiline_alignment(mut self, alignment: TextAlignment) -> Self {
        self.look.alignment = alignment;
        self
    }

    /// Shows the text only while `condition` holds, as
    /// [`Modifiers::visible`](crate::Modifiers::visible) does for any view.
    ///
    /// A text sends no message, so it is a view of every message type, and
    /// the modifier alone could not tell which one is meant: this one needs
    /// no type named.
    ///
    /// ```rust
    /// # use xpui::prelude::*;
    /// # xpui::testing::install();
    /// # let unread = 3;
    /// let _: VStack<u8> = vstack![4; Text::new("Books"), Text::new("New").visible(unread > 0)];
    /// ```
    pub fn visible(self, condition: bool) -> Option<Self> {
        condition.then_some(self)
    }
}

impl Look {
    fn measure(&mut self, content: &str, available: Size) {
        if !self.font().is_available() {
            self.measured = Size::ZERO;
            return;
        }
        let width = available.width.max(0);
        self.measured = match self.wrapped {
            Some(lines) => (lines.measure)(self, content, width),
            None => Size::exact(
                self.font().text_width(content).min(width),
                self.font().line_height(),
            ),
        };
    }

    fn render(&self, content: &str, origin: Point) {
        // Measured at zero, so nothing reserved room for it: a host handed
        // an id it does not know may fall back to a face it does.
        if !self.font().is_available() || self.measured.width <= 0 {
            return;
        }
        crate::describe!("text", crate::Rect { origin, size: self.measured }, content,
            "font" => crate::host::inspect::font_name(self.font()), "bold" => crate::host::inspect::bold(self.font()));
        if let Some(lines) = self.wrapped {
            return (lines.render)(self, content, origin);
        }
        let line = first_line(content);
        let more = line.len() < content.len();
        cut(
            origin,
            line,
            self.font(),
            self.measured.width,
            self.ink,
            more,
        );
    }
}

#[cfg(not(feature = "engine"))]
impl<M> crate::view::engine::ANode<M> for Text<'_> {}
impl<M> Node<M> for Text<'_> {
    /// Out of line: one copy of the move into the box, called from each
    /// place that boxes one, rather than the move inlined at each.
    #[inline(never)]
    fn into_box<'b>(self) -> alloc::boxed::Box<dyn Node<M> + 'b>
    where
        Self: Sized + 'b,
    {
        alloc::boxed::Box::new(self)
    }

    fn measure(&mut self, available: Size) {
        self.look.measure(&self.content, available);
    }

    fn size(&self) -> Size {
        self.look.measured
    }

    fn render(&self, origin: Point) {
        self.look.render(&self.content, origin);
    }
}

impl<M> View<M> for Text<'_> {
    crate::view::primitive!(M);
}

#[cfg(test)]
mod tests;
