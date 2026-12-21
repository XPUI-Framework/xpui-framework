//! A statistic in a box: what it counts, then the figure, large.

use alloc::borrow::Cow;

use super::{BoxStyle, box_padding, caption_font};
use crate::host::Font;
use crate::layout::{Alignment2D, Description, Modifiers, NATURAL, VStack, ViewThatFits};
use crate::view::View;
use crate::widgets::{RoundedRectangle, Text};

/// A statistic in a box: a small caption saying what it counts, and the
/// figure under it in the display font.
///
/// A figure too wide for the tile in the display font drops to the bold
/// interface font, and is cut with "…" only if that does not fit either:
/// tiles side by side stay the same height whatever their figures. It takes
/// the width it is offered, so tiles in an [`HStack`](crate::HStack) share
/// the row only when each is [`flexible`](crate::Modifiers::flexible); a
/// [`Grid`](crate::Grid) shares it by itself. Its outline is the theme's
/// unless a [`box_style`](StatTile::box_style) says otherwise.
///
/// ```rust
/// # use xpui::{Grid, StatTile};
/// # xpui::testing::install();
/// StatTile::new("Pages", "1,204");
/// StatTile::new("Time read", "12 h 40 min");
/// ```
pub struct StatTile<'a> {
    caption: Cow<'a, str>,
    value: Cow<'a, str>,
    style: BoxStyle,
}

impl<'a> StatTile<'a> {
    /// A tile reading `value`, captioned `caption`.
    pub fn new(caption: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        StatTile {
            caption: caption.into(),
            value: value.into(),
            style: BoxStyle::themed(),
        }
    }

    /// Outlines the tile in `style` rather than as the theme does.
    ///
    /// ```rust
    /// # use xpui::{BoxStyle, StatTile};
    /// # xpui::testing::install();
    /// StatTile::new("Pages", "1,204").box_style(BoxStyle::themed().radius(8));
    /// ```
    pub fn box_style(mut self, style: BoxStyle) -> Self {
        self.style = style;
        self
    }
}

impl<M: 'static> View<M> for StatTile<'_> {
    fn body(self) -> impl View<M> {
        let pad = box_padding();
        let (width, ink) = self.style.outline();
        let caption = caption_font();
        let large = Font::title().bold();
        // As tall as the large figure either way, so a row of tiles lines up.
        let height = 2 * pad + caption.line_height() + pad / 2 + large.line_height();
        let report = Description::new("group", &self.caption)
            .state("value", &self.value)
            .whole();
        // The figure sits on the large font's line, centred in it when smaller.
        let figure = ViewThatFits::new(
            Text::new(self.value.clone()).font(large),
            Text::new(self.value).font(Font::ui().bold()),
        );
        let lines = VStack::new(pad / 2)
            .push(Modifiers::<M>::frame(
                Text::new(self.caption).font(caption),
                NATURAL.height(caption.line_height()),
            ))
            .push(Modifiers::<M>::frame(
                figure,
                NATURAL.height(large.line_height()),
            ));
        // The box decides the size: the width offered, the figure's height.
        Modifiers::<M>::frame(
            RoundedRectangle::new(self.style.corner(pad))
                .stroke(width)
                .stroke_ink(ink),
            NATURAL.height(height),
        )
        .overlay(lines.padding(pad))
        .align(Alignment2D::TOP_LEADING)
        .describe(report)
    }
}
