//! Text: one line cut to fit, or a word-wrapped paragraph.

use alloc::rc::Rc;
use alloc::string::String;
use core::ops::Deref;

use crate::geometry::{Point, Size};
use crate::host::text_layout::{cut, first_line};
use crate::host::{Font, Ink};
use crate::view::{Element, Node};

pub(crate) mod join;
mod lines;

/// Where the lines of a wrapped text sit across its width.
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
/// Holds the string it was built with, unchanged: a host that needs another
/// representation, such as a NUL-terminated buffer for a C renderer, makes
/// one at its own edge. Format it in `update()`, not `body()`, or keep the
/// words and draw them uncopied with [`shared`](Text::shared). Size comes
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
pub struct Text<S = String> {
    content: S,
    look: Look,
}

/// How a text is drawn, whatever holds its words: the code that measures and
/// draws it is one copy for every kind of text.
struct Look {
    font: Font,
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
    /// One line in the default interface font, in ink.
    #[inline(always)]
    fn plain() -> Look {
        Look {
            font: Font::ui(),
            ink: Ink::Black,
            lines: 1,
            alignment: TextAlignment::Leading,
            wrapped: None,
            measured: Size::ZERO,
        }
    }
}

impl Text {
    /// Text in the default interface font.
    ///
    /// A string containing an interior NUL may render as empty: a host with a
    /// C boundary cannot pass it.
    pub fn new(content: impl Into<String>) -> Self {
        Text {
            content: content.into(),
            look: Look::plain(),
        }
    }
}

impl Text<Rc<str>> {
    /// Text in the default interface font that shares `content` with the
    /// app: words it keeps, a book's title say, drawn every frame with no
    /// copy made. Every other method is [`Text`]'s.
    pub fn shared(content: Rc<str>) -> Self {
        Text {
            content,
            look: Look::plain(),
        }
    }
}

impl<S: Deref<Target = str>> Text<S> {
    /// The words, for a component that reports its title (`inspect`).
    pub(crate) fn as_str(&self) -> &str {
        &self.content
    }

    /// Draws in `font` instead of the default.
    pub fn font(mut self, font: Font) -> Self {
        self.look.font = font;
        self
    }

    /// Draws in `font` from now on, for a text already built.
    pub(crate) fn set_font(&mut self, font: Font) {
        self.look.font = font;
    }

    /// Draws bold.
    pub fn bold(mut self) -> Self {
        self.look.font = self.look.font.bold();
        self
    }

    /// Draws italic.
    pub fn italic(mut self) -> Self {
        self.look.font = self.look.font.italic();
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
}

impl Look {
    fn measure(&mut self, content: &str, available: Size) {
        if !self.font.is_available() {
            self.measured = Size::ZERO;
            return;
        }
        let width = available.width.max(0);
        self.measured = match self.wrapped {
            Some(lines) => (lines.measure)(self, content, width),
            None => Size::new(
                self.font.text_width(content).min(width),
                self.font.line_height(),
            ),
        };
    }

    fn render(&self, content: &str, origin: Point) {
        // Measured at zero, so nothing reserved room for it: a host handed
        // an id it does not know may fall back to a face it does.
        if !self.font.is_available() || self.measured.width <= 0 {
            return;
        }
        crate::describe!("text", crate::Rect { origin, size: self.measured }, content,
            "font" => crate::host::inspect::font_name(self.font), "bold" => crate::host::inspect::bold(self.font));
        if let Some(lines) = self.wrapped {
            return (lines.render)(self, content, origin);
        }
        let line = first_line(content);
        let more = line.len() < content.len();
        cut(origin, line, self.font, self.measured.width, self.ink, more);
    }
}

#[cfg(not(feature = "engine"))]
impl<S: Deref<Target = str>, M> crate::view::engine::ANode<M> for Text<S> {}
impl<S: Deref<Target = str>, M> Node<M> for Text<S> {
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

#[cfg(not(feature = "engine"))]
impl<S: Deref<Target = str>, M> crate::view::engine::AnElement<M> for Text<S> {}
impl<S: Deref<Target = str>, M> Element<M> for Text<S> {
    #[inline(always)]
    fn lower(self) -> impl crate::view::Node<M> {
        self
    }
}

#[cfg(test)]
mod tests;
