//! Views that show a value: a progress bar with its figure, a labelled row, a
//! captioned box, and a statistic tile.

mod group_box;
mod labeled_content;
mod progress_view;
mod stat_tile;

pub use group_box::GroupBox;
pub use labeled_content::LabeledContent;
pub use progress_view::ProgressView;
pub use stat_tile::StatTile;

use crate::geometry::Rect;
use crate::host::{Font, Ink, Renderer, Shape, Theme, ThemeMetric};

/// The room a box leaves between its border and what it holds.
pub(crate) fn box_padding() -> i32 {
    2 * Theme::metric(ThemeMetric::SpacingSmall)
}

/// The font a box's caption is in.
pub(crate) fn caption_font() -> Font {
    Font::ui_small()
}

/// A box's border: one pixel, its corners rounded a little.
pub(crate) fn draw_box(rect: Rect) {
    Renderer::stroke_shape(rect, Shape::Rounded(box_padding() / 2), 1, Ink::Black);
}

#[cfg(test)]
mod tests;
