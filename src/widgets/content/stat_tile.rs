//! A statistic in a box: what it counts, then the figure, large.

use alloc::string::String;

use super::{box_padding, caption_font, draw_box};
use crate::geometry::{Point, Rect, Size};
use crate::host::text_layout::draw_truncated;
use crate::host::{Font, Ink};
use crate::view::View;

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
/// StatTile::new("Pages", "1,204");
/// StatTile::new("Time read", "12 h 40 min");
/// ```
pub struct StatTile {
    caption: String,
    value: String,
    measured: Size,
    /// The font the figure fits in.
    font: Font,
}

impl StatTile {
    /// A tile reading `value`, captioned `caption`.
    pub fn new(caption: impl Into<String>, value: impl Into<String>) -> Self {
        StatTile {
            caption: caption.into(),
            value: value.into(),
            measured: Size::ZERO,
            font: Font::title().bold(),
        }
    }
}

impl<M> View<M> for StatTile {
    fn measure(&mut self, available: Size) {
        let pad = box_padding();
        let inner = available.width - 2 * pad;
        let large = Font::title().bold();
        self.font = if large.text_width(&self.value) <= inner {
            large
        } else {
            Font::ui().bold()
        };
        // As tall as the large figure either way, so a row of tiles lines up.
        let height = 2 * pad + caption_font().line_height() + pad / 2 + large.line_height();
        self.measured = Size::new(available.width.max(0), height);
    }

    fn size(&self) -> Size {
        self.measured
    }

    fn render(&self, origin: Point) {
        crate::describe!("group", Rect { origin, size: self.measured }, &self.caption,
            "value" => &self.value);
        draw_box(Rect {
            origin,
            size: self.measured,
        });
        let pad = box_padding();
        let inner = self.measured.width - 2 * pad;
        let caption = caption_font();
        draw_truncated(
            origin.offset(pad, pad),
            &self.caption,
            caption,
            inner,
            Ink::Black,
        );
        // The figure sits on the large font's line, centred in it when smaller.
        let line = Font::title().bold().line_height();
        let top = pad + caption.line_height() + pad / 2 + (line - self.font.line_height()) / 2;
        let at = Point::new(origin.x + pad, origin.y + top);
        draw_truncated(at, &self.value, self.font, inner, Ink::Black);
    }
}
