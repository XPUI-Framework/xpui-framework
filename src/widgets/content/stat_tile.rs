//! A statistic in a box: what it counts, then the figure, large.

use alloc::string::String;
use core::marker::PhantomData;

use super::{box_padding, caption_font};
use crate::host::Font;
use crate::layout::{Alignment2D, Modifiers, Report, VStack, ViewThatFits};
use crate::view::{Element, View};
use crate::widgets::{RoundedRectangle, Text};

/// A statistic in a box: a small caption saying what it counts, and the
/// figure under it in the display font.
///
/// A figure too wide for the tile in the display font drops to the bold
/// interface font, and is cut with "…" only if that does not fit either:
/// tiles side by side stay the same height whatever their figures. It takes
/// the width it is offered, so tiles in an [`HStack`](crate::HStack) share
/// the row only when each is [`flexible`](crate::Modifiers::flexible); a
/// [`Grid`](crate::Grid) shares it by itself.
///
/// ```rust
/// # use xpui::{Grid, StatTile};
/// # xpui::testing::install();
/// StatTile::<()>::new("Pages", "1,204");
/// StatTile::<()>::new("Time read", "12 h 40 min");
/// ```
pub struct StatTile<M> {
    caption: String,
    value: String,
    message: PhantomData<fn() -> M>,
}

impl<M> StatTile<M> {
    /// A tile reading `value`, captioned `caption`.
    pub fn new(caption: impl Into<String>, value: impl Into<String>) -> Self {
        StatTile {
            caption: caption.into(),
            value: value.into(),
            message: PhantomData,
        }
    }
}

impl<M: 'static> View for StatTile<M> {
    type Message = M;

    fn body(self) -> impl Element<M> {
        let pad = box_padding();
        let caption = caption_font();
        let large = Font::title().bold();
        // As tall as the large figure either way, so a row of tiles lines up.
        let height = 2 * pad + caption.line_height() + pad / 2 + large.line_height();
        let report = Report::new("group", &self.caption)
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
                0,
                caption.line_height(),
            ))
            .push(Modifiers::<M>::frame(figure, 0, large.line_height()));
        // The box decides the size: the width offered, the figure's height.
        Modifiers::<M>::frame(RoundedRectangle::new(pad / 2).stroke(1), 0, height)
            .overlay(lines.padding(pad))
            .align(Alignment2D::TOP_LEADING)
            .report(report)
    }
}
