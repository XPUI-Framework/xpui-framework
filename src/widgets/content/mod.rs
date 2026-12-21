//! Views that show a value: a progress bar with its figure, a labelled row, a
//! captioned box, and a statistic tile.

mod box_style;
mod group_box;
mod labeled_content;
mod progress_view;
mod stat_tile;

pub use box_style::BoxStyle;
pub use group_box::GroupBox;
pub use labeled_content::LabeledContent;
pub(crate) use progress_view::Ring;
pub use progress_view::{Circular, Linear, ProgressView};
pub use stat_tile::StatTile;

use crate::host::{Font, Theme, ThemeMetric};

/// The room a box leaves between its border and what it holds.
pub(crate) fn box_padding() -> i32 {
    2 * Theme::metric(ThemeMetric::SpacingSmall)
}

/// The font a box's caption is in.
pub(crate) fn caption_font() -> Font {
    Font::ui_small()
}

#[cfg(test)]
mod tests;
